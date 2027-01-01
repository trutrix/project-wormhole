#![allow(unused)]

use project_wormhole_es::es::raw::ESRaw;

/// The game folder. It can be changed with the FO4_DATA_DIR environment variable.
fn fo4_data_dir() -> std::path::PathBuf {
    std::env::var_os("FO4_DATA_DIR").map(std::path::PathBuf::from)
        .unwrap_or_else(|| "C:\\Program Files (x86)\\Steam\\steamapps\\common\\Fallout 4\\Data".into())
}



#[test]
fn test_same() {

    let mut file = std::fs::read(fo4_data_dir().join("Fallout4.esm")).unwrap();

    let esm1 = ESRaw::parse_as_objects(&mut file, 2).unwrap().1;
    let esm2 = ESRaw::parse_as_objects(&mut file, 2).unwrap().1;
    


}