//! GIMP `.gpl` and Lospec `.hex` color palette importers/exporters.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SwatchPalette {
    pub name: String,
    pub colors: Vec<(u32, String)>,
}

impl SwatchPalette {
    pub fn parse_gpl(text: &str) -> Result<Self, String> {
        let mut name = "Imported".to_string();
        let mut colors = Vec::new();
        for line in text.lines() {
            let t = line.trim();
            if t.is_empty()
                || t.starts_with('#')
                || t == "GIMP Palette"
                || t.starts_with("Columns:")
            {
                continue;
            }
            if let Some(rest) = t.strip_prefix("Name:") {
                let n = rest.trim();
                if !n.is_empty() {
                    name = n.to_string();
                }
                continue;
            }
            let parts: Vec<&str> = t.split_whitespace().collect();
            if parts.len() >= 3 {
                if let (Ok(r), Ok(g), Ok(b)) = (
                    parts[0].parse::<u8>(),
                    parts[1].parse::<u8>(),
                    parts[2].parse::<u8>(),
                ) {
                    let label = if parts.len() > 3 {
                        parts[3..].join(" ")
                    } else {
                        format!("#{r:02x}{g:02x}{b:02x}")
                    };
                    let argb = 0xFF00_0000 | ((r as u32) << 16) | ((g as u32) << 8) | b as u32;
                    colors.push((argb, label));
                }
            }
        }
        Ok(Self { name, colors })
    }

    pub fn to_gpl(&self) -> String {
        let mut out = format!("GIMP Palette\nName: {}\nColumns: 8\n#\n", self.name);
        for (argb, label) in &self.colors {
            let r = (argb >> 16) & 0xFF;
            let g = (argb >> 8) & 0xFF;
            let b = argb & 0xFF;
            out.push_str(&format!("{r:3} {g:3} {b:3} {label}\n"));
        }
        out
    }

    pub fn parse_hex_lines(name: &str, text: &str) -> Self {
        let mut colors = Vec::new();
        for line in text.lines() {
            let hex = line.trim().trim_start_matches('#');
            if hex.len() == 6 && hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                if let Ok(rgb) = u32::from_str_radix(hex, 16) {
                    colors.push((0xFF00_0000 | rgb, format!("#{hex}")));
                }
            }
        }
        Self {
            name: name.to_string(),
            colors,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gpl_and_hex_roundtrip() {
        let pal = SwatchPalette {
            name: "Warm".into(),
            colors: vec![(0xFFFF_8F66, "Accent".into()), (0xFF14_161A, "BG".into())],
        };
        let gpl = pal.to_gpl();
        let parsed = SwatchPalette::parse_gpl(&gpl).unwrap();
        assert_eq!(parsed.name, "Warm");
        assert_eq!(parsed.colors.len(), 2);
        let hex_pal = SwatchPalette::parse_hex_lines("Simple", "ff8f66\n#14161a\n");
        assert_eq!(hex_pal.colors.len(), 2);
    }
}
