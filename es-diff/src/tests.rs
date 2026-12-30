use project_wormhole_es::es::{mapped::MappedESM, raw::ESRaw};
use project_wormhole_test_support::game_files::fo4_data;

/// A file compared with itself has no changes.
#[test]
#[ignore = "reads game files, see README"]
fn test_same() {
    let Some(dir) = fo4_data() else { return };
    let file = std::fs::read(dir.join("Fallout4.esm")).unwrap();

    let esm1 = MappedESM::from(ESRaw::parse_as_objects(&file, 2).unwrap().1);
    let esm2 = MappedESM::from(ESRaw::parse_as_objects(&file, 2).unwrap().1);
    let (updated, unchanged, added) = esm1.diff(&esm2);

    assert!(updated.is_empty());
    assert!(added.is_empty());
    assert_eq!(unchanged.len(), esm1.map.len());
}
