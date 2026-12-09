#[cfg(feature = "download-nuget")]
mod download;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo::rerun-if-env-changed=NETHOST_DIR");
    if let Some(dir) = std::env::var("NETHOST_DIR").ok().filter(|s| !s.is_empty()) {
        println!("cargo::rustc-link-search={dir}");
        return Ok(());
    }

    #[cfg(feature = "download-nuget")]
    download::download_nethost_from_nuget()?;

    Ok(())
}
