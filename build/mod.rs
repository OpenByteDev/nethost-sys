#[cfg(feature = "download-nuget")]
mod download;
#[cfg(feature = "download-nuget")]
mod owned_version;

fn main() {

    #[cfg(feature = "download-nuget")]
    download::download_nethost_for_build_target();
}
