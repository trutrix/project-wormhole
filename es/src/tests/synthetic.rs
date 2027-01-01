//! Tests that build small plugins in memory, so no game files are needed.

use std::io::Write;

use crate::{
    dev::*,
    es::{es_object::{ESObject, parse_es_objects}, es_record::ESRecordTyped, full::ESFull, mapped::ESMapped, raw::ESRaw},
    groups::prelude::{CellChildItem, QuestChild, TopGroup},
    records::all::*,
};

// ====================================================================================================
// Builders
// ====================================================================================================

fn field(iden: &[u8; 4], data: &[u8]) -> Vec<u8> {
    [&iden[..], &(data.len() as u16).to_le_bytes(), data].concat()
}

fn record_with_flags(iden: &[u8; 4], form_id: u32, flags: u32, data: &[u8]) -> Vec<u8> {
    [&iden[..], &(data.len() as u32).to_le_bytes(), &flags.to_le_bytes(), &form_id.to_le_bytes(), &[0; 8], data].concat()
}

fn record(iden: &[u8; 4], form_id: u32, data: &[u8]) -> Vec<u8> {
    record_with_flags(iden, form_id, 0, data)
}

fn named(iden: &[u8; 4], form_id: u32, name: &str) -> Vec<u8> {
    record(iden, form_id, &field(b"EDID", format!("{name}\0").as_bytes()))
}

fn compressed(iden: &[u8; 4], form_id: u32, data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).unwrap();
    let packed = [&(data.len() as u32).to_le_bytes()[..], &encoder.finish().unwrap()].concat();
    record_with_flags(iden, form_id, 0x00040000, &packed)
}

fn group(label: [u8; 4], type_: u32, items: &[Vec<u8>]) -> Vec<u8> {
    let data = items.concat();
    [&b"GRUP"[..], &(data.len() as u32 + 24).to_le_bytes(), &label, &type_.to_le_bytes(), &[0; 8], &data].concat()
}

fn child_group(parent: u32, type_: u32, items: &[Vec<u8>]) -> Vec<u8> {
    group(parent.to_le_bytes(), type_, items)
}

fn file_header() -> Vec<u8> {
    let hedr = [&1.0f32.to_le_bytes()[..], &[0; 8]].concat();
    record(b"TES4", 0, &field(b"HEDR", &hedr))
}

/// A keyword, an interior cell, a worldspace, a quest with dialog, and a group nobody knows
fn plugin() -> Vec<u8> {
    let interior = group(*b"CELL", 0, &[
        group([0; 4], 2, &[group([0; 4], 3, &[
            named(b"CELL", 0x20, "TestCell"),
            child_group(0x20, 6, &[
                child_group(0x20, 8, &[named(b"REFR", 0x21, "PersistentRef")]),
                child_group(0x20, 9, &[named(b"ACHR", 0x22, "TestActor"), named(b"PARW", 0x23, "PlacedArrow")]),
            ]),
            named(b"CELL", 0x24, "EmptyCell"),
        ])])
    ]);

    let world = group(*b"WRLD", 0, &[
        named(b"WRLD", 0x30, "TestWorld"),
        child_group(0x30, 1, &[
            named(b"CELL", 0x31, "PersistentCell"),
            child_group(0x31, 6, &[child_group(0x31, 8, &[named(b"REFR", 0x32, "WorldRef")])]),
            group([0; 4], 4, &[group([0; 4], 5, &[
                named(b"CELL", 0x33, "ExteriorCell"),
                child_group(0x33, 6, &[child_group(0x33, 9, &[named(b"REFR", 0x34, "ExteriorRef")])]),
            ])]),
        ]),
        named(b"WRLD", 0x35, "EmptyWorld"),
    ]);

    let quest = group(*b"QUST", 0, &[
        named(b"QUST", 0x40, "TestQuest"),
        child_group(0x40, 10, &[
            named(b"DLBR", 0x41, "TestBranch"),
            named(b"DIAL", 0x42, "TestTopic"),
            child_group(0x42, 7, &[named(b"INFO", 0x43, "TestInfo")]),
            named(b"SCEN", 0x44, "TestScene"),
        ]),
    ]);

    [
        file_header(),
        group(*b"KYWD", 0, &[named(b"KYWD", 0x10, "TestKeyword")]),
        interior,
        world,
        quest,
        group(*b"ZZZZ", 0, &[named(b"ZZZZ", 0x50, "Mystery")]),
    ].concat()
}

const ALL_FORM_IDS: [u32; 17] = [
    0, 0x10, 0x20, 0x21, 0x22, 0x23, 0x24, 0x30, 0x31, 0x32, 0x33, 0x34, 0x35, 0x40, 0x41, 0x42, 0x43,
];

// ====================================================================================================
// Whole plugins
// ====================================================================================================

