//! Multi-pass render buffer aliasing and memory budget scheduler.

use std::collections::{HashMap, HashSet};

pub type BufferId = usize;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassNode {
    pub id: usize,
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub bytes_per_pixel: u32,
    pub reads: Vec<usize>,
}

impl PassNode {
    pub fn byte_size(&self) -> usize {
        (self.width as usize)
            .saturating_mul(self.height as usize)
            .saturating_mul(self.bytes_per_pixel.max(1) as usize)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScheduledPass {
    pub pass_id: usize,
    pub output_buffer: BufferId,
    pub freed_buffers: Vec<BufferId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PassSchedule {
    pub steps: Vec<ScheduledPass>,
    pub buffer_count: usize,
    pub peak_bytes: usize,
    pub naive_bytes: usize,
}

impl PassSchedule {
    pub fn savings_ratio(&self) -> f32 {
        if self.naive_bytes == 0 {
            return 0.0;
        }
        let saved = self.naive_bytes.saturating_sub(self.peak_bytes);
        (saved as f32 / self.naive_bytes as f32).clamp(0.0, 1.0)
    }
}

/// Topologically orders passes and assigns aliased transient buffer slots to minimize peak RAM.
pub fn schedule_passes(passes: &[PassNode], budget_bytes: usize) -> Result<PassSchedule, String> {
    if passes.is_empty() {
        return Ok(PassSchedule {
            steps: Vec::new(),
            buffer_count: 0,
            peak_bytes: 0,
            naive_bytes: 0,
        });
    }

    let id_to_idx: HashMap<usize, usize> =
        passes.iter().enumerate().map(|(i, p)| (p.id, i)).collect();

    // Kahn's algorithm for deterministic topological order.
    let mut in_deg = vec![0usize; passes.len()];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); passes.len()];
    for (idx, pass) in passes.iter().enumerate() {
        for &src_id in &pass.reads {
            let Some(&src_idx) = id_to_idx.get(&src_id) else {
                return Err(format!(
                    "pass '{}' reads unknown pass id {src_id}",
                    pass.label
                ));
            };
            dependents[src_idx].push(idx);
            in_deg[idx] += 1;
        }
    }

    let mut ready: Vec<usize> = in_deg
        .iter()
        .enumerate()
        .filter_map(|(i, &d)| if d == 0 { Some(i) } else { None })
        .collect();
    let mut order = Vec::with_capacity(passes.len());
    while let Some(idx) = ready.first().copied() {
        ready.remove(0);
        order.push(idx);
        for &dep in &dependents[idx] {
            in_deg[dep] -= 1;
            if in_deg[dep] == 0 {
                ready.push(dep);
            }
        }
    }
    if order.len() != passes.len() {
        return Err("cyclic dependency detected in render pass graph".to_string());
    }

    // Track remaining consumers per pass so buffers can be recycled immediately after last read.
    let mut ref_counts: Vec<usize> = dependents.iter().map(Vec::len).collect();
    let mut pass_to_buf: HashMap<usize, BufferId> = HashMap::new();
    let mut free_pool: Vec<(BufferId, usize)> = Vec::new();
    let mut buf_sizes: Vec<usize> = Vec::new();
    let mut live_bufs: HashSet<BufferId> = HashSet::new();
    let mut peak_bytes = 0usize;
    let mut naive_bytes = 0usize;
    let mut steps = Vec::with_capacity(passes.len());

    for &idx in &order {
        let pass = &passes[idx];
        let need = pass.byte_size();
        naive_bytes = naive_bytes.saturating_add(need);

        // Recycle the smallest free buffer that fits `need`, else allocate a new slot.
        let reused_pos = free_pool
            .iter()
            .enumerate()
            .filter(|(_, (_, sz))| *sz >= need)
            .min_by_key(|(_, (_, sz))| *sz)
            .map(|(pos, _)| pos);

        let out_buf = if let Some(pos) = reused_pos {
            free_pool.remove(pos).0
        } else {
            let id = buf_sizes.len();
            buf_sizes.push(need);
            id
        };
        live_bufs.insert(out_buf);
        pass_to_buf.insert(pass.id, out_buf);

        let cur_bytes: usize = live_bufs.iter().map(|&b| buf_sizes[b]).sum();
        if cur_bytes > peak_bytes {
            peak_bytes = cur_bytes;
        }
        if budget_bytes > 0 && cur_bytes > budget_bytes {
            return Err(format!(
                "render schedule exceeds memory budget ({cur_bytes} > {budget_bytes} bytes)"
            ));
        }

        let mut freed = Vec::new();
        for &src_id in &pass.reads {
            if let Some(&src_idx) = id_to_idx.get(&src_id) {
                ref_counts[src_idx] = ref_counts[src_idx].saturating_sub(1);
                if ref_counts[src_idx] == 0 {
                    if let Some(&bid) = pass_to_buf.get(&src_id) {
                        live_bufs.remove(&bid);
                        free_pool.push((bid, buf_sizes[bid]));
                        freed.push(bid);
                    }
                }
            }
        }

        steps.push(ScheduledPass {
            pass_id: pass.id,
            output_buffer: out_buf,
            freed_buffers: freed,
        });
    }

    Ok(PassSchedule {
        steps,
        buffer_count: buf_sizes.len(),
        peak_bytes,
        naive_bytes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_transient_buffers_in_chain() {
        let passes = vec![
            PassNode {
                id: 1,
                label: "base".into(),
                width: 100,
                height: 100,
                bytes_per_pixel: 4,
                reads: vec![],
            },
            PassNode {
                id: 2,
                label: "blur".into(),
                width: 100,
                height: 100,
                bytes_per_pixel: 4,
                reads: vec![1],
            },
            PassNode {
                id: 3,
                label: "glow".into(),
                width: 100,
                height: 100,
                bytes_per_pixel: 4,
                reads: vec![2],
            },
            PassNode {
                id: 4,
                label: "lut".into(),
                width: 100,
                height: 100,
                bytes_per_pixel: 4,
                reads: vec![3],
            },
        ];
        let sched = schedule_passes(&passes, 1024 * 1024).unwrap();
        assert!(sched.buffer_count <= 2);
        assert!(sched.savings_ratio() >= 0.5);
    }

    #[test]
    fn rejects_cycles() {
        let passes = vec![
            PassNode {
                id: 1,
                label: "a".into(),
                width: 16,
                height: 16,
                bytes_per_pixel: 4,
                reads: vec![2],
            },
            PassNode {
                id: 2,
                label: "b".into(),
                width: 16,
                height: 16,
                bytes_per_pixel: 4,
                reads: vec![1],
            },
        ];
        assert!(schedule_passes(&passes, 0).is_err());
    }
}
