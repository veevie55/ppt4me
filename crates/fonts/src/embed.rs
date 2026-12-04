//! Permission checks and bounded TrueType preparation for PowerPoint font embedding.
//!
//! The OS/2 embedding flags control whether a face may be stored in a document. Unused glyphs
//! are emptied without renumbering when subsetting is allowed, so character maps and shaping
//! tables continue to address the same glyph IDs. A standalone face is wrapped as an uncompressed
//! Embedded OpenType file for the PPTX package.

use std::collections::BTreeSet;

use skrifa::raw::TableProvider;
use skrifa::raw::types::Tag;

use crate::FontFace;

/// Maximum bytes read from one face.
pub const MAX_FACE_BYTES: usize = 64 * 1024 * 1024;
const MAX_TABLES: usize = 256;
const MAX_COMPONENT_DEPTH: usize = 16;

/// Why a font face cannot be embedded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    Restricted,
    BitmapOnly,
    NotTrueType,
    Variable,
    TooLarge,
    Damaged,
}

impl Refusal {
    /// A user-facing explanation.
    pub fn reason(self) -> &'static str {
        match self {
            Self::Restricted => "its licence doesn't allow embedding",
            Self::BitmapOnly => "its licence allows bitmaps only",
            Self::NotTrueType => "it isn't a TrueType font",
            Self::Variable => "it is a variable font",
            Self::TooLarge => "it is too large",
            Self::Damaged => "the font file cannot be read",
        }
    }
}

/// A standalone TrueType face and the licence's view-only restriction.
#[derive(Clone, Debug)]
pub struct Prepared {
    pub data: Vec<u8>,
    pub preview_only: bool,
}

const RESTRICTED: u16 = 0x0002;
const PREVIEW_PRINT: u16 = 0x0004;
const EDITABLE: u16 = 0x0008;
const NO_SUBSETTING: u16 = 0x0100;
const BITMAP_ONLY: u16 = 0x0200;

/// Check the font's embedding licence and outline type. The returned boolean marks fonts that
/// PowerPoint may embed for preview and printing only.
pub fn permission(face: &FontFace) -> Result<bool, Refusal> {
    let font = face.skrifa().ok_or(Refusal::Damaged)?;
    let fs_type = font.os2().map(|table| table.fs_type()).unwrap_or(0);
    let usage = fs_type & 0x000f;
    if usage & RESTRICTED != 0 && usage & (PREVIEW_PRINT | EDITABLE) == 0 {
        return Err(Refusal::Restricted);
    }
    if fs_type & BITMAP_ONLY != 0 {
        return Err(Refusal::BitmapOnly);
    }
    if font.table_data(Tag::new(b"glyf")).is_none() || font.table_data(Tag::new(b"loca")).is_none() {
        return Err(Refusal::NotTrueType);
    }
    if face.is_variable() || font.table_data(Tag::new(b"fvar")).is_some() {
        return Err(Refusal::Variable);
    }
    Ok(usage & PREVIEW_PRINT != 0 && usage & EDITABLE == 0)
}

/// Create a readable standalone face, optionally emptying glyphs outside `keep`.
pub fn prepare(face: &FontFace, keep: Option<&BTreeSet<u32>>) -> Result<Prepared, Refusal> {
    let preview_only = permission(face)?;
    let font = face.skrifa().ok_or(Refusal::Damaged)?;
    let flags = font.os2().map(|table| table.fs_type()).unwrap_or(0);
    let mut total = 0usize;
    let mut tables = Vec::new();
    let records = font.table_directory().table_records();
    if records.len() > MAX_TABLES {
        return Err(Refusal::TooLarge);
    }
    for record in records {
        let tag = record.tag();
        let Some(data) = font.table_data(tag) else { continue };
        let bytes = data.as_bytes();
        total = total.saturating_add(bytes.len());
        if total > MAX_FACE_BYTES {
            return Err(Refusal::TooLarge);
        }
        tables.push((tag.to_be_bytes(), bytes.to_vec()));
    }
    if let Some(glyphs) = keep.filter(|_| flags & NO_SUBSETTING == 0) {
        subset(&mut tables, glyphs)?;
    }
    Ok(Prepared { data: write_sfnt(tables)?, preview_only })
}

