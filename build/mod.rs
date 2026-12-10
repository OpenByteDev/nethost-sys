#[cfg(feature = "download-nuget")]
mod download;
#[cfg(feature = "download-nuget")]
mod owned_version;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "download-nuget")]
    download::download_nethost_for_build_target()?;

    Ok(())
}
