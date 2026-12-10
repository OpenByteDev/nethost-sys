use std::{
    env,
    fs::{File, create_dir_all},
    io::{self, Cursor},
    path::{Path, PathBuf},
};

use anyhow::Context;
use build_target::{Arch, Env, Os};
use serde::{Deserialize, de::DeserializeOwned};
use zip::ZipArchive;

use crate::owned_version::OwnedVersion;

/// The service index is a JSON document that is the entry point for a NuGet package source and allows a client implementation to discover the package source's capabilities. The service index is a JSON object with two required properties: version (the schema version of the service index) and resources (the endpoints or capabilities of the package source).
#[derive(Debug, Deserialize)]
struct ServiceIndex {
    // The schema version of the service index.
    // version: semver::Version,
    /// The endpoints or capabilities of the package source.
    resources: Vec<Resource>,
}

/// Represents a versioned capability of a package source.
#[derive(Debug, Deserialize)]
struct Resource {
    /// The URL to the resource
    #[serde(rename = "@id")]
    url: String,
    /// A string constant representing the resource type
    #[serde(rename = "@type")]
    r#type: String,
    // A human readable description of the resource
    // comment: String,
}

/// Contains metadata about every package available on a package source.
#[derive(Debug, Deserialize)]
struct RegistrationIndex {
    // The number of registration pages in the index
    // count: usize,
    /// The array of registration pages
    #[serde(rename = "items")]
    pages: Vec<RegistrationPage>,
}

#[derive(Debug, Deserialize)]
struct RegistrationPage {
    /// The URL to the registration page
    #[serde(rename = "@id")]
    url: String,
    // The number of registration leaves in the page
    // count: usize,
    /// The array of registration leaves and their associate metadata
    items: Option<Vec<RegistrationLeaf>>,
    // The lowest SemVer 2.0.0 version in the page (inclusive)
    // lower: String,
    // The URL to the registration index
    // parent: String,
    /// The highest SemVer 2.0.0 version in the page (inclusive)
    upper: OwnedVersion,
}

#[derive(Debug, Deserialize)]
struct RegistrationLeaf {
    // The URL to the registration leaf
    // #[serde(rename = "@id")]
    // url: String,
    /// The catalog entry containing the package metadata
    #[serde(rename = "catalogEntry")]
    catalog_entry: CatalogEntry,
    // The URL to the package content (.nupkg)
    #[serde(rename = "packageContent")]
    package_content: String,
}

fn default_listed() -> bool {
    true
}
#[derive(Debug, Deserialize, Clone)]
struct CatalogEntry {
    // The URL to the document used to produce this object
    // #[serde(rename = "@id")]
    // url: String,
    #[serde(default = "default_listed")]
    listed: bool,
    /// The full version string after normalization
    version: OwnedVersion,
    // many more ...
}

pub fn download_nethost_for_build_target() -> anyhow::Result<PathBuf> {
    let os = Os::target();
    let arch = Arch::target();
    let env = Env::target();

    #[rustfmt::skip]
    let target = match (os, arch, env) {
        (Os::Windows, Arch::X86,     Some(Env::Msvc)) => "win-x86",
        (Os::Windows, Arch::X86_64,  Some(Env::Msvc)) => "win-x64",
        (Os::Windows, Arch::Arm,     _) => "win-arm",
        (Os::Windows, Arch::AArch64, _) => "win-arm64",
        (Os::Linux,   Arch::X86_64,  Some(Env::Musl)) => "linux-musl-x64",
        (Os::Linux,   Arch::Arm,     Some(Env::Musl)) => "linux-musl-arm",
        (Os::Linux,   Arch::AArch64, Some(Env::Musl)) => "linux-musl-arm64",
        (Os::Linux,   Arch::X86_64,  _) => "linux-x64",
        (Os::Linux,   Arch::Arm,     _) => "linux-arm",
        (Os::Linux,   Arch::AArch64, _) => "linux-arm64",
        (Os::MacOS,   Arch::X86_64,  _) => "osx-x64",
        (Os::MacOS,   Arch::AArch64, _) => "osx-arm64",
        _ => panic!("platform not supported."),
    };

    let runtime_dir = Path::new(&env::var("OUT_DIR")?)
        .join("nethost")
        .join(target);
    if !runtime_dir.exists() || runtime_dir.read_dir()?.next().is_none() {
        download_nethost_for_target(target, &runtime_dir).context("Failed to download nethost")?;
    }

    cargo_emit::rerun_if_changed!(runtime_dir.to_str().unwrap());
    cargo_emit::rustc_link_search!(runtime_dir.to_str().unwrap());

    Ok(runtime_dir)
}