fn table<'a>(tables: &'a [([u8; 4], Vec<u8>)], tag: &[u8; 4]) -> Option<&'a [u8]> {
    tables.iter().find(|(current, _)| current == tag).map(|(_, bytes)| bytes.as_slice())
}

fn table_mut<'a>(tables: &'a mut [([u8; 4], Vec<u8>)], tag: &[u8; 4]) -> Option<&'a mut Vec<u8>> {
    tables.iter_mut().find(|(current, _)| current == tag).map(|(_, bytes)| bytes)
}

fn u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    Some(u16::from_be_bytes([*bytes.get(offset)?, *bytes.get(offset + 1)?]))
}

fn u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_be_bytes([*bytes.get(offset)?, *bytes.get(offset + 1)?, *bytes.get(offset + 2)?, *bytes.get(offset + 3)?]))
}

fn glyph<'a>(glyf: &'a [u8], loca: &[u8], long_offsets: bool, id: usize) -> Option<&'a [u8]> {
    let (start, end) = if long_offsets {
        (u32_at(loca, id.checked_mul(4)?)? as usize, u32_at(loca, id.checked_mul(4)?.checked_add(4)?)? as usize)
    } else {
        (usize::from(u16_at(loca, id.checked_mul(2)?)?) * 2, usize::from(u16_at(loca, id.checked_mul(2)?.checked_add(2)?)?) * 2)
    };
    if end < start { None } else { glyf.get(start..end) }
}

fn components(data: &[u8]) -> Vec<u32> {
    const WORD_ARGS: u16 = 0x0001;
    const SCALE: u16 = 0x0008;
    const MORE: u16 = 0x0020;
    const XY_SCALE: u16 = 0x0040;
    const MATRIX: u16 = 0x0080;
    let Some(contours) = u16_at(data, 0).map(|value| value as i16) else { return Vec::new() };
    if contours >= 0 {
        return Vec::new();
    }
    let mut result = Vec::new();
    let mut at = 10usize;
    while let (Some(flags), Some(id)) = (u16_at(data, at), u16_at(data, at.saturating_add(2))) {
        result.push(u32::from(id));
        at = at.saturating_add(4 + if flags & WORD_ARGS != 0 { 4 } else { 2 });
        at = at.saturating_add(if flags & SCALE != 0 {
            2
        } else if flags & XY_SCALE != 0 {
            4
        } else if flags & MATRIX != 0 {
            8
        } else {
            0
        });
        if flags & MORE == 0 {
            break;
        }
    }
    result
}