#[test]
fn objects_keep_every_record_and_group() {
    let data = plugin();
    let (rest, objects) = parse_es_objects(&data).unwrap();
    assert!(rest.is_empty());
    assert_eq!(objects.len(), 6);

    let mut ids = Vec::new();
    let mut idens = Vec::new();
    for object in &objects {
        object.for_each_record(&mut |record| {
            ids.push(record.form_id().clone());
            idens.push(record.iden().0);
        });
    }

    let expected: Vec<FormId> = ALL_FORM_IDS.iter().chain(&[0x44, 0x50]).map(|id| form_id(*id)).collect();
    assert_eq!(ids, expected);
    assert!(idens.contains(b"PARW") && idens.contains(b"ZZZZ"));
}

fn form_id(id: u32) -> FormId {
    FormId::parse(&id.to_le_bytes()).unwrap().1
}

#[test]
fn full_has_nested_groups() {
    let data = plugin();
    let (_, single) = ESFull::parse(&data).unwrap();
    let (_, threaded) = ESFull::parse_mt(&data).unwrap();

    for esm in [single, threaded] {
        assert_eq!(esm.groups.len(), 5);

        let TopGroup::CELL(cells) = &esm.groups[1] else { panic!("expected cells") };
        let cells = &cells.data[0].data[0].data;
        assert_eq!(cells.len(), 2);
        let children = cells[0].children.as_ref().unwrap();
        assert_eq!(children.persistent_children.as_ref().unwrap().children.len(), 1);
        let temporary = &children.temporary_children.as_ref().unwrap().children;
        assert!(matches!(temporary[0], CellChildItem::ActorReference(_)));
        assert!(matches!(temporary[1], CellChildItem::Unhandled(_)));
        assert!(cells[1].children.is_none());

        let TopGroup::WRLD(worlds) = &esm.groups[2] else { panic!("expected worlds") };
        assert_eq!(worlds.data.len(), 2);
        let children = worlds.data[0].children.as_ref().unwrap();
        assert!(children.cell.as_ref().unwrap().children.is_some());
        assert!(children.blocks[0].data[0].data[0].children.is_some());

        let TopGroup::QUST(quests) = &esm.groups[3] else { panic!("expected quests") };
        let children = &quests.data[0].children.as_ref().unwrap().data;
        assert_eq!(children.len(), 3);
        let QuestChild::Dialog(dialog) = &children[1] else { panic!("expected dialog") };
        assert_eq!(dialog.children.as_ref().unwrap().data.len(), 1);

        assert!(matches!(esm.groups[4], TopGroup::Unhandled(_)));
    }
}

#[test]
fn mapped_indexes_nested_records() {
    let esm = ESMapped::parse(&plugin()).unwrap();
    // The placed arrow has no definition, and the file header is stored separately
    for id in ALL_FORM_IDS.iter().chain(&[0x44]).filter(|id| !matches!(**id, 0 | 0x23)) {
        assert!(esm.indices.contains_key(&form_id(*id)), "{id:#x} is missing");
    }
    assert_eq!(esm.unhandled.len(), 1);
}

#[test]
fn raw_reads_the_same_plugin() {
    let data = plugin();
    let (_, esm) = ESRaw::parse_as_objects(&data, 1).unwrap();
    assert_eq!(esm.objects.len(), 5);
}

#[test]
fn truncated_plugins_never_panic() {
    let data = plugin();
    for end in 0..data.len() {
        let cut = &data[..end];
        let _ = parse_es_objects(cut);
        let _ = ESFull::parse(cut);
        let _ = ESFull::parse_mt(cut);
        let _ = ESMapped::parse(cut);
    }
    // Cut inside the last record
    assert!(parse_es_objects(&data[..data.len() - 1]).is_err());
    assert!(ESFull::parse(&data[..data.len() - 1]).is_err());
}

// ====================================================================================================
// Records
// ====================================================================================================

#[test]
fn compressed_record_equals_plain_record() {
    let fields = field(b"EDID", b"TestKeyword\0");
    let plain = Keyword::parse(&record(b"KYWD", 1, &fields)).unwrap().1;
    let packed = Keyword::parse(&compressed(b"KYWD", 1, &fields)).unwrap().1;
    assert_eq!(format!("{:?}", plain.data), format!("{:?}", packed.data));
    assert!(format!("{:?}", packed.data).contains("TestKeyword"));

    // Objects take another path
    let data = compressed(b"KYWD", 1, &fields);
    let (_, objects) = parse_es_objects(&data).unwrap();
    assert!(format!("{:?}", objects[0].as_record().unwrap()).contains("TestKeyword"));
}

#[test]
fn corrupt_compressed_record_is_not_lost() {
    let data = record_with_flags(b"KYWD", 1, 0x00040000, &[8, 0, 0, 0, 1, 2, 3, 4]);
    assert!(Keyword::parse(&data).is_err());

    // Objects keep the bytes instead, so one bad record does not stop the whole plugin
    let (_, objects) = parse_es_objects(&data).unwrap();
    assert!(matches!(objects[0].as_record().unwrap(), ESRecordTyped::Unhandled(_, raw) if raw.0 == data[24..]));
}