fn download_nethost_for_target(target: &str, target_path: &Path) -> anyhow::Result<()> {
    let archive = download_nethost_package(target)
        .context("Failed to download nethost package")?;
    extract_nethost_from_package(target, &archive, target_path)
        .context("Failed to extract nethost from package")?;
    Ok(())
}

fn get_as_json<T: DeserializeOwned>(client: &ureq::Agent, url: &str) -> anyhow::Result<T> {
    let mut response = client
        .get(url)
        .call()
        .with_context(|| format!("Fetching {}", url))?;
    let json = response
        .body_mut()
        .read_json::<T>()
        .with_context(|| format!("Parsing JSON from {}", url))?;
    Ok(json)
}

fn download_nethost_package(target: &str) -> anyhow::Result<Vec<u8>> {
    let client = ureq::agent();

    let index_url = env::var("NETHOST_NUGET_INDEX_URL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "https://api.nuget.org/v3/index.json".to_string());

    let index = get_as_json::<ServiceIndex>(&client, &index_url)
        .with_context(|| "Failed to query nuget service index")?;
    let registrations_base_url = index
        .resources
        .into_iter()
        .find(|res| res.r#type.starts_with("RegistrationsBaseUrl"))
        .context("Missing metadata endpoint (RegistrationsBaseUrl)")?
        .url
        .trim_end_matches("/")
        .to_string();

    let nethost_package_id = format!("runtime.{target}.microsoft.netcore.dotnetapphost");
    let mut page = get_as_json::<RegistrationIndex>(
        &client,
        &format!("{registrations_base_url}/{nethost_package_id}/index.json"),
    )
    .context("Failed to find nethost package")?
    .pages
    .into_iter()
    .max_by(|a, b| a.upper.cmp(&b.upper))
    .context("No pages found for nethost package")?;

    if page.items.is_none() {
        // If the page has no inlined items, we need to fetch the page url;
        let page_url = page.url.as_ref();
        page = get_as_json::<RegistrationPage>(&client, page_url)
            .context("Failed to retrieve package page")?;
    }

    let package = page
        .items
        .into_iter()
        .flatten()
        .filter(|l| l.catalog_entry.listed)
        .max_by(|a, b| a.catalog_entry.version.cmp(&b.catalog_entry.version))
        .context("Package page has no items")?;

    let package_bytes = client
        .get(package.package_content)
        .call()
        .context("Failed to download nuget package")?
        .body_mut().read_to_vec()?;

    Ok(package_bytes)
}

fn extract_nethost_from_package(target: &str, package_bytes: &[u8], target_path: &Path) -> anyhow::Result<()> {
    let reader = Cursor::new(package_bytes);
    let mut archive = ZipArchive::new(reader).with_context( || "Failed to read package archive")?;

    let runtime_dir_path = format!("runtimes/{target}/native");
    create_dir_all(&target_path)?;

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;

        let out_path = match file.enclosed_name() {
            Some(path) => path,
            None => continue,
        };

        if !out_path.starts_with(&runtime_dir_path) {
            continue;
        }

        if let Some(ext) = out_path.extension() {
            if !(ext == "a" || ext == "lib" || ext == "pdb") {
                continue;
            }
        } else {
            continue;
        }

        if let Some(name) = out_path.file_stem() {
            if !name.to_string_lossy().contains("nethost") {
                continue;
            }
        } else {
            continue;
        }

        let out_path = target_path.join(out_path.components().next_back().unwrap()).to_path_buf();
        let mut out_file = File::create(&out_path)
            .with_context(|| format!("Failed to create output file: {}", out_path.display()))?;
        io::copy(&mut file, &mut out_file)
            .with_context(|| format!("Failed to copy file contents: {}", out_path.display()))?;
    }

    Ok(())
}
