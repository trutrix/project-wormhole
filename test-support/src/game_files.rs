//! Locates installed games for tests marked `#[ignore]`, which only run with `cargo test -- --ignored`.

use std::path::PathBuf;

/// Path to the `Data` folder of a Fallout 4 install.
pub const FO4_DATA_VAR: &str = "WORMHOLE_FO4_DATA";

/// Path to the `Data` folder of a Fallout: New Vegas install.
pub const FNV_DATA_VAR: &str = "WORMHOLE_FNV_DATA";

/// Fallout 4 `Data` folder, or `None` (with a printed note) when [`FO4_DATA_VAR`] is not set.
pub fn fo4_data() -> Option<PathBuf> {
    data_dir(FO4_DATA_VAR)
}

/// Fallout: New Vegas `Data` folder, or `None` (with a printed note) when [`FNV_DATA_VAR`] is not set.
pub fn fnv_data() -> Option<PathBuf> {
    data_dir(FNV_DATA_VAR)
}

fn data_dir(var: &str) -> Option<PathBuf> {
    let Some(value) = std::env::var_os(var).filter(|v| !v.is_empty()) else {
        eprintln!("SKIPPED: {var} is not set, so this test checked nothing");
        return None;
    };

    // A wrong path is a mistake, not a reason to skip.
    let path = PathBuf::from(value);
    assert!(path.is_dir(), "{var} is not a folder: {}", path.display());
    Some(path)
}
