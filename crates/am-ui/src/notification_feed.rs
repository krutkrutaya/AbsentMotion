//! Editor notification feed with severity levels, pinning, read tracking, and cap.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeSeverity {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeItem {
    pub id: u64,
    pub title: String,
    pub message: String,
    pub severity: NoticeSeverity,
    pub read: bool,
    pub pinned: bool,
    pub timestamp_ms: u64,
}

#[derive(Clone, Debug)]
pub struct NotificationFeed {
    items: Vec<NoticeItem>,
    next_id: u64,
    max_items: usize,
}

impl NotificationFeed {
    pub fn new(max_items: usize) -> Self {
        Self {
            items: Vec::new(),
            next_id: 1,
            max_items: max_items.max(1),
        }
    }

    pub fn push(
        &mut self,
        severity: NoticeSeverity,
        title: impl Into<String>,
        message: impl Into<String>,
        timestamp_ms: u64,
    ) -> u64 {
        let id = self.next_id;
        self.next_id = self.next_id.saturating_add(1);
        self.items.insert(
            0,
            NoticeItem {
                id,
                title: title.into(),
                message: message.into(),
                severity,
                read: false,
                pinned: false,
                timestamp_ms,
            },
        );
        while self.items.len() > self.max_items {
            if let Some(idx) = self.items.iter().rposition(|n| !n.pinned) {
                self.items.remove(idx);
            } else {
                break;
            }
        }
        id
    }

    pub fn mark_read(&mut self, id: u64) -> bool {
        let Some(item) = self.items.iter_mut().find(|n| n.id == id) else {
            return false;
        };
        item.read = true;
        true
    }

    pub fn mark_all_read(&mut self) {
        for item in &mut self.items {
            item.read = true;
        }
    }

    pub fn toggle_pin(&mut self, id: u64) -> bool {
        let Some(item) = self.items.iter_mut().find(|n| n.id == id) else {
            return false;
        };
        item.pinned = !item.pinned;
        true
    }

    pub fn unread_count(&self) -> usize {
        self.items.iter().filter(|n| !n.read).count()
    }

    pub fn by_severity(&self, severity: NoticeSeverity) -> Vec<&NoticeItem> {
        self.items
            .iter()
            .filter(|n| n.severity == severity)
            .collect()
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
    fn retains_pinned_items_and_tracks_unread() {
        let mut feed = NotificationFeed::new(2);
        let first = feed.push(NoticeSeverity::Warning, "Disk", "Low space", 100);
        feed.toggle_pin(first);
        let second = feed.push(NoticeSeverity::Info, "Saved", "Project saved", 200);
        feed.push(NoticeSeverity::Success, "Export", "Done", 300);
        assert_eq!(feed.len(), 2);
        assert!(feed.mark_read(first));
        assert!(!feed.mark_read(second));
        assert_eq!(feed.unread_count(), 1);
    }
}
