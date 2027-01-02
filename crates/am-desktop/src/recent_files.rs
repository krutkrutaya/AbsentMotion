//! Most-recently-used (MRU) project list with pinning, deduplication, and TSV serialization.

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentEntry {
    pub path: String,
    pub title: String,
    pub last_opened_unix_ms: u64,
    pub pinned: bool,
}

#[derive(Clone, Debug)]
pub struct RecentFiles {
    entries: Vec<RecentEntry>,
    max_entries: usize,
}

impl RecentFiles {
    pub fn new(max_entries: usize) -> Self {
        Self {
            entries: Vec::new(),
            max_entries: max_entries.max(1),
        }
    }

    pub fn record(&mut self, path: &str, title: &str, now_unix_ms: u64) {
        let p = path.trim();
        if p.is_empty() {
            return;
        }
        let mut was_pinned = false;
        if let Some(pos) = self.entries.iter().position(|e| e.path == p) {
            was_pinned = self.entries[pos].pinned;
            self.entries.remove(pos);
        }
        let clean_title = if title.trim().is_empty() {
            p.rsplit(['/', '\\']).next().unwrap_or(p).to_string()
        } else {
            title.trim().to_string()
        };
        self.entries.insert(
            0,
            RecentEntry {
                path: p.to_string(),
                title: clean_title,
                last_opened_unix_ms: now_unix_ms,
                pinned: was_pinned,
            },
        );
        self.trim();
    }

    pub fn set_pinned(&mut self, path: &str, pinned: bool) -> bool {
        let Some(e) = self.entries.iter_mut().find(|e| e.path == path) else {
            return false;
        };
        e.pinned = pinned;
        true
    }

    pub fn remove(&mut self, path: &str) -> bool {
        if let Some(pos) = self.entries.iter().position(|e| e.path == path) {
            self.entries.remove(pos);
            true
        } else {
            false
        }
    }

    pub fn ordered(&self) -> Vec<&RecentEntry> {
        let mut out: Vec<&RecentEntry> = self.entries.iter().collect();
        out.sort_by(|a, b| {
            b.pinned
                .cmp(&a.pinned)
                .then_with(|| b.last_opened_unix_ms.cmp(&a.last_opened_unix_ms))
        });
        out
    }

    pub fn to_tsv(&self) -> String {
        let mut out = String::new();
        for e in &self.entries {
            let safe_title = e.title.replace(['\t', '\n', '\r'], " ");
            let safe_path = e.path.replace(['\t', '\n', '\r'], "");
            out.push_str(&format!(
                "{}\t{}\t{}\t{}\n",
                e.last_opened_unix_ms,
                if e.pinned { "1" } else { "0" },
                safe_title,
                safe_path
            ));
        }
        out
    }

    pub fn from_tsv(text: &str, max_entries: usize) -> Self {
        let mut rf = Self::new(max_entries);
        for line in text.lines() {
            let mut parts = line.splitn(4, '\t');
            let (Some(ts), Some(pin), Some(title), Some(path)) =
                (parts.next(), parts.next(), parts.next(), parts.next())
            else {
                continue;
            };
            let Ok(last_opened_unix_ms) = ts.parse::<u64>() else {
                continue;
            };
            let path = path.trim();
            if path.is_empty() {
                continue;
            }
            rf.entries.push(RecentEntry {
                path: path.to_string(),
                title: title.to_string(),
                last_opened_unix_ms,
                pinned: pin == "1",
            });
        }
        rf.trim();
        rf
    }

    fn trim(&mut self) {
        while self.entries.len() > self.max_entries {
            if let Some(pos) = self.entries.iter().rposition(|e| !e.pinned) {
                self.entries.remove(pos);
            } else {
                break;
            }
        }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dedups_pins_and_roundtrips_tsv() {
        let mut rf = RecentFiles::new(2);
        rf.record("/a.amproj", "A", 10);
        rf.set_pinned("/a.amproj", true);
        rf.record("/b.amproj", "B", 20);
        rf.record("/c.amproj", "C", 30);
        let ordered = rf.ordered();
        assert_eq!(ordered.len(), 2);
        assert_eq!(ordered[0].path, "/a.amproj");
        assert_eq!(ordered[1].path, "/c.amproj");

        let back = RecentFiles::from_tsv(&rf.to_tsv(), 2);
        assert_eq!(back.ordered().len(), 2);
        assert_eq!(back.ordered()[0].path, "/a.amproj");
    }
}
