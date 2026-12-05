// engine/core/tests/helpers/plugins.rs
use std::env;
use std::path::{Path, PathBuf};

pub fn plugin_bin_path() -> PathBuf {
    // CARGO_MANIFEST_DIR is .../engine/core
    // workspace root is two levels up
    let workspace_root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    let bin = workspace_root.join("plugins/rust_test_plugin/rust_test_plugin");
    assert!(
        bin.exists(),
        "Plugin binary missing at {bin:?}. Build it with: cargo run -p xtask -- build-plugins"
    );
    bin
}

pub fn test_socket_path(suffix: &str) -> String {
    // A per-process component keeps two concurrent runs from contending over the same
    // socket name, while the system temp directory keeps the socket off the repo tree.
    let unique = std::process::id();
    env::temp_dir()
        .join(format!("mge_test_plugin_{unique}_{suffix}.sock"))
        .to_string_lossy()
        .into_owned()
}
