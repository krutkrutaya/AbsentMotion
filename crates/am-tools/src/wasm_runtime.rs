//! Pure-Rust WebAssembly v1 binary module parser, section validator, and LEB128 decoder.
//!
//! Validates untrusted plugin binaries before they reach a WASM runtime engine:
//! rejects truncated sections, overflowing LEB128 ints, excess memory pages, and
//! missing required exports.

use crate::sandbox::WASM_MAGIC_V1;

/// Maximum permitted section count inside a single tool module.
pub const MAX_WASM_SECTIONS: usize = 256;

/// Maximum declared initial linear memory pages (64 KiB each; 1024 pages = 64 MiB).
pub const MAX_INITIAL_MEMORY_PAGES: u32 = 1024;

/// Standard WebAssembly section identifiers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionId {
    Custom,
    Type,
    Import,
    Function,
    Table,
    Memory,
    Global,
    Export,
    Start,
    Element,
    Code,
    Data,
    DataCount,
    Unknown(u8),
}

impl SectionId {
    pub fn from_byte(b: u8) -> Self {
        match b {
            0 => Self::Custom,
            1 => Self::Type,
            2 => Self::Import,
            3 => Self::Function,
            4 => Self::Table,
            5 => Self::Memory,
            6 => Self::Global,
            7 => Self::Export,
            8 => Self::Start,
            9 => Self::Element,
            10 => Self::Code,
            11 => Self::Data,
            12 => Self::DataCount,
            other => Self::Unknown(other),
        }
    }
}

/// Kind of exported WASM item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportKind {
    Func,
    Table,
    Memory,
    Global,
}

impl ExportKind {
    fn from_byte(b: u8) -> Option<Self> {
        match b {
            0 => Some(Self::Func),
            1 => Some(Self::Table),
            2 => Some(Self::Memory),
            3 => Some(Self::Global),
            _ => None,
        }
    }
}

/// Parsed export entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmExport {
    pub name: String,
    pub kind: ExportKind,
    pub index: u32,
}

/// Parsed section header and payload length.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WasmSection {
    pub id: SectionId,
    pub offset: usize,
    pub size: usize,
}

/// Validated metadata extracted from a `.wasm` binary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmModuleInfo {
    pub total_bytes: usize,
    pub sections: Vec<WasmSection>,
    pub exports: Vec<WasmExport>,
    pub min_memory_pages: Option<u32>,
    pub max_memory_pages: Option<u32>,
    pub function_count: u32,
    pub code_body_count: u32,
}

impl WasmModuleInfo {
    /// Check whether this module exports a function with the given name.
    pub fn has_exported_func(&self, name: &str) -> bool {
        self.exports
            .iter()
            .any(|e| e.kind == ExportKind::Func && e.name == name)
    }

    /// Rough byte size of initial declared linear memory.
    pub fn initial_memory_bytes(&self) -> u64 {
        self.min_memory_pages.unwrap_or(0) as u64 * 65_536
    }
}

/// Parse and validate a WASM v1 binary without executing any code.
pub fn inspect_wasm_module(bytes: &[u8]) -> Result<WasmModuleInfo, String> {
    if bytes.len() < WASM_MAGIC_V1.len() || bytes[..8] != WASM_MAGIC_V1 {
        return Err("invalid WebAssembly v1 magic/version header".to_string());
    }

    let mut pos = 8usize;
    let mut sections = Vec::new();
    let mut exports = Vec::new();
    let mut min_memory_pages = None;
    let mut max_memory_pages = None;
    let mut function_count = 0u32;
    let mut code_body_count = 0u32;

    while pos < bytes.len() {
        if sections.len() >= MAX_WASM_SECTIONS {
            return Err("too many WASM sections".to_string());
        }
        let raw_id = bytes[pos];
        pos += 1;
        let id = SectionId::from_byte(raw_id);
        let size = read_leb_u32(bytes, &mut pos)? as usize;
        let end = pos
            .checked_add(size)
            .ok_or_else(|| "WASM section length overflow".to_string())?;
        if end > bytes.len() {
            return Err("truncated WASM section payload".to_string());
        }
        let payload = &bytes[pos..end];
        sections.push(WasmSection {
            id,
            offset: pos,
            size,
        });

        match id {
            SectionId::Function => {
                let mut sp = 0usize;
                function_count = read_leb_u32(payload, &mut sp)?;
            }
            SectionId::Memory => {
                let (min_p, max_p) = parse_memory_section(payload)?;
                if min_p > MAX_INITIAL_MEMORY_PAGES {
                    return Err(format!(
                        "WASM initial memory {min_p} pages exceeds limit {MAX_INITIAL_MEMORY_PAGES}"
                    ));
                }
                min_memory_pages = Some(min_p);
                max_memory_pages = max_p;
            }
            SectionId::Export => {
                exports = parse_export_section(payload)?;
            }
            SectionId::Code => {
                let mut sp = 0usize;
                code_body_count = read_leb_u32(payload, &mut sp)?;
            }
            _ => {}
        }
        pos = end;
    }

    if function_count != code_body_count {
        return Err(format!(
            "WASM function count ({function_count}) != code body count ({code_body_count})"
        ));
    }

    Ok(WasmModuleInfo {
        total_bytes: bytes.len(),
        sections,
        exports,
        min_memory_pages,
        max_memory_pages,
        function_count,
        code_body_count,
    })
}

