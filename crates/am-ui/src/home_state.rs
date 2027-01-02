//! Home screen project browser state: search, sorting, favorites, and folder filtering.
//!
//! Ported conceptually from `shared/kotlin/app/absentmotion/ui/home/HomeScreen.kt`.

/// Sort order for the project grid/list on the Home screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectSort {
    #[default]
    ModifiedDesc,
    TitleAsc,
    DurationDesc,
    FavoritesFirst,
}

/// Metadata card shown in the Home screen project browser.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeProjectEntry {
    pub id: String,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub duration_ms: u32,
    pub modified_epoch_ms: u64,
    pub favorite: bool,
    pub folder: Option<String>,
}

/// Stateful project browser controller backing `HomeScreen`.
#[derive(Debug, Clone, Default)]
pub struct HomeBrowserState {
    entries: Vec<HomeProjectEntry>,
    pub query: String,
    pub sort: ProjectSort,
    pub only_favorites: bool,
    pub active_folder: Option<String>,
}

impl HomeBrowserState {
    pub fn new(entries: Vec<HomeProjectEntry>) -> Self {
        Self {
            entries,
            ..Self::default()
        }
    }

    pub fn set_entries(&mut self, entries: Vec<HomeProjectEntry>) {
        self.entries = entries;
    }

    pub fn toggle_favorite(&mut self, project_id: &str) -> bool {
        let Some(entry) = self.entries.iter_mut().find(|e| e.id == project_id) else {
            return false;
        };
        entry.favorite = !entry.favorite;
        entry.favorite
    }

    /// Return filtered and sorted entries matching active query/folder/favorites flags.
    pub fn visible(&self) -> Vec<&HomeProjectEntry> {
        let q = self.query.trim().to_ascii_lowercase();
        let mut list: Vec<&HomeProjectEntry> = self
            .entries
            .iter()
            .filter(|e| !self.only_favorites || e.favorite)
            .filter(|e| match &self.active_folder {
                Some(f) => e.folder.as_deref() == Some(f.as_str()),
                None => true,
            })
            .filter(|e| {
                q.is_empty()
                    || e.title.to_ascii_lowercase().contains(&q)
                    || e.id.to_ascii_lowercase().contains(&q)
            })
            .collect();

        match self.sort {
            ProjectSort::ModifiedDesc => {
                list.sort_by(|a, b| b.modified_epoch_ms.cmp(&a.modified_epoch_ms));
            }
            ProjectSort::TitleAsc => {
                list.sort_by(|a, b| {
                    a.title
                        .to_ascii_lowercase()
                        .cmp(&b.title.to_ascii_lowercase())
                });
            }
            ProjectSort::DurationDesc => {
                list.sort_by(|a, b| b.duration_ms.cmp(&a.duration_ms));
            }
            ProjectSort::FavoritesFirst => {
                list.sort_by(|a, b| {
                    b.favorite
                        .cmp(&a.favorite)
                        .then_with(|| b.modified_epoch_ms.cmp(&a.modified_epoch_ms))
                });
            }
        }
        list
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn home_browser_filters_and_sorts() {
        let mut browser = HomeBrowserState::new(vec![
            HomeProjectEntry {
                id: "p1".into(),
                title: "Beta".into(),
                width: 1920,
                height: 1080,
                fps: 30,
                duration_ms: 5000,
                modified_epoch_ms: 100,
                favorite: false,
                folder: Some("Client".into()),
            },
            HomeProjectEntry {
                id: "p2".into(),
                title: "Alpha".into(),
                width: 1080,
                height: 1920,
                fps: 60,
                duration_ms: 15000,
                modified_epoch_ms: 200,
                favorite: true,
                folder: None,
            },
        ]);
        browser.sort = ProjectSort::TitleAsc;
        assert_eq!(browser.visible()[0].id, "p2");

        browser.only_favorites = true;
        assert_eq!(browser.visible().len(), 1);
        browser.only_favorites = false;
        browser.active_folder = Some("Client".into());
        assert_eq!(browser.visible()[0].id, "p1");
    }
}
