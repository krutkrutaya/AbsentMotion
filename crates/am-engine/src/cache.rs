//! Preview frame cache — bounded LRU with scene hashing.
//!
//! Keys are `(scene_hash, time_ms, width, height)`.
//! Values are `FrameBuffer` from `am-render`.
//!
//! Uses `parking_lot::Mutex` + `lru::LruCache` for fast concurrent access.

use am_core::Scene;
use am_render::FrameBuffer;
use lru::LruCache;
use parking_lot::Mutex;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// Cache key: `(scene_hash, time_ms, width, height)`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PreviewKey {
    pub scene_hash: u64,
    pub time_ms: i32,
    pub width: u32,
    pub height: u32,
}

impl PreviewKey {
    pub fn new(scene: &Scene, time_ms: i32, width: u32, height: u32) -> Self {
        let mut hasher = DefaultHasher::new();
        scene.to_xml().hash(&mut hasher);
        let scene_hash = hasher.finish();
        Self {
            scene_hash,
            time_ms,
            width,
            height,
        }
    }
}

/// Cached frame entry with metadata.
#[derive(Debug, Clone)]
pub struct CachedFrame {
    pub buffer: FrameBuffer,
    pub time_ms: i32,
    pub size_bytes: usize,
}

/// Bounded LRU preview cache with configurable budget.
#[derive(Debug)]
pub struct PreviewCache {
    cache: Mutex<LruCache<PreviewKey, CachedFrame>>,
    budget_bytes: usize,
    current_bytes: Mutex<usize>,
    hits: Mutex<u64>,
    misses: Mutex<u64>,
}

impl PreviewCache {
    /// Create a new cache with default budget (64 MiB).
    pub fn new() -> Self {
        Self::with_budget(DEFAULT_CACHE_BUDGET_BYTES)
    }

    /// Create a new cache with custom budget in bytes.
    pub fn with_budget(budget_bytes: usize) -> Self {
        let num_entries = (budget_bytes / (1920 * 1080 * 4)).max(1);
        Self {
            cache: Mutex::new(LruCache::new(
                std::num::NonZeroUsize::new(num_entries).unwrap(),
            )),
            budget_bytes,
            current_bytes: Mutex::new(0),
            hits: Mutex::new(0),
            misses: Mutex::new(0),
        }
    }

    /// Get a frame from cache, rendering if missing.
    pub fn get_or_render<F>(&self, key: PreviewKey, renderer: F) -> Result<Arc<FrameBuffer>, String>
    where
        F: FnOnce() -> Result<FrameBuffer, String>,
    {
        // Try cache first
        {
            let mut cache = self.cache.lock();
            if let Some(entry) = cache.get(&key) {
                *self.hits.lock() += 1;
                return Ok(Arc::new(entry.buffer.clone()));
            }
        }

        *self.misses.lock() += 1;

        // Render outside lock
        let buffer = renderer()?;

        // Store in cache
        let size = buffer.rgba.len();
        let entry = CachedFrame {
            buffer: buffer.clone(),
            time_ms: key.time_ms,
            size_bytes: size,
        };

        let mut cache = self.cache.lock();
        let mut current = self.current_bytes.lock();

        // Evict if over budget
        while *current + size > self.budget_bytes {
            if let Some((_, evicted)) = cache.pop_lru() {
                *current = current.saturating_sub(evicted.size_bytes);
            } else {
                break;
            }
        }

        cache.put(key, entry);
        *current += size;

        Ok(Arc::new(buffer))
    }

    /// Insert an already-rendered frame into the cache, evicting LRU entries if over budget.
    pub fn insert(&self, key: PreviewKey, buffer: FrameBuffer) {
        let size = buffer.rgba.len();
        let entry = CachedFrame {
            buffer,
            time_ms: key.time_ms,
            size_bytes: size,
        };

        let mut cache = self.cache.lock();
        let mut current = self.current_bytes.lock();

        if let Some(prev) = cache.pop(&key) {
            *current = current.saturating_sub(prev.size_bytes);
        }

        while *current + size > self.budget_bytes {
            if let Some((_, evicted)) = cache.pop_lru() {
                *current = current.saturating_sub(evicted.size_bytes);
            } else {
                break;
            }
        }

        cache.put(key, entry);
        *current += size;
    }

    /// Get without rendering (for cache inspection).
    pub fn peek(&self, key: &PreviewKey) -> Option<CachedFrame> {
        let mut cache = self.cache.lock();
        cache.get(key).cloned()
    }

