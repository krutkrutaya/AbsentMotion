//! Fixed-capacity ring buffer for decoded video/preview frames with byte budget tracking.

use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RingFrame {
    pub frame_index: u64,
    pub time_ms: i32,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl RingFrame {
    pub fn byte_size(&self) -> usize {
        self.rgba.len()
    }
}

pub struct FrameRingBuffer {
    frames: VecDeque<RingFrame>,
    max_frames: usize,
    max_bytes: usize,
    current_bytes: usize,
    dropped: u64,
}

impl FrameRingBuffer {
    pub fn new(max_frames: usize, max_bytes: usize) -> Self {
        Self {
            frames: VecDeque::new(),
            max_frames: max_frames.max(1),
            max_bytes: max_bytes.max(1),
            current_bytes: 0,
            dropped: 0,
        }
    }

    pub fn push(&mut self, frame: RingFrame) {
        let size = frame.byte_size();
        if size > self.max_bytes {
            self.dropped = self.dropped.saturating_add(1);
            return;
        }
        while self.frames.len() >= self.max_frames
            || self.current_bytes.saturating_add(size) > self.max_bytes
        {
            if let Some(old) = self.frames.pop_front() {
                self.current_bytes = self.current_bytes.saturating_sub(old.byte_size());
                self.dropped = self.dropped.saturating_add(1);
            } else {
                break;
            }
        }
        self.current_bytes = self.current_bytes.saturating_add(size);
        self.frames.push_back(frame);
    }

    pub fn pop(&mut self) -> Option<RingFrame> {
        let f = self.frames.pop_front()?;
        self.current_bytes = self.current_bytes.saturating_sub(f.byte_size());
        Some(f)
    }

    pub fn find_closest(&self, time_ms: i32) -> Option<&RingFrame> {
        self.frames
            .iter()
            .min_by_key(|f| (f.time_ms as i64 - time_ms as i64).abs())
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    pub fn current_bytes(&self) -> usize {
        self.current_bytes
    }

    pub fn dropped_count(&self) -> u64 {
        self.dropped
    }

    pub fn clear(&mut self) {
        self.frames.clear();
        self.current_bytes = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_oldest_when_budget_exceeded() {
        let mut ring = FrameRingBuffer::new(4, 16);
        for i in 0..5u64 {
            ring.push(RingFrame {
                frame_index: i,
                time_ms: i as i32 * 33,
                width: 1,
                height: 2,
                rgba: vec![i as u8; 8],
            });
        }
        assert_eq!(ring.len(), 2);
        assert_eq!(ring.current_bytes(), 16);
        assert_eq!(ring.dropped_count(), 3);
        assert_eq!(ring.find_closest(130).unwrap().frame_index, 4);
    }
}
