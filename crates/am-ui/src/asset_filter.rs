//! Asset browser filter, sort, and grouping state.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssetSortField {
    Name,
    SizeBytes,
    DurationMs,
    Kind,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortOrder {
    Asc,
    Desc,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AssetCard {
    pub id: u64,
    pub name: String,
    pub kind: String,
    pub size_bytes: u64,
    pub duration_ms: u64,
    pub favorite: bool,
    pub tags: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct AssetFilterState {
    pub query: String,
    pub kind_filter: Option<String>,
    pub favorites_only: bool,
    pub sort_by: AssetSortField,
    pub order: SortOrder,
}

impl Default for AssetFilterState {
    fn default() -> Self {
        Self {
            query: String::new(),
            kind_filter: None,
            favorites_only: false,
            sort_by: AssetSortField::Name,
            order: SortOrder::Asc,
        }
    }
}

impl AssetFilterState {
    pub fn apply<'a>(&self, items: &'a [AssetCard]) -> Vec<&'a AssetCard> {
        let q = self.query.trim().to_ascii_lowercase();
        let kind_q = self
            .kind_filter
            .as_deref()
            .map(|s| s.trim().to_ascii_lowercase())
            .filter(|s| !s.is_empty());
        let mut out: Vec<&'a AssetCard> = items
            .iter()
            .filter(|item| !self.favorites_only || item.favorite)
            .filter(|item| {
                kind_q
                    .as_ref()
                    .is_none_or(|k| item.kind.to_ascii_lowercase() == *k)
            })
            .filter(|item| {
                q.is_empty()
                    || item.name.to_ascii_lowercase().contains(&q)
                    || item
                        .tags
                        .iter()
                        .any(|t| t.to_ascii_lowercase().contains(&q))
            })
            .collect();

        out.sort_by(|a, b| {
            let ord = match self.sort_by {
                AssetSortField::Name => a
                    .name
                    .to_ascii_lowercase()
                    .cmp(&b.name.to_ascii_lowercase()),
                AssetSortField::SizeBytes => a.size_bytes.cmp(&b.size_bytes),
                AssetSortField::DurationMs => a.duration_ms.cmp(&b.duration_ms),
                AssetSortField::Kind => a
                    .kind
                    .to_ascii_lowercase()
                    .cmp(&b.kind.to_ascii_lowercase()),
            };
            match self.order {
                SortOrder::Asc => ord,
                SortOrder::Desc => ord.reverse(),
            }
        });
        out
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_favorites_kind_and_sorts_descending() {
        let items = vec![
            AssetCard {
                id: 1,
                name: "B.mp4".into(),
                kind: "video".into(),
                size_bytes: 500,
                duration_ms: 1000,
                favorite: true,
                tags: vec!["intro".into()],
            },
            AssetCard {
                id: 2,
                name: "A.mp4".into(),
                kind: "video".into(),
                size_bytes: 1200,
                duration_ms: 2000,
                favorite: true,
                tags: vec![],
            },
            AssetCard {
                id: 3,
                name: "C.png".into(),
                kind: "image".into(),
                size_bytes: 100,
                duration_ms: 0,
                favorite: false,
                tags: vec![],
            },
        ];
        let state = AssetFilterState {
            query: String::new(),
            kind_filter: Some("video".into()),
            favorites_only: true,
            sort_by: AssetSortField::SizeBytes,
            order: SortOrder::Desc,
        };
        let res = state.apply(&items);
        assert_eq!(res.len(), 2);
        assert_eq!(res[0].id, 2);
        assert_eq!(res[1].id, 1);
    }
}
