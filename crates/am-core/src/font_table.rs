//! Safe pure-Rust SFNT (TrueType/OpenType) header & table directory parser.
//!
//! Reads font metadata (`unitsPerEm`, `ascender`, `descender`, `lineGap`, `usWeightClass`,
//! `fsSelection` italic/bold flags, and family/subfamily names from the `name` table) with
//! strict bounds checking and zero `unsafe` code.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SfntTableRecord {
    pub tag: [u8; 4],
    pub checksum: u32,
    pub offset: u32,
    pub length: u32,
}

impl SfntTableRecord {
    pub fn tag_str(&self) -> &str {
        std::str::from_utf8(&self.tag).unwrap_or("????")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FontMetadata {
    pub sfnt_version: u32,
    pub is_cff: bool,
    pub num_tables: u16,
    pub units_per_em: Option<u16>,
    pub ascender: Option<i16>,
    pub descender: Option<i16>,
    pub line_gap: Option<i16>,
    pub weight_class: Option<u16>,
    pub is_bold: bool,
    pub is_italic: bool,
    pub family_name: Option<String>,
    pub subfamily_name: Option<String>,
    pub full_name: Option<String>,
    pub postscript_name: Option<String>,
    pub num_glyphs: Option<u16>,
    pub tables: Vec<SfntTableRecord>,
}

/// Parses an SFNT binary (`.ttf`/`.otf`) and extracts basic metrics and `name` records.
pub fn parse_sfnt_metadata(data: &[u8]) -> Result<FontMetadata, String> {
    if data.len() < 12 {
        return Err("font buffer shorter than SFNT offset table (12 bytes)".to_string());
    }
    let sfnt_version = read_u32_be(data, 0).ok_or("missing sfnt version")?;
    let is_tt = sfnt_version == 0x0001_0000 || sfnt_version == u32::from_be_bytes(*b"true");
    let is_cff = sfnt_version == u32::from_be_bytes(*b"OTTO");
    if !is_tt && !is_cff {
        return Err(format!("unsupported SFNT signature 0x{sfnt_version:08x}"));
    }

    let num_tables = read_u16_be(data, 4).ok_or("missing numTables")?;
    if num_tables == 0 || num_tables > 512 {
        return Err(format!("implausible table count {num_tables}"));
    }
    let dir_end = 12usize
        .checked_add((num_tables as usize).saturating_mul(16))
        .ok_or("table directory overflow")?;
    if dir_end > data.len() {
        return Err("truncated SFNT table directory".to_string());
    }

    let mut tables = Vec::with_capacity(num_tables as usize);
    for i in 0..num_tables as usize {
        let base = 12 + i * 16;
        let tag = [data[base], data[base + 1], data[base + 2], data[base + 3]];
        let checksum = read_u32_be(data, base + 4).unwrap_or(0);
        let offset = read_u32_be(data, base + 8).unwrap_or(0);
        let length = read_u32_be(data, base + 12).unwrap_or(0);
        tables.push(SfntTableRecord {
            tag,
            checksum,
            offset,
            length,
        });
    }

    let table_slice = |tag: &[u8; 4]| -> Option<&[u8]> {
        let rec = tables.iter().find(|t| &t.tag == tag)?;
        let start = rec.offset as usize;
        let end = start.checked_add(rec.length as usize)?;
        data.get(start..end)
    };

    let units_per_em = table_slice(b"head").and_then(|t| read_u16_be(t, 18));
    let num_glyphs = table_slice(b"maxp").and_then(|t| read_u16_be(t, 4));
    let (ascender, descender, line_gap) = match table_slice(b"hhea") {
        Some(t) => (read_i16_be(t, 4), read_i16_be(t, 6), read_i16_be(t, 8)),
        None => (None, None, None),
    };
    let (weight_class, is_bold, is_italic) = match table_slice(b"OS/2") {
        Some(t) => {
            let wc = read_u16_be(t, 4);
            let fs = read_u16_be(t, 62).unwrap_or(0);
            (
                wc,
                (fs & (1 << 5)) != 0 || wc.unwrap_or(400) >= 600,
                (fs & 1) != 0,
            )
        }
        None => (None, false, false),
    };

    let (family_name, subfamily_name, full_name, postscript_name) = match table_slice(b"name") {
        Some(t) => parse_name_table(t),
        None => (None, None, None, None),
    };

    Ok(FontMetadata {
        sfnt_version,
        is_cff,
        num_tables,
        units_per_em,
        ascender,
        descender,
        line_gap,
        weight_class,
        is_bold,
        is_italic,
        family_name,
        subfamily_name,
        full_name,
        postscript_name,
        num_glyphs,
        tables,
    })
}

fn parse_name_table(
    table: &[u8],
) -> (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
) {
    let mut family = None;
    let mut subfamily = None;
    let mut full = None;
    let mut ps = None;

    let Some(count) = read_u16_be(table, 2) else {
        return (None, None, None, None);
    };
    let Some(storage_off) = read_u16_be(table, 4) else {
        return (None, None, None, None);
    };
    let max_records = (count as usize).min(256);
    for i in 0..max_records {
        let base = 6 + i * 12;
        let Some(platform_id) = read_u16_be(table, base) else {
            break;
        };
        let Some(name_id) = read_u16_be(table, base + 6) else {
            break;
        };
        let Some(str_len) = read_u16_be(table, base + 8) else {
            break;
        };
        let Some(str_off) = read_u16_be(table, base + 10) else {
            break;
        };
        let start = (storage_off as usize).saturating_add(str_off as usize);
        let end = start.saturating_add(str_len as usize);
        let Some(raw) = table.get(start..end) else {
            continue;
        };

        let decoded = if platform_id == 3 || platform_id == 0 {
            decode_utf16_be(raw)
        } else if platform_id == 1 {
            Some(raw.iter().map(|&b| b as char).collect())
        } else {
            None
        };
        let Some(text) = decoded
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
        else {
            continue;
        };

        match name_id {
            1 if family.is_none() || platform_id == 3 => family = Some(text),
            2 if subfamily.is_none() || platform_id == 3 => subfamily = Some(text),
            4 if full.is_none() || platform_id == 3 => full = Some(text),
            6 if ps.is_none() || platform_id == 3 => ps = Some(text),
            _ => {}
        }
    }
    (family, subfamily, full, ps)
}

fn decode_utf16_be(bytes: &[u8]) -> Option<String> {
    if bytes.len() % 2 != 0 {
        return None;
    }
    let units: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    Some(String::from_utf16_lossy(&units))
}

fn read_u16_be(data: &[u8], off: usize) -> Option<u16> {
    let b = data.get(off..off.checked_add(2)?)?;
    Some(u16::from_be_bytes([b[0], b[1]]))
}

fn read_i16_be(data: &[u8], off: usize) -> Option<i16> {
    let b = data.get(off..off.checked_add(2)?)?;
    Some(i16::from_be_bytes([b[0], b[1]]))
}

fn read_u32_be(data: &[u8], off: usize) -> Option<u32> {
    let b = data.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_synthetic_sfnt_with_head_and_name() {
        let mut buf = Vec::new();
        // SFNT header: TrueType, 2 tables.
        buf.extend_from_slice(&0x0001_0000u32.to_be_bytes());
        buf.extend_from_slice(&2u16.to_be_bytes());
        buf.extend_from_slice(&[0u8; 6]);
        // Table records: head @ 44 (len 24), name @ 68
        let mut head = vec![0u8; 24];
        head[18..20].copy_from_slice(&2048u16.to_be_bytes());
        let name_utf16: Vec<u8> = "Absent"
            .encode_utf16()
            .flat_map(|u| u.to_be_bytes())
            .collect();
        let mut name_tbl = Vec::new();
        name_tbl.extend_from_slice(&0u16.to_be_bytes()); // format
        name_tbl.extend_from_slice(&1u16.to_be_bytes()); // count
        name_tbl.extend_from_slice(&18u16.to_be_bytes()); // storage offset
                                                          // record: platform=3, enc=1, lang=0x409, nameId=1, len, off=0
        name_tbl.extend_from_slice(&3u16.to_be_bytes());
        name_tbl.extend_from_slice(&1u16.to_be_bytes());
        name_tbl.extend_from_slice(&0x0409u16.to_be_bytes());
        name_tbl.extend_from_slice(&1u16.to_be_bytes());
        name_tbl.extend_from_slice(&(name_utf16.len() as u16).to_be_bytes());
        name_tbl.extend_from_slice(&0u16.to_be_bytes());
        name_tbl.extend_from_slice(&name_utf16);

        let head_off = 12 + 32;
        let name_off = head_off + head.len();
        buf.extend_from_slice(b"head");
        buf.extend_from_slice(&0u32.to_be_bytes());
        buf.extend_from_slice(&(head_off as u32).to_be_bytes());
        buf.extend_from_slice(&(head.len() as u32).to_be_bytes());
        buf.extend_from_slice(b"name");
        buf.extend_from_slice(&0u32.to_be_bytes());
        buf.extend_from_slice(&(name_off as u32).to_be_bytes());
        buf.extend_from_slice(&(name_tbl.len() as u32).to_be_bytes());
        buf.extend_from_slice(&head);
        buf.extend_from_slice(&name_tbl);

        let meta = parse_sfnt_metadata(&buf).unwrap();
        assert_eq!(meta.units_per_em, Some(2048));
        assert_eq!(meta.family_name.as_deref(), Some("Absent"));
    }

    #[test]
    fn rejects_invalid_or_truncated_font() {
        assert!(parse_sfnt_metadata(b"not a font").is_err());
        assert!(parse_sfnt_metadata(&[0u8; 4]).is_err());
    }
}
