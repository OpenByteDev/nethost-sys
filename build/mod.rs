#[cfg(feature = "download-nuget")]
mod download;
#[cfg(feature = "download-nuget")]
mod owned_version;

fn main() {
    println!("cargo::rerun-if-env-changed=NETHOST_DIR");
    if let Some(dir) = std::env::var("NETHOST_DIR").ok().filter(|s| !s.is_empty()) {
        println!("cargo::rustc-link-search={dir}");
        return;
    }

    #[cfg(feature = "download-nuget")]
    download::download_nethost_for_build_target();
}
