//! Font metadata catalog supporting weight matching, italic preference, and fallback chains.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FontRecord {
    pub family: String,
    pub style: String,
    pub weight: u16,
    pub italic: bool,
    pub variable: bool,
    pub scripts: Vec<String>,
    pub file_path: String,
}

#[derive(Clone, Debug, Default)]
pub struct FontCatalog {
    fonts: Vec<FontRecord>,
}

impl FontCatalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_defaults() -> Self {
        let mut cat = Self::new();
        cat.register(FontRecord {
            family: "Inter".into(),
            style: "Regular".into(),
            weight: 400,
            italic: false,
            variable: true,
            scripts: vec!["latin".into(), "cyrillic".into()],
            file_path: "fonts/Inter-Variable.ttf".into(),
        });
        cat.register(FontRecord {
            family: "Inter".into(),
            style: "Bold".into(),
            weight: 700,
            italic: false,
            variable: true,
            scripts: vec!["latin".into(), "cyrillic".into()],
            file_path: "fonts/Inter-Bold.ttf".into(),
        });
        cat.register(FontRecord {
            family: "JetBrains Mono".into(),
            style: "Regular".into(),
            weight: 400,
            italic: false,
            variable: false,
            scripts: vec!["latin".into(), "cyrillic".into()],
            file_path: "fonts/JetBrainsMono-Regular.ttf".into(),
        });
        cat
    }

    pub fn register(&mut self, record: FontRecord) {
        self.fonts.push(record);
    }

    pub fn families(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for f in &self.fonts {
            if !out.iter().any(|name| name.eq_ignore_ascii_case(&f.family)) {
                out.push(f.family.clone());
            }
        }
        out.sort();
        out
    }

    /// Find the closest font record for `(family, weight, italic)`.
    pub fn find_best(&self, family: &str, weight: u16, italic: bool) -> Option<&FontRecord> {
        let fam = family.trim();
        let candidates: Vec<&FontRecord> = self
            .fonts
            .iter()
            .filter(|f| f.family.eq_ignore_ascii_case(fam))
            .collect();
        let pool = if candidates.is_empty() {
            self.fonts.iter().collect()
        } else {
            candidates
        };
        pool.into_iter().min_by_key(|f| {
            let w_diff = (f.weight as i32 - weight as i32).unsigned_abs();
            let i_pen = if f.italic == italic { 0u32 } else { 200u32 };
            w_diff + i_pen
        })
    }

    pub fn supporting_script(&self, script: &str) -> Vec<&FontRecord> {
        let q = script.trim().to_ascii_lowercase();
        self.fonts
            .iter()
            .filter(|f| f.scripts.iter().any(|s| s.to_ascii_lowercase() == q))
            .collect()
    }

    pub fn len(&self) -> usize {
        self.fonts.len()
    }

    pub fn is_empty(&self) -> bool {
        self.fonts.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_closest_weight_and_script() {
        let cat = FontCatalog::with_defaults();
        let bold = cat.find_best("inter", 680, false).unwrap();
        assert_eq!(bold.weight, 700);
        assert_eq!(cat.supporting_script("cyrillic").len(), 3);
        assert_eq!(cat.families().len(), 2);
    }
}