fn read_leb_u32(bytes: &[u8], pos: &mut usize) -> Result<u32, String> {
    let mut result = 0u32;
    let mut shift = 0u32;
    loop {
        let &byte = bytes
            .get(*pos)
            .ok_or_else(|| "unexpected EOF reading LEB128 u32".to_string())?;
        *pos += 1;
        let low = (byte & 0x7f) as u32;
        if shift >= 28 && (low >> (32 - shift)) != 0 {
            return Err("LEB128 u32 overflow".to_string());
        }
        result |= low << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
        if shift > 35 {
            return Err("LEB128 u32 too long".to_string());
        }
    }
}

fn read_name(bytes: &[u8], pos: &mut usize) -> Result<String, String> {
    let len = read_leb_u32(bytes, pos)? as usize;
    let end = pos
        .checked_add(len)
        .ok_or_else(|| "WASM name length overflow".to_string())?;
    let slice = bytes
        .get(*pos..end)
        .ok_or_else(|| "truncated WASM name".to_string())?;
    *pos = end;
    std::str::from_utf8(slice)
        .map(str::to_string)
        .map_err(|_| "invalid UTF-8 in WASM name".to_string())
}

fn parse_memory_section(payload: &[u8]) -> Result<(u32, Option<u32>), String> {
    let mut sp = 0usize;
    let count = read_leb_u32(payload, &mut sp)?;
    if count == 0 {
        return Ok((0, None));
    }
    let flags = *payload
        .get(sp)
        .ok_or_else(|| "truncated memory flags".to_string())?;
    sp += 1;
    let min_pages = read_leb_u32(payload, &mut sp)?;
    let max_pages = if (flags & 0x01) != 0 {
        Some(read_leb_u32(payload, &mut sp)?)
    } else {
        None
    };
    if let Some(max_p) = max_pages {
        if max_p < min_pages {
            return Err("WASM memory max pages < min pages".to_string());
        }
    }
    Ok((min_pages, max_pages))
}

fn parse_export_section(payload: &[u8]) -> Result<Vec<WasmExport>, String> {
    let mut sp = 0usize;
    let count = read_leb_u32(payload, &mut sp)? as usize;
    if count > 4096 {
        return Err("too many WASM exports".to_string());
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let name = read_name(payload, &mut sp)?;
        let kind_byte = *payload
            .get(sp)
            .ok_or_else(|| "truncated export kind".to_string())?;
        sp += 1;
        let kind = ExportKind::from_byte(kind_byte)
            .ok_or_else(|| format!("invalid export kind byte {kind_byte}"))?;
        let index = read_leb_u32(payload, &mut sp)?;
        out.push(WasmExport { name, kind, index });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimal_valid_module_with_export_and_memory() {
        let mut bytes = WASM_MAGIC_V1.to_vec();
        // Function section: 1 func with type 0
        bytes.extend_from_slice(&[3, 2, 1, 0]);
        // Memory section: 1 memory, flags=1 (has max), min=2, max=8
        bytes.extend_from_slice(&[5, 4, 1, 1, 2, 8]);
        // Export section: 1 export "run" (func 0)
        bytes.extend_from_slice(&[7, 7, 1, 3, b'r', b'u', b'n', 0, 0]);
        // Code section: 1 empty body
        bytes.extend_from_slice(&[10, 4, 1, 2, 0, 0x0b]);

        let info = inspect_wasm_module(&bytes).unwrap();
        assert_eq!(info.function_count, 1);
        assert_eq!(info.min_memory_pages, Some(2));
        assert_eq!(info.max_memory_pages, Some(8));
        assert!(info.has_exported_func("run"));
        assert!(!info.has_exported_func("missing"));
        assert_eq!(info.initial_memory_bytes(), 131_072);
    }

    #[test]
    fn rejects_corrupt_and_truncated_modules() {
        assert!(inspect_wasm_module(b"not-wasm").is_err());
        let mut trunc = WASM_MAGIC_V1.to_vec();
        trunc.extend_from_slice(&[7, 20, 1]);
        assert!(inspect_wasm_module(&trunc).is_err());
    }
}