#[test]
fn large_field_uses_the_size_in_front_of_it() {
    let text = vec![b'a'; 70_000];
    let big = [field(b"XXXX", &(text.len() as u32).to_le_bytes()), b"EDID\0\0".to_vec(), text, field(b"ZZZZ", &[7])].concat();
    let keyword = Keyword::parse(&record(b"KYWD", 1, &big)).unwrap().1;
    assert_eq!(keyword.data.len(), 2);
    assert!(format!("{:?}", keyword.data[0]).len() > 70_000);
    assert!(matches!(&keyword.data[1], KeywordField::Unhandled(iden, data) if iden.0 == *b"ZZZZ" && data == &[7]));
}

#[test]
fn bad_field_does_not_hide_the_ones_after_it() {
    // A form id needs four bytes
    let fields = [field(b"XCIM", &[1]), field(b"EDID", b"AfterBadField\0")].concat();
    let cell = Cell::parse(&record(b"CELL", 1, &fields)).unwrap().1;
    assert!(matches!(&cell.record.data[0], CellField::Unhandled(_, data) if data == &[1]));
    assert!(format!("{:?}", cell.record.data[1]).contains("AfterBadField"));
}

#[test]
fn check_reports_what_does_not_fit() {
    use crate::es::check::{FieldCheck, check_plugin};

    assert!(check_plugin(&plugin()).unwrap().problems.is_empty());
    assert_eq!(check_plugin(&plugin()).unwrap().records, 19);

    let fields = [field(b"XCIM", &[1]), field(b"XCIM", &[0; 6]), field(b"QQQQ", &[0; 3]), field(b"QQQQ", &[0; 3])].concat();
    let data = [
        file_header(),
        group(*b"CELL", 0, &[compressed(b"CELL", 1, &fields), record_with_flags(b"CELL", 2, 0x00040000, &[1; 9]), record(b"ZZZZ", 3, &[])])
    ].concat();
    let report = check_plugin(&data).unwrap();
    let count = |field: &str, check| report.problems[&("CELL".to_string(), field.to_string(), check)].count;

    assert_eq!(count("XCIM", FieldCheck::Mismatch), 1);
    assert_eq!(count("XCIM", FieldCheck::UnusedBytes), 1);
    assert_eq!(count("QQQQ", FieldCheck::Undefined), 2);
    assert_eq!(report.undefined_records["ZZZZ"], 1);
    assert_eq!(report.broken_records["CELL"], 1);
}

// ====================================================================================================
// Script data
// ====================================================================================================

fn text(s: &str) -> Vec<u8> {
    [&(s.len() as u16).to_le_bytes()[..], s.as_bytes()].concat()
}

fn property(name: &str, type_: u8, value: &[u8]) -> Vec<u8> {
    [text(name), vec![type_, 1], value.to_vec()].concat()
}

fn script(object_format: u16, properties: &[Vec<u8>]) -> Vec<u8> {
    [
        &6u16.to_le_bytes()[..], &object_format.to_le_bytes(), &1u16.to_le_bytes(),
        &text("TestScript"), &[0], &(properties.len() as u16).to_le_bytes(), &properties.concat()
    ].concat()
}

#[test]
fn script_properties() {
    let object = [0, 0, 5, 0, 0x34, 0x12, 0, 0];
    let members = [&2u32.to_le_bytes()[..], &property("a", 3, &9u32.to_le_bytes()), &property("b", 2, &text("hi"))].concat();
    let data = [
        script(2, &[
            property("object", 1, &object),
            property("struct", 7, &members),
            property("objects", 11, &[&2u32.to_le_bytes()[..], &object, &object].concat()),
            property("structs", 17, &[&1u32.to_le_bytes()[..], &members].concat()),
            property("last", 5, &[1]),
        ]),
        vec![0xAA, 0xBB]
    ].concat();

    let (_, vmad) = VirtualMachineAdapter::parse(&data).unwrap();
    let values: Vec<_> = vmad.scripts[0].properties.iter().map(|p| &p.value).collect();
    let expected = VMADObjectRef::V2((0, 5, form_id(0x1234)));

    assert_eq!(values[0], &VMADPropertyValue::Object(expected));
    assert!(matches!(values[1], VMADPropertyValue::Struct(s) if s.values.len() == 2));
    assert!(matches!(values[2], VMADPropertyValue::ObjectArray(a) if a.len() == 2));
    assert!(matches!(values[3], VMADPropertyValue::StructArray(a) if a[0].values.len() == 2));
    assert_eq!(vmad.scripts[0].properties[4].name.0, "last");
    assert_eq!(vmad.fragments.0, [0xAA, 0xBB]);

    let data = script(1, &[property("object", 1, &[0x34, 0x12, 0, 0, 5, 0, 0, 0])]);
    let (_, vmad) = VirtualMachineAdapter::parse(&data).unwrap();
    assert_eq!(vmad.scripts[0].properties[0].value, VMADPropertyValue::Object(VMADObjectRef::V1((form_id(0x1234), 5, 0))));
}
