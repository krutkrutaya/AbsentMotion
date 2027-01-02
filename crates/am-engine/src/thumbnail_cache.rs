//! LRU thumbnail cache keyed by `(media_id, time_ms, width, height)`.

use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ThumbKey {
    pub media_id: u64,
    pub time_ms: i32,
    pub width: u16,
    pub height: u16,
}

#[derive(Clone, Debug)]
struct CacheEntry {
    rgba: Vec<u8>,
    last_used: u64,
}

pub struct ThumbnailCache {
    map: HashMap<ThumbKey, CacheEntry>,
    max_bytes: usize,
    used_bytes: usize,
    clock: u64,
    hits: u64,
    misses: u64,
}

impl ThumbnailCache {
    pub fn new(max_bytes: usize) -> Self {
        Self {
            map: HashMap::new(),
            max_bytes: max_bytes.max(1),
            used_bytes: 0,
            clock: 0,
            hits: 0,
            misses: 0,
        }
    }

    pub fn get(&mut self, key: &ThumbKey) -> Option<&[u8]> {
        self.clock = self.clock.wrapping_add(1);
        if let Some(entry) = self.map.get_mut(key) {
            entry.last_used = self.clock;
            self.hits = self.hits.saturating_add(1);
            Some(entry.rgba.as_slice())
        } else {
            self.misses = self.misses.saturating_add(1);
            None
        }
    }

    pub fn insert(&mut self, key: ThumbKey, rgba: Vec<u8>) {
        let len = rgba.len();
        if len > self.max_bytes {
            return;
        }
        if let Some(old) = self.map.remove(&key) {
            self.used_bytes = self.used_bytes.saturating_sub(old.rgba.len());
        }
        while self.used_bytes.saturating_add(len) > self.max_bytes {
            let lru_key = self
                .map
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| *k);
            let Some(k) = lru_key else {
                break;
            };
            if let Some(removed) = self.map.remove(&k) {
                self.used_bytes = self.used_bytes.saturating_sub(removed.rgba.len());
            }
        }
        self.clock = self.clock.wrapping_add(1);
        self.used_bytes = self.used_bytes.saturating_add(len);
        self.map.insert(
            key,
            CacheEntry {
                rgba,
                last_used: self.clock,
            },
        );
    }

    pub fn remove_media(&mut self, media_id: u64) -> usize {
        let keys: Vec<ThumbKey> = self
            .map
            .keys()
            .filter(|k| k.media_id == media_id)
            .copied()
            .collect();
        let count = keys.len();
        for k in keys {
            if let Some(removed) = self.map.remove(&k) {
                self.used_bytes = self.used_bytes.saturating_sub(removed.rgba.len());
            }
        }
        count
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    pub fn used_bytes(&self) -> usize {
        self.used_bytes
    }

    pub fn hit_rate(&self) -> f32 {
        let total = self.hits.saturating_add(self.misses);
        if total == 0 {
            0.0
        } else {
            self.hits as f32 / total as f32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used_entry() {
        let mut cache = ThumbnailCache::new(16);
        let k1 = ThumbKey {
            media_id: 1,
            time_ms: 0,
            width: 1,
            height: 2,
        };
        let k2 = ThumbKey {
            media_id: 2,
            time_ms: 0,
            width: 1,
            height: 2,
        };
        let k3 = ThumbKey {
            media_id: 3,
            time_ms: 0,
            width: 1,
            height: 2,
        };
        cache.insert(k1, vec![1; 8]);
        cache.insert(k2, vec![2; 8]);
        assert!(cache.get(&k1).is_some());
        cache.insert(k3, vec![3; 8]);
        assert!(cache.get(&k1).is_some());
        assert!(cache.get(&k2).is_none());
        assert!(cache.get(&k3).is_some());
        assert_eq!(cache.remove_media(1), 1);
    }
}
