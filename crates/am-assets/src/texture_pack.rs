//! Shelf bin-packing sprite atlas generator with padding, UV computation, and power-of-two sizing.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtlasEntry {
    pub id: u64,
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

impl AtlasEntry {
    /// Returns normalized UV coordinates `(u0, v0, u1, v1)`.
    pub fn uv(&self, atlas_w: u32, atlas_h: u32) -> [f32; 4] {
        let aw = atlas_w.max(1) as f32;
        let ah = atlas_h.max(1) as f32;
        [
            self.x as f32 / aw,
            self.y as f32 / ah,
            (self.x + self.width) as f32 / aw,
            (self.y + self.height) as f32 / ah,
        ]
    }
}

#[derive(Debug, Clone)]
pub struct ShelfPacker {
    max_width: u32,
    max_height: u32,
    padding: u32,
    cursor_x: u32,
    cursor_y: u32,
    shelf_height: u32,
    used_width: u32,
    used_height: u32,
    entries: Vec<AtlasEntry>,
}

impl ShelfPacker {
    pub fn new(max_width: u32, max_height: u32, padding: u32) -> Self {
        Self {
            max_width: max_width.clamp(16, 16384),
            max_height: max_height.clamp(16, 16384),
            padding: padding.min(32),
            cursor_x: padding.min(32),
            cursor_y: padding.min(32),
            shelf_height: 0,
            used_width: 0,
            used_height: 0,
            entries: Vec::new(),
        }
    }

    pub fn pack(&mut self, id: u64, width: u32, height: u32) -> Option<AtlasEntry> {
        if width == 0 || height == 0 {
            return None;
        }
        let need_w = width.checked_add(self.padding)?;
        let need_h = height.checked_add(self.padding)?;
        if self.padding.saturating_add(need_w) > self.max_width
            || self.padding.saturating_add(need_h) > self.max_height
        {
            return None;
        }
        if self.cursor_x.saturating_add(need_w) > self.max_width {
            self.cursor_x = self.padding;
            self.cursor_y = self
                .cursor_y
                .saturating_add(self.shelf_height)
                .saturating_add(self.padding);
            self.shelf_height = 0;
        }
        if self.cursor_y.saturating_add(need_h) > self.max_height {
            return None;
        }
        let entry = AtlasEntry {
            id,
            x: self.cursor_x,
            y: self.cursor_y,
            width,
            height,
        };
        self.cursor_x = self.cursor_x.saturating_add(need_w);
        self.shelf_height = self.shelf_height.max(height);
        self.used_width = self
            .used_width
            .max(entry.x.saturating_add(width).saturating_add(self.padding));
        self.used_height = self
            .used_height
            .max(entry.y.saturating_add(height).saturating_add(self.padding));
        self.entries.push(entry);
        Some(entry)
    }

    pub fn entries(&self) -> &[AtlasEntry] {
        &self.entries
    }

    pub fn used_size(&self) -> (u32, u32) {
        (self.used_width, self.used_height)
    }

    pub fn pow2_size(&self) -> (u32, u32) {
        (next_pow2(self.used_width), next_pow2(self.used_height))
    }

    pub fn fill_ratio(&self) -> f32 {
        let total = (self.used_width as u64).saturating_mul(self.used_height as u64);
        if total == 0 {
            return 0.0;
        }
        let packed: u64 = self
            .entries
            .iter()
            .map(|e| (e.width as u64).saturating_mul(e.height as u64))
            .sum();
        (packed as f32 / total as f32).clamp(0.0, 1.0)
    }
}

fn next_pow2(v: u32) -> u32 {
    if v <= 1 {
        1
    } else {
        v.next_power_of_two()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_multiple_sprites_and_wraps_shelves() {
        let mut packer = ShelfPacker::new(128, 128, 2);
        let a = packer.pack(1, 60, 40).unwrap();
        let b = packer.pack(2, 60, 40).unwrap();
        let c = packer.pack(3, 60, 40).unwrap();
        assert_eq!(a.y, b.y);
        assert!(c.y >= a.y + a.height);
        assert!(packer.fill_ratio() > 0.3);
        let uv = a.uv(128, 128);
        assert!(uv[0] < uv[2] && uv[1] < uv[3]);
    }
}