fn subset(tables: &mut [([u8; 4], Vec<u8>)], requested: &BTreeSet<u32>) -> Result<(), Refusal> {
    let head = table(tables, b"head").ok_or(Refusal::Damaged)?;
    let long_offsets = u16_at(head, 50).ok_or(Refusal::Damaged)? != 0;
    let count = usize::from(u16_at(table(tables, b"maxp").ok_or(Refusal::Damaged)?, 4).ok_or(Refusal::Damaged)?);
    let glyf = table(tables, b"glyf").ok_or(Refusal::Damaged)?;
    let loca = table(tables, b"loca").ok_or(Refusal::Damaged)?;
    let mut kept: BTreeSet<u32> = requested.iter().copied().filter(|id| (*id as usize) < count).collect();
    kept.insert(0);
    let mut frontier: Vec<u32> = kept.iter().copied().collect();
    let mut depth = 0;
    while !frontier.is_empty() {
        let mut next = Vec::new();
        for id in frontier {
            let glyph = glyph(glyf, loca, long_offsets, id as usize).ok_or(Refusal::Damaged)?;
            for component in components(glyph) {
                if (component as usize) < count && kept.insert(component) {
                    next.push(component);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        depth += 1;
        if depth >= MAX_COMPONENT_DEPTH {
            return Err(Refusal::Damaged);
        }
        frontier = next;
    }
    let mut new_glyf = Vec::new();
    let mut new_loca = Vec::with_capacity(count.saturating_add(1).saturating_mul(4));
    for id in 0..count {
        let offset = u32::try_from(new_glyf.len()).map_err(|_| Refusal::TooLarge)?;
        new_loca.extend_from_slice(&offset.to_be_bytes());
        if kept.contains(&(id as u32)) {
            new_glyf.extend_from_slice(glyph(glyf, loca, long_offsets, id).ok_or(Refusal::Damaged)?);
            let aligned = new_glyf.len().div_ceil(4).saturating_mul(4);
            new_glyf.resize(aligned, 0);
        }
        if new_glyf.len() > MAX_FACE_BYTES {
            return Err(Refusal::TooLarge);
        }
    }
    let end = u32::try_from(new_glyf.len()).map_err(|_| Refusal::TooLarge)?;
    new_loca.extend_from_slice(&end.to_be_bytes());
    *table_mut(tables, b"glyf").ok_or(Refusal::Damaged)? = new_glyf;
    *table_mut(tables, b"loca").ok_or(Refusal::Damaged)? = new_loca;
    let head = table_mut(tables, b"head").ok_or(Refusal::Damaged)?;
    head.get_mut(50..52).ok_or(Refusal::Damaged)?.copy_from_slice(&1u16.to_be_bytes());
    Ok(())
}

fn checksum(bytes: &[u8]) -> u32 {
    bytes.chunks(4).fold(0u32, |sum, chunk| {
        let mut word = [0u8; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        sum.wrapping_add(u32::from_be_bytes(word))
    })
}

fn write_sfnt(mut tables: Vec<([u8; 4], Vec<u8>)>) -> Result<Vec<u8>, Refusal> {
    tables.sort_by_key(|(tag, _)| *tag);
    let count = u16::try_from(tables.len()).map_err(|_| Refusal::Damaged)?;
    if count == 0 {
        return Err(Refusal::Damaged);
    }
    if let Some(checksum_adjustment) = table_mut(&mut tables, b"head").and_then(|head| head.get_mut(8..12)) {
        checksum_adjustment.fill(0);
    }
    let power = 1u16.checked_shl((15 - count.leading_zeros().min(15)) as u32).ok_or(Refusal::Damaged)?;
    let search_range = power.saturating_mul(16);
    let entry_selector = 15u16.saturating_sub(power.leading_zeros() as u16);
    let range_shift = count.saturating_mul(16).saturating_sub(search_range);
    let mut out = Vec::new();
    out.extend_from_slice(&0x0001_0000u32.to_be_bytes());
    for value in [count, search_range, entry_selector, range_shift] {
        out.extend_from_slice(&value.to_be_bytes());
    }
    let mut offset = 12usize.saturating_add(16usize.saturating_mul(tables.len()));
    let mut head_offset = None;
    for (tag, data) in &tables {
        out.extend_from_slice(tag);
        out.extend_from_slice(&checksum(data).to_be_bytes());
        out.extend_from_slice(&u32::try_from(offset).map_err(|_| Refusal::TooLarge)?.to_be_bytes());
        out.extend_from_slice(&u32::try_from(data.len()).map_err(|_| Refusal::TooLarge)?.to_be_bytes());
        if tag == b"head" {
            head_offset = Some(offset);
        }
        offset = offset.saturating_add(data.len().div_ceil(4).saturating_mul(4));
        if offset > MAX_FACE_BYTES {
            return Err(Refusal::TooLarge);
        }
    }
    for (_, data) in &tables {
        out.extend_from_slice(data);
        out.resize(out.len().div_ceil(4).saturating_mul(4), 0);
    }
    if let Some(at) = head_offset {
        let adjustment_value = 0xB1B0_AFBAu32.wrapping_sub(checksum(&out));
        if let Some(adjustment) = out.get_mut(at.saturating_add(8)..at.saturating_add(12)) {
            adjustment.copy_from_slice(&adjustment_value.to_be_bytes());
        }
    }
    if out.len() > MAX_FACE_BYTES {
        return Err(Refusal::TooLarge);
    }
    Ok(out)
}

/// Wrap a standalone TrueType face in an uncompressed Embedded OpenType header.
pub fn eot(data: &[u8]) -> Result<Vec<u8>, Refusal> {
    let font = skrifa::FontRef::new(data).map_err(|_| Refusal::Damaged)?;
    let os2 = font.table_data(Tag::new(b"OS/2")).map(|table| table.as_bytes().to_vec()).unwrap_or_default();
    let head = font.table_data(Tag::new(b"head")).ok_or(Refusal::Damaged)?;
    let value16 = |offset| u16_at(&os2, offset).unwrap_or(0);
    let value32 = |offset| u32_at(&os2, offset).unwrap_or(0);
    let mut panose = [0u8; 10];
    if let Some(source) = os2.get(32..42) {
        panose.copy_from_slice(source);
    }
    let weight = match value16(4) {
        0 => 400,
        value => value,
    };
    let italic = u8::from(value16(62) & 1 != 0);
    let name = |id: u16| {
        skrifa::MetadataProvider::localized_strings(&font, skrifa::string::StringId::new(id))
            .english_or_first()
            .map(|value| value.to_string())
            .unwrap_or_default()
    };
    let mut header = Vec::new();
    header.extend_from_slice(&panose);
    header.push(1);
    header.push(italic);
    header.extend_from_slice(&u32::from(weight).to_le_bytes());
    header.extend_from_slice(&value16(8).to_le_bytes());
    header.extend_from_slice(&0x504cu16.to_le_bytes());
    for offset in [42, 46, 50, 54] {
        header.extend_from_slice(&value32(offset).to_le_bytes());
    }
    let (codepage1, codepage2) = if os2.len() >= 86 { (value32(78), value32(82)) } else { (1, 0) };
    header.extend_from_slice(&codepage1.to_le_bytes());
    header.extend_from_slice(&codepage2.to_le_bytes());
    header.extend_from_slice(&u32_at(head.as_bytes(), 8).unwrap_or(0).to_le_bytes());
    header.extend_from_slice(&[0; 16]);
    for id in [1, 2, 5, 4] {
        let text: Vec<u8> = name(id).encode_utf16().take(256).flat_map(u16::to_le_bytes).collect();
        header.extend_from_slice(&(text.len() as u16).to_le_bytes());
        header.extend_from_slice(&text);
    }
    header.extend_from_slice(&0u16.to_le_bytes());
    let total = 16usize.saturating_add(header.len()).saturating_add(data.len());
    if total > MAX_FACE_BYTES {
        return Err(Refusal::TooLarge);
    }
    let mut out = Vec::with_capacity(total);
    out.extend_from_slice(&u32::try_from(total).map_err(|_| Refusal::TooLarge)?.to_le_bytes());
    out.extend_from_slice(&u32::try_from(data.len()).map_err(|_| Refusal::TooLarge)?.to_le_bytes());
    out.extend_from_slice(&0x0002_0001u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&header);
    out.extend_from_slice(data);
    Ok(out)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used, clippy::unwrap_used)]

    use super::*;
    use crate::{FontDb, LAST_RESORT_FAMILY, embedded_sfnt};

    #[test]
    fn subset_is_a_valid_true_type_font_inside_eot() {
        let db = FontDb::with_font_dirs(Vec::new());
        let face = db.face(LAST_RESORT_FAMILY, "Light");
        let glyphs = BTreeSet::from([face.glyph_for('A')]);
        let prepared = prepare(&face, Some(&glyphs)).expect("the bundled TrueType font can be subset");
        assert!(skrifa::FontRef::new(&prepared.data).is_ok());
        let wrapped = eot(&prepared.data).expect("the subset can be wrapped in EOT");
        assert_eq!(embedded_sfnt(&wrapped), Some(prepared.data.as_slice()));
    }
}
