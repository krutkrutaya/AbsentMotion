//! In-memory project media catalog with search, kind filtering, and tag management.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Image,
    Audio,
    Font,
    Vector,
    Other,
}

impl MediaKind {
    pub fn from_extension(ext: &str) -> Self {
        match ext.trim_start_matches('.').to_ascii_lowercase().as_str() {
            "mp4" | "mov" | "mkv" | "webm" | "avi" => MediaKind::Video,
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "tga" | "gif" => MediaKind::Image,
            "wav" | "mp3" | "ogg" | "flac" | "m4a" | "aac" => MediaKind::Audio,
            "ttf" | "otf" | "woff" | "woff2" => MediaKind::Font,
            "svg" | "xml" | "fla" => MediaKind::Vector,
            _ => MediaKind::Other,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaItem {
    pub id: u64,
    pub name: String,
    pub path: String,
    pub kind: MediaKind,
    pub width: u32,
    pub height: u32,
    pub duration_ms: u64,
    pub size_bytes: u64,
    pub tags: Vec<String>,
    pub missing: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MediaIndex {
    items: Vec<MediaItem>,
    next_id: u64,
}

impl MediaIndex {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
        }
    }

    pub fn add(&mut self, mut item: MediaItem) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        item.id = id;
        self.items.push(item);
        id
    }

    pub fn remove(&mut self, id: u64) -> Option<MediaItem> {
        let pos = self.items.iter().position(|m| m.id == id)?;
        Some(self.items.remove(pos))
    }

    pub fn get(&self, id: u64) -> Option<&MediaItem> {
        self.items.iter().find(|m| m.id == id)
    }

    pub fn add_tag(&mut self, id: u64, tag: &str) -> bool {
        let clean = tag.trim().to_ascii_lowercase();
        if clean.is_empty() {
            return false;
        }
        let Some(item) = self.items.iter_mut().find(|m| m.id == id) else {
            return false;
        };
        if !item.tags.iter().any(|t| t == &clean) {
            item.tags.push(clean);
        }
        true
    }

    pub fn search(&self, query: &str, kind: Option<MediaKind>) -> Vec<&MediaItem> {
        let q = query.trim().to_ascii_lowercase();
        self.items
            .iter()
            .filter(|m| kind.is_none_or(|k| m.kind == k))
            .filter(|m| {
                q.is_empty()
                    || m.name.to_ascii_lowercase().contains(&q)
                    || m.path.to_ascii_lowercase().contains(&q)
                    || m.tags.iter().any(|t| t.contains(&q))
            })
            .collect()
    }

    pub fn missing_count(&self) -> usize {
        self.items.iter().filter(|m| m.missing).count()
    }

    pub fn total_bytes(&self) -> u64 {
        self.items
            .iter()
            .fold(0u64, |acc, m| acc.saturating_add(m.size_bytes))
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_by_kind_query_and_tags() {
        let mut idx = MediaIndex::new();
        let id = idx.add(MediaItem {
            id: 0,
            name: "Intro.mp4".into(),
            path: "/media/intro.mp4".into(),
            kind: MediaKind::from_extension("mp4"),
            width: 1920,
            height: 1080,
            duration_ms: 5000,
            size_bytes: 1024,
            tags: Vec::new(),
            missing: false,
        });
        idx.add(MediaItem {
            id: 0,
            name: "Click.wav".into(),
            path: "/sfx/click.wav".into(),
            kind: MediaKind::from_extension(".WAV"),
            width: 0,
            height: 0,
            duration_ms: 120,
            size_bytes: 256,
            tags: Vec::new(),
            missing: true,
        });
        assert!(idx.add_tag(id, "Opener"));
        assert_eq!(idx.search("opener", Some(MediaKind::Video)).len(), 1);
        assert_eq!(idx.missing_count(), 1);
        assert_eq!(idx.total_bytes(), 1280);
    }
}
