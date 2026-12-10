#[cfg(feature = "download-nuget")]
mod download;
#[cfg(feature = "download-nuget")]
mod owned_version;

fn main() {
    cargo_emit::rerun_if_env_changed!("NETHOST_LIB_DIR");
    if let Some(dir) = std::env::var("NETHOST_LIB_DIR").ok().filter(|s| !s.is_empty()) {
        cargo_emit::rerun_if_changed!(dir);
        cargo_emit::rustc_link_search!(dir);
        return;
    }

    #[cfg(feature = "download-nuget")]
    download::download_nethost_for_build_target();
}
