use std::{env, path::Path};

#[cfg(feature = "download-nuget")]
mod download;
#[cfg(feature = "download-nuget")]
mod owned_version;

fn main() {
    cargo_emit::rerun_if_env_changed!("NETHOST_LIB_DIR");
    if let Some(dir) = env::var("NETHOST_LIB_DIR").ok().filter(|s| !s.is_empty()) {
        let path = Path::new(&dir);
        path.read_dir()
            .expect(&format!("Failed to read NETHOST_LIB_DIR ({dir})"))
            .filter_map(Result::ok)
            .find(|e| {
                e.file_name()
                    .to_str()
                    .is_some_and(|n| n.contains("nethost"))
            })
            .expect(&format!(
                "NETHOST_LIB_DIR ({dir}) does not contain a nethost library"
            ));
        cargo_emit::rerun_if_changed!(dir);
        cargo_emit::rustc_link_search!(dir);
        return;
    }

    #[cfg(feature = "download-nuget")]
    download::download_nethost_for_build_target();
}
