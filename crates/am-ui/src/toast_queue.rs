//! Transient toast notification queue with severity levels and TTL expiration.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToastItem {
    pub id: u64,
    pub kind: ToastKind,
    pub message: String,
    pub expires_at_ms: u64,
}

#[derive(Debug, Clone, Default)]
pub struct ToastQueue {
    next_id: u64,
    items: Vec<ToastItem>,
    pub max_visible: usize,
}

impl ToastQueue {
    pub fn new(max_visible: usize) -> Self {
        Self {
            next_id: 0,
            items: Vec::new(),
            max_visible: max_visible.clamp(1, 10),
        }
    }

    pub fn push(
        &mut self,
        kind: ToastKind,
        message: impl Into<String>,
        now_ms: u64,
        ttl_ms: u64,
    ) -> u64 {
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        self.items.push(ToastItem {
            id,
            kind,
            message: message.into(),
            expires_at_ms: now_ms.saturating_add(ttl_ms.max(500)),
        });
        while self.items.len() > self.max_visible {
            self.items.remove(0);
        }
        id
    }

    pub fn dismiss(&mut self, id: u64) {
        self.items.retain(|t| t.id != id);
    }

    pub fn tick(&mut self, now_ms: u64) {
        self.items.retain(|t| now_ms < t.expires_at_ms);
    }

    pub fn active(&self) -> &[ToastItem] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_and_caps_toasts() {
        let mut q = ToastQueue::new(2);
        let _a = q.push(ToastKind::Info, "one", 0, 1000);
        let b = q.push(ToastKind::Success, "two", 0, 3000);
        let _c = q.push(ToastKind::Warning, "three", 0, 5000);
        assert_eq!(q.active().len(), 2);
        assert_eq!(q.active()[0].id, b);
        q.tick(3500);
        assert_eq!(q.active().len(), 1);
    }
}
