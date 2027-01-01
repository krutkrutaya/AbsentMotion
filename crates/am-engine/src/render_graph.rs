//! Render graph — DAG scheduling for multi-pass scene compositing.
//!
//! Passes declare explicit input dependencies. [`RenderGraph::execution_order`]
//! produces a deterministic topological order and rejects cycles.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use thiserror::Error;

/// Unique identifier for a pass inside a [`RenderGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PassId(pub u32);

/// Kind of rendering work performed by a pass.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PassKind {
    Clear,
    Layer,
    Effect { effect_id: String },
    Blend,
    PostProcess,
    Output,
}

/// A single node in the render graph.
#[derive(Debug, Clone)]
pub struct RenderPass {
    pub id: PassId,
    pub name: String,
    pub kind: PassKind,
    pub inputs: Vec<PassId>,
    pub dirty: bool,
}

/// Errors produced when building or resolving a [`RenderGraph`].
#[derive(Debug, Error, PartialEq, Eq)]
pub enum RenderGraphError {
    #[error("missing pass dependency: {0:?}")]
    MissingDependency(PassId),
    #[error("cycle detected in render graph")]
    CycleDetected,
}

/// Directed acyclic graph of render passes with dirty-state propagation.
#[derive(Debug, Default)]
pub struct RenderGraph {
    next_id: u32,
    passes: BTreeMap<PassId, RenderPass>,
}

impl RenderGraph {
    /// Create an empty render graph.
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a new pass to the graph and return its [`PassId`].
    pub fn add_pass(
        &mut self,
        name: impl Into<String>,
        kind: PassKind,
        inputs: Vec<PassId>,
    ) -> Result<PassId, RenderGraphError> {
        for dep in &inputs {
            if !self.passes.contains_key(dep) {
                return Err(RenderGraphError::MissingDependency(*dep));
            }
        }
        let id = PassId(self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        self.passes.insert(
            id,
            RenderPass {
                id,
                name: name.into(),
                kind,
                inputs,
                dirty: true,
            },
        );
        Ok(id)
    }

    /// Borrow a pass by id.
    pub fn pass(&self, id: PassId) -> Option<&RenderPass> {
        self.passes.get(&id)
    }

    /// Mark a pass and all downstream dependents as dirty.
    pub fn invalidate(&mut self, root: PassId) {
        if !self.passes.contains_key(&root) {
            return;
        }
        let mut queue = VecDeque::from([root]);
        let mut visited = BTreeSet::new();
        while let Some(current) = queue.pop_front() {
            if !visited.insert(current) {
                continue;
            }
            if let Some(pass) = self.passes.get_mut(&current) {
                pass.dirty = true;
            }
            let dependents: Vec<PassId> = self
                .passes
                .values()
                .filter(|p| p.inputs.contains(&current))
                .map(|p| p.id)
                .collect();
            queue.extend(dependents);
        }
    }

    /// Mark a single pass as clean after execution.
    pub fn mark_clean(&mut self, id: PassId) {
        if let Some(pass) = self.passes.get_mut(&id) {
            pass.dirty = false;
        }
    }

    /// Number of passes in the graph.
    pub fn len(&self) -> usize {
        self.passes.len()
    }

    /// Whether the graph contains no passes.
    pub fn is_empty(&self) -> bool {
        self.passes.is_empty()
    }

    /// Return a deterministic topological execution order using Kahn's algorithm.
    pub fn execution_order(&self) -> Result<Vec<PassId>, RenderGraphError> {
        let mut indegree: BTreeMap<PassId, usize> = BTreeMap::new();
        let mut dependents: BTreeMap<PassId, Vec<PassId>> = BTreeMap::new();

        for (&id, pass) in &self.passes {
            indegree.entry(id).or_insert(0);
            for &dep in &pass.inputs {
                if !self.passes.contains_key(&dep) {
                    return Err(RenderGraphError::MissingDependency(dep));
                }
                *indegree.entry(id).or_insert(0) += 1;
                dependents.entry(dep).or_default().push(id);
            }
        }

        let mut ready: BTreeSet<PassId> = indegree
            .iter()
            .filter_map(|(&id, &deg)| (deg == 0).then_some(id))
            .collect();

        let mut order = Vec::with_capacity(self.passes.len());
        while let Some(id) = ready.pop_first() {
            order.push(id);
            if let Some(children) = dependents.get(&id) {
                for &child in children {
                    if let Some(deg) = indegree.get_mut(&child) {
                        *deg -= 1;
                        if *deg == 0 {
                            ready.insert(child);
                        }
                    }
                }
            }
        }

        if order.len() != self.passes.len() {
            return Err(RenderGraphError::CycleDetected);
        }

        Ok(order)
    }

    /// Return only dirty passes in topological execution order.
    pub fn dirty_order(&self) -> Result<Vec<PassId>, RenderGraphError> {
        Ok(self
            .execution_order()?
            .into_iter()
            .filter(|id| self.passes.get(id).is_some_and(|p| p.dirty))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn topological_order_and_invalidation() {
        let mut graph = RenderGraph::new();
        let bg = graph.add_pass("bg", PassKind::Clear, vec![]).unwrap();
        let layer = graph.add_pass("layer1", PassKind::Layer, vec![bg]).unwrap();
        let blur = graph
            .add_pass(
                "blur",
                PassKind::Effect {
                    effect_id: "gaussianblur".into(),
                },
                vec![layer],
            )
            .unwrap();
        let out = graph.add_pass("out", PassKind::Output, vec![blur]).unwrap();

        let order = graph.execution_order().unwrap();
        assert_eq!(order, vec![bg, layer, blur, out]);

        for id in &order {
            graph.mark_clean(*id);
        }
        assert!(graph.dirty_order().unwrap().is_empty());

        graph.invalidate(layer);
        assert_eq!(graph.dirty_order().unwrap(), vec![layer, blur, out]);
    }

    #[test]
    fn missing_dependency_rejected() {
        let mut graph = RenderGraph::new();
        let err = graph
            .add_pass("bad", PassKind::Layer, vec![PassId(99)])
            .unwrap_err();
        assert_eq!(err, RenderGraphError::MissingDependency(PassId(99)));
    }
}