    /// Evict a specific key.
    pub fn evict(&self, key: &PreviewKey) -> bool {
        let mut cache = self.cache.lock();
        let mut current = self.current_bytes.lock();
        if let Some(evicted) = cache.pop(key) {
            *current = current.saturating_sub(evicted.size_bytes);
            true
        } else {
            false
        }
    }

    /// Evict all frames for a given scene hash.
    pub fn evict_scene(&self, scene_hash: u64) -> usize {
        let mut cache = self.cache.lock();
        let mut current = self.current_bytes.lock();
        let keys: Vec<PreviewKey> = cache
            .iter()
            .filter(|(k, _)| k.scene_hash == scene_hash)
            .map(|(k, _)| k.clone())
            .collect();
        let mut count = 0;
        for key in keys {
            if let Some(evicted) = cache.pop(&key) {
                *current = current.saturating_sub(evicted.size_bytes);
                count += 1;
            }
        }
        count
    }

    /// Clear all entries.
    pub fn clear(&self) {
        let mut cache = self.cache.lock();
        let mut current = self.current_bytes.lock();
        cache.clear();
        *current = 0;
    }

    /// Current memory usage in bytes.
    pub fn current_bytes(&self) -> usize {
        *self.current_bytes.lock()
    }

    /// Number of cached entries.
    pub fn len(&self) -> usize {
        self.cache.lock().len()
    }

    /// Whether cache is empty.
    pub fn is_empty(&self) -> bool {
        self.cache.lock().is_empty()
    }

    /// Cache hit rate (0.0–1.0).
    pub fn hit_rate(&self) -> f64 {
        let hits = *self.hits.lock();
        let misses = *self.misses.lock();
        let total = hits + misses;
        if total == 0 {
            0.0
        } else {
            hits as f64 / total as f64
        }
    }

    /// Reset statistics.
    pub fn reset_stats(&self) {
        *self.hits.lock() = 0;
        *self.misses.lock() = 0;
    }
}

impl Default for PreviewCache {
    fn default() -> Self {
        Self::new()
    }
}

use crate::DEFAULT_CACHE_BUDGET_BYTES;

#[cfg(test)]
mod tests {
    use super::*;
    use am_core::Scene;
    use am_render::FrameBuffer;

    fn make_scene() -> Scene {
        Scene::new("Test", 100, 100, 30, 1000, 0xFF000000)
    }

    #[test]
    fn cache_basic_roundtrip() {
        let cache = PreviewCache::with_budget(1024);
        let scene = make_scene();
        let key = PreviewKey::new(&scene, 0, 100, 100);

        let buf = cache
            .get_or_render(key.clone(), || Ok(FrameBuffer::new(100, 100)))
            .unwrap();
        assert_eq!(buf.width, 100);
        assert_eq!(buf.height, 100);

        // Second hit
        let buf2 = cache
            .get_or_render(key, || panic!("should not render"))
            .unwrap();
        assert_eq!(buf.width, buf2.width);
        assert!(cache.hit_rate() >= 0.5);
    }

    #[test]
    fn cache_eviction_under_budget() {
        let cache = PreviewCache::with_budget(1024 * 1024); // 1MB
        let scene = Scene::new("Test", 512, 512, 30, 1000, 0xFF000000);

        for i in 0..10 {
            let key = PreviewKey::new(&scene, i * 100, 512, 512);
            cache
                .get_or_render(key, || Ok(FrameBuffer::new(512, 512)))
                .unwrap();
        }

        // Should have evicted some
        assert!(cache.current_bytes() <= 1024 * 1024);
    }

    #[test]
    fn cache_scene_eviction() {
        let cache = PreviewCache::new();
        let scene1 = Scene::new("Scene1", 100, 100, 30, 1000, 0xFF000000);
        let scene2 = Scene::new("Scene2", 200, 200, 30, 1000, 0xFF000000);

        cache
            .get_or_render(PreviewKey::new(&scene1, 0, 100, 100), || {
                Ok(FrameBuffer::new(100, 100))
            })
            .unwrap();
        cache
            .get_or_render(PreviewKey::new(&scene2, 0, 200, 200), || {
                Ok(FrameBuffer::new(200, 200))
            })
            .unwrap();

        let h = PreviewKey::new(&scene1, 0, 100, 100).scene_hash;
        let evicted = cache.evict_scene(h);
        assert_eq!(evicted, 1);
        assert_eq!(cache.len(), 1);
    }
}
