//! Priority-based background job queue with cancellation, retry policy, and concurrency limits.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

pub type JobId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum JobPriority {
    Low = 0,
    Normal = 1,
    High = 2,
    Critical = 3,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum JobState {
    Queued,
    Running,
    Completed,
    Failed(String),
    Cancelled,
}

#[derive(Debug, Clone)]
pub struct JobEntry {
    pub id: JobId,
    pub label: String,
    pub priority: JobPriority,
    pub state: JobState,
    pub progress: f32,
    pub attempts: u32,
    pub max_retries: u32,
    enqueue_seq: u64,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
struct QueueItem {
    priority: JobPriority,
    seq: u64,
    id: JobId,
}

impl Ord for QueueItem {
    fn cmp(&self, other: &Self) -> Ordering {
        self.priority
            .cmp(&other.priority)
            .then_with(|| other.seq.cmp(&self.seq))
    }
}

impl PartialOrd for QueueItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub struct JobScheduler {
    max_concurrent: usize,
    next_id: JobId,
    next_seq: u64,
    jobs: HashMap<JobId, JobEntry>,
    queue: BinaryHeap<QueueItem>,
}

impl JobScheduler {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            max_concurrent: max_concurrent.clamp(1, 64),
            next_id: 1,
            next_seq: 1,
            jobs: HashMap::new(),
            queue: BinaryHeap::new(),
        }
    }

    pub fn max_concurrent(&self) -> usize {
        self.max_concurrent
    }

    pub fn enqueue(
        &mut self,
        label: impl Into<String>,
        priority: JobPriority,
        max_retries: u32,
    ) -> JobId {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1).max(1);
        let seq = self.next_seq;
        self.next_seq = self.next_seq.wrapping_add(1);
        let entry = JobEntry {
            id,
            label: label.into(),
            priority,
            state: JobState::Queued,
            progress: 0.0,
            attempts: 0,
            max_retries,
            enqueue_seq: seq,
        };
        self.jobs.insert(id, entry);
        self.queue.push(QueueItem { priority, seq, id });
        id
    }

    pub fn running_count(&self) -> usize {
        self.jobs
            .values()
            .filter(|j| j.state == JobState::Running)
            .count()
    }

    pub fn queued_count(&self) -> usize {
        self.jobs
            .values()
            .filter(|j| j.state == JobState::Queued)
            .count()
    }

    /// Pops and transitions the highest-priority queued job to `Running` if below capacity.
    pub fn pop_next(&mut self) -> Option<JobId> {
        if self.running_count() >= self.max_concurrent {
            return None;
        }
        while let Some(item) = self.queue.pop() {
            if let Some(job) = self.jobs.get_mut(&item.id) {
                if job.state == JobState::Queued {
                    job.state = JobState::Running;
                    job.attempts = job.attempts.saturating_add(1);
                    return Some(item.id);
                }
            }
        }
        None
    }

    pub fn set_progress(&mut self, id: JobId, progress: f32) {
        if let Some(job) = self.jobs.get_mut(&id) {
            if progress.is_finite() {
                job.progress = progress.clamp(0.0, 1.0);
            }
        }
    }

    pub fn complete(&mut self, id: JobId) {
        if let Some(job) = self.jobs.get_mut(&id) {
            if job.state != JobState::Cancelled {
                job.state = JobState::Completed;
                job.progress = 1.0;
            }
        }
    }

    /// Marks a job failed or re-queues it if retries remain. Returns `true` if re-queued.
    pub fn fail(&mut self, id: JobId, reason: impl Into<String>) -> bool {
        let Some(job) = self.jobs.get_mut(&id) else {
            return false;
        };
        if job.state == JobState::Cancelled {
            return false;
        }
        if job.attempts <= job.max_retries {
            job.state = JobState::Queued;
            job.progress = 0.0;
            let seq = self.next_seq;
            self.next_seq = self.next_seq.wrapping_add(1);
            job.enqueue_seq = seq;
            self.queue.push(QueueItem {
                priority: job.priority,
                seq,
                id,
            });
            true
        } else {
            job.state = JobState::Failed(reason.into());
            false
        }
    }

    pub fn cancel(&mut self, id: JobId) -> bool {
        if let Some(job) = self.jobs.get_mut(&id) {
            if matches!(job.state, JobState::Queued | JobState::Running) {
                job.state = JobState::Cancelled;
                return true;
            }
        }
        false
    }

    pub fn get(&self, id: JobId) -> Option<&JobEntry> {
        self.jobs.get(&id)
    }

    /// Drops completed, failed, and cancelled jobs from memory.
    pub fn prune_finished(&mut self) -> usize {
        let before = self.jobs.len();
        self.jobs
            .retain(|_, j| matches!(j.state, JobState::Queued | JobState::Running));
        before - self.jobs.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_and_fifo_order() {
        let mut sched = JobScheduler::new(2);
        let low = sched.enqueue("low", JobPriority::Low, 0);
        let hi1 = sched.enqueue("hi1", JobPriority::High, 0);
        let hi2 = sched.enqueue("hi2", JobPriority::High, 0);
        assert_eq!(sched.pop_next(), Some(hi1));
        assert_eq!(sched.pop_next(), Some(hi2));
        // At concurrency cap
        assert_eq!(sched.pop_next(), None);
        sched.complete(hi1);
        assert_eq!(sched.pop_next(), Some(low));
    }

    #[test]
    fn retry_requeues_until_exhausted() {
        let mut sched = JobScheduler::new(1);
        let id = sched.enqueue("export", JobPriority::Normal, 1);
        assert_eq!(sched.pop_next(), Some(id));
        assert!(sched.fail(id, "transient io"));
        assert_eq!(sched.pop_next(), Some(id));
        assert!(!sched.fail(id, "fatal"));
        assert!(matches!(sched.get(id).unwrap().state, JobState::Failed(_)));
    }
}
