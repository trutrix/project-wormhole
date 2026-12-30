//! Builds plugin (ESM / ESP / ESL) data with the 24 byte headers used since Fallout 3.

/// Record flag for zlib compressed data.
pub const COMPRESSED: u32 = 0x0004_0000;

// Group types
pub const TOP: u32 = 0;
pub const WORLD_CHILDREN: u32 = 1;
pub const INTERIOR_BLOCK: u32 = 2;
pub const INTERIOR_SUB_BLOCK: u32 = 3;
pub const CELL_CHILDREN: u32 = 6;
pub const CELL_TEMPORARY_CHILDREN: u32 = 9;

pub fn field(iden: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let size = u16::try_from(data.len()).expect("use large_field");
    [&iden[..], &size.to_le_bytes(), data].concat()
}

/// A field whose size is stored in a leading `XXXX` field, as the games do above 65535 bytes.
pub fn large_field(iden: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let size = (data.len() as u32).to_le_bytes();
    [&field(b"XXXX", &size)[..], iden, &[0, 0], data].concat()
}

pub fn record(iden: &[u8; 4], flags: u32, form_id: u32, data: &[u8]) -> Vec<u8> {
    [
        &iden[..],
        &(data.len() as u32).to_le_bytes(),
        &flags.to_le_bytes(),
        &form_id.to_le_bytes(),
        &[0; 8], // version control
        data,
    ]
    .concat()
}

pub fn compressed_record(iden: &[u8; 4], form_id: u32, data: &[u8]) -> Vec<u8> {
    let real_size = (data.len() as u32).to_le_bytes();
    let body = [&real_size[..], &crate::zlib(data)].concat();
    record(iden, COMPRESSED, form_id, &body)
}

/// The size of a group includes its own header, unlike the size of a record.
pub fn group(label: [u8; 4], group_type: u32, data: &[u8]) -> Vec<u8> {
    [
        &b"GRUP"[..],
        &(data.len() as u32 + 24).to_le_bytes(),
        &label,
        &group_type.to_le_bytes(),
        &[0; 8], // version control
        data,
    ]
    .concat()
}

/// The `TES4` record that starts every plugin.
pub fn file_header(object_count: u32) -> Vec<u8> {
    let metadata = [
        1.0f32.to_le_bytes(),
        object_count.to_le_bytes(),
        0x800u32.to_le_bytes(),
    ]
    .concat();
    record(b"TES4", 0, 0, &field(b"HEDR", &metadata))
}

/// A keyword with an editor id and a type of 1.
pub fn keyword_fields(editor_id: &str) -> Vec<u8> {
    let name = [editor_id.as_bytes(), &[0]].concat();
    [field(b"EDID", &name), field(b"TNAM", &1u32.to_le_bytes())].concat()
}

/// A top group holding one interior cell (`cell_id`) with one placed reference (`refr_id`).
pub fn interior_cell_group(cell_id: u32, refr_id: u32) -> Vec<u8> {
    let cell = record(b"CELL", 0, cell_id, &field(b"EDID", b"TestCell\0"));
    let refr = record(b"REFR", 0, refr_id, &field(b"NAME", &0x801u32.to_le_bytes()));

    let label = cell_id.to_le_bytes();
    let temporary = group(label, CELL_TEMPORARY_CHILDREN, &refr);
    let children = group(label, CELL_CHILDREN, &temporary);

    let sub_block = group([0; 4], INTERIOR_SUB_BLOCK, &[cell, children].concat());
    let block = group([0; 4], INTERIOR_BLOCK, &sub_block);
    group(*b"CELL", TOP, &block)
}
