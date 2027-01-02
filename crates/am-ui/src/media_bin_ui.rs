//! Project media bin UI state: filtering by kind, search, missing-asset badges, and sorting.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKindFilter {
    All,
    Video,
    Image,
    Audio,
    Font,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MediaBinItem {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub kind: MediaKindFilter,
    pub size_bytes: u64,
    pub missing: bool,
}

#[derive(Debug, Clone, Default)]
pub struct MediaBinState {
    pub items: Vec<MediaBinItem>,
    pub filter: Option<MediaKindFilter>,
    pub query: String,
}

impl MediaBinState {
    pub fn filtered(&self) -> Vec<&MediaBinItem> {
        let q = self.query.trim().to_ascii_lowercase();
        let f = self.filter.unwrap_or(MediaKindFilter::All);
        self.items
            .iter()
            .filter(|i| f == MediaKindFilter::All || i.kind == f)
            .filter(|i| q.is_empty() || i.name.to_ascii_lowercase().contains(&q))
            .collect()
    }

    pub fn missing_count(&self) -> usize {
        self.items.iter().filter(|i| i.missing).count()
    }

    pub fn total_bytes(&self) -> u64 {
        self.items.iter().map(|i| i.size_bytes).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn media_bin_filters_and_counts_missing() {
        let bin = MediaBinState {
            items: vec![
                MediaBinItem {
                    id: 1,
                    name: "Intro.mp4".into(),
                    path: "Intro.mp4".into(),
                    kind: MediaKindFilter::Video,
                    size_bytes: 1000,
                    missing: false,
                },
                MediaBinItem {
                    id: 2,
                    name: "Beat.wav".into(),
                    path: "Beat.wav".into(),
                    kind: MediaKindFilter::Audio,
                    size_bytes: 500,
                    missing: true,
                },
            ],
            filter: Some(MediaKindFilter::Audio),
            query: String::new(),
        };
        assert_eq!(bin.filtered().len(), 1);
        assert_eq!(bin.missing_count(), 1);
        assert_eq!(bin.total_bytes(), 1500);
    }
}
