//! Tests on small plugins built in code, so they run without a game installed.

use project_wormhole_es::es::{
    es_object::parse_es_object,
    full::ESFull,
    mapped::{ESMapped, MappedESM},
    raw::ESRaw,
};
use project_wormhole_es::groups::prelude::TopGroup;
use project_wormhole_es::prelude::Parse;
use project_wormhole_es::records::KYWD::KeywordField;
use project_wormhole_es::structs::{
    es_object::RawESObject, field::RawField, form_id::FormId, group::GroupLabel,
};
use project_wormhole_shared::structs::fourcc::FourCC;
use project_wormhole_test_support::plugin::*;

/// Two keywords holding the same fields, one plain and one compressed.
fn keyword_plugin() -> Vec<u8> {
    let fields = keyword_fields("TestKeyword");
    let records = [
        record(b"KYWD", 0, 0x801, &fields),
        compressed_record(b"KYWD", 0x802, &fields),
    ]
    .concat();
    [file_header(3), group(*b"KYWD", TOP, &records)].concat()
}

fn cell_plugin() -> Vec<u8> {
    [keyword_plugin(), interior_cell_group(0x900, 0x901)].concat()
}

fn raw(data: &[u8], threads: usize) -> ESRaw<'_> {
    let (rest, plugin) = ESRaw::parse_as_objects(data, threads).unwrap();
    assert!(rest.is_empty(), "{} bytes left over", rest.len());
    plugin
}

/// Follow the only item of each group down to the group that holds the records.
fn labels_down_to_records(object: &RawESObject) -> Vec<GroupLabel> {
    match object {
        RawESObject::Record(_) => Vec::new(),
        RawESObject::Group(group) => {
            let mut labels = vec![group.header.label.clone()];
            labels.extend(labels_down_to_records(group.data.last().unwrap()));
            labels
        }
    }
}

#[test]
fn raw_reads_file_header() {
    let data = keyword_plugin();
    assert_eq!(raw(&data, 1).header.get_object_count(), Some(&3));
}

#[test]
fn raw_counts_groups_and_records_with_and_without_threads() {
    let data = cell_plugin();
    // Keywords: 1 group + 2 records. Cell: 5 groups + 1 cell + 1 reference.
    assert_eq!(raw(&data, 1).get_full_object_count(), 10);
    assert_eq!(raw(&data, 2).get_full_object_count(), 10);
}

#[test]
fn raw_keeps_group_nesting() {
    let data = cell_plugin();
    let cell = FormId(0x900);
    assert_eq!(
        labels_down_to_records(&raw(&data, 1).objects[1]),
        [
            GroupLabel::Top(FourCC(*b"CELL")),
            GroupLabel::InteriorCellBlock(0),
            GroupLabel::InteriorCellSubBlock(0),
            GroupLabel::CellChildren(cell),
            GroupLabel::CellTemporaryChildren(cell),
        ]
    );
}

#[test]
fn raw_rejects_truncated_group() {
    let data = keyword_plugin();
    let chopped = raw_count_or_none(&data[..data.len() - 1]);
    assert_ne!(chopped, Some(3), "a cut-off group was read as if it were whole");
}

fn raw_count_or_none(data: &[u8]) -> Option<usize> {
    ESRaw::parse_as_objects(data, 1).ok().map(|(_, p)| p.get_full_object_count())
}

#[test]
fn full_reads_plain_and_compressed_records_alike() {
    let data = keyword_plugin();
    let (_, plugin) = ESFull::parse_mt(&data).unwrap();

    let [TopGroup::KYWD(keywords)] = plugin.groups.as_slice() else {
        panic!("expected one keyword group, got {:?}", plugin.groups);
    };
    let ids: Vec<_> = keywords.data.iter().map(|k| k.header.form_id).collect();
    assert_eq!(ids, [FormId(0x801), FormId(0x802)]);

    for keyword in &keywords.data {
        let [KeywordField::EditorId(editor_id), KeywordField::Type(_)] = keyword.data.as_slice()
        else {
            panic!("unexpected fields: {:?}", keyword.data);
        };
        assert_eq!(editor_id.0, "TestKeyword");
    }
}

#[test]
fn mapped_indexes_records_by_form_id() {
    let plugin = ESMapped::parse(&keyword_plugin()).unwrap();
    assert_eq!(plugin.indices.len(), 2);
    assert!(plugin.indices.contains_key(&FormId(0x801)));
    assert!(plugin.indices.contains_key(&FormId(0x802)));
}

#[test]
fn field_larger_than_64k_uses_its_xxxx_size() {
    let contents = vec![7; 70_000];
    let data = [large_field(b"NVNM", &contents), field(b"EDID", b"A\0")].concat();

    let (rest, big) = RawField::parse(&data).unwrap();
    assert_eq!(&big.header.iden().0, b"NVNM");
    assert_eq!(big.data, contents);

    let (rest, next) = RawField::parse(rest).unwrap();
    assert_eq!(&next.header.iden().0, b"EDID");
    assert!(rest.is_empty());
}

#[test]
fn diff_sorts_records_into_updated_unchanged_and_added() {
    let keyword = |id, name| record(b"KYWD", 0, id, &keyword_fields(name));
    let plugin = |records: &[Vec<u8>]| {
        [file_header(3), group(*b"KYWD", TOP, &records.concat())].concat()
    };
    let old = plugin(&[keyword(0x801, "Same"), keyword(0x802, "Before")]);
    let new = plugin(&[keyword(0x801, "Same"), keyword(0x802, "After"), keyword(0x803, "New")]);

    let old = MappedESM::from(raw(&old, 1));
    let new = MappedESM::from(raw(&new, 1));
    let (updated, unchanged, added) = old.diff(&new);

    assert_eq!(updated, [&FormId(0x802)]);
    assert_eq!(unchanged, [&FormId(0x801)]);
    assert_eq!(added, [&FormId(0x803)]);
}

/// The newer object parser only reads the headers of top groups so far.
#[test]
fn object_parser_walks_every_top_level_object() {
    let data = cell_plugin();
    let mut rest = data.as_slice();
    let mut is_group = Vec::new();

    while !rest.is_empty() {
        let (next, object) = parse_es_object(rest).unwrap();
        is_group.push(object.is_group());
        rest = next;
    }
    assert_eq!(is_group, [false, true, true]);
}
