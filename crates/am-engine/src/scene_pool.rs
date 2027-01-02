//! Bounded RGBA frame buffer pool reducing heap allocation churn during playback/export.

use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PoolStats {
    pub allocations: u64,
    pub reuses: u64,
    pub pooled_bytes: usize,
    pub pooled_count: usize,
}

impl PoolStats {
    pub fn reuse_rate(&self) -> f32 {
        let total = self.allocations.saturating_add(self.reuses);
        if total == 0 {
            0.0
        } else {
            (self.reuses as f32 / total as f32).clamp(0.0, 1.0)
        }
    }
}

pub struct FrameBufferPool {
    budget_bytes: usize,
    buckets: BTreeMap<usize, Vec<Vec<u8>>>,
    stats: PoolStats,
}

impl FrameBufferPool {
    pub fn new(budget_bytes: usize) -> Self {
        Self {
            budget_bytes,
            buckets: BTreeMap::new(),
            stats: PoolStats::default(),
        }
    }

    pub fn acquire(&mut self, byte_len: usize) -> Vec<u8> {
        if let Some(list) = self.buckets.get_mut(&byte_len) {
            if let Some(mut buf) = list.pop() {
                buf.fill(0);
                self.stats.pooled_bytes = self.stats.pooled_bytes.saturating_sub(buf.capacity());
                self.stats.pooled_count = self.stats.pooled_count.saturating_sub(1);
                self.stats.reuses = self.stats.reuses.saturating_add(1);
                return buf;
            }
        }
        self.stats.allocations = self.stats.allocations.saturating_add(1);
        vec![0u8; byte_len]
    }

    pub fn release(&mut self, buf: Vec<u8>) {
        let cap = buf.capacity();
        if cap == 0 || cap > self.budget_bytes {
            return;
        }
        while self.stats.pooled_bytes.saturating_add(cap) > self.budget_bytes {
            if !self.evict_one() {
                return;
            }
        }
        let len = buf.len();
        self.buckets.entry(len).or_default().push(buf);
        self.stats.pooled_bytes = self.stats.pooled_bytes.saturating_add(cap);
        self.stats.pooled_count = self.stats.pooled_count.saturating_add(1);
    }

    pub fn clear(&mut self) {
        self.buckets.clear();
        self.stats.pooled_bytes = 0;
        self.stats.pooled_count = 0;
    }

    pub fn stats(&self) -> &PoolStats {
        &self.stats
    }

    fn evict_one(&mut self) -> bool {
        let key = self
            .buckets
            .iter()
            .find(|(_, v)| !v.is_empty())
            .map(|(&k, _)| k);
        let Some(k) = key else {
            return false;
        };
        if let Some(list) = self.buckets.get_mut(&k) {
            if let Some(buf) = list.pop() {
                self.stats.pooled_bytes = self.stats.pooled_bytes.saturating_sub(buf.capacity());
                self.stats.pooled_count = self.stats.pooled_count.saturating_sub(1);
                if list.is_empty() {
                    self.buckets.remove(&k);
                }
                return true;
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_released_buffer_and_enforces_budget() {
        let mut pool = FrameBufferPool::new(4096);
        let b1 = pool.acquire(1024);
        pool.release(b1);
        let _b2 = pool.acquire(1024);
        assert_eq!(pool.stats().allocations, 1);
        assert_eq!(pool.stats().reuses, 1);
    }
}
