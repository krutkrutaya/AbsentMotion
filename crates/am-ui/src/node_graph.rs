//! Visual effect/compositing node graph model with cycle detection and topological sorting.

use std::collections::{BTreeMap, HashSet};

pub type NodeId = u64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketKind {
    Image,
    Mask,
    Scalar,
    Color,
}

#[derive(Debug, Clone, PartialEq)]
pub struct GraphNode {
    pub id: NodeId,
    pub kind: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub inputs: Vec<(String, SocketKind)>,
    pub outputs: Vec<(String, SocketKind)>,
    pub bypassed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphEdge {
    pub from_node: NodeId,
    pub from_socket: usize,
    pub to_node: NodeId,
    pub to_socket: usize,
}

#[derive(Debug, Clone, Default)]
pub struct NodeGraphState {
    next_id: NodeId,
    nodes: BTreeMap<NodeId, GraphNode>,
    edges: Vec<GraphEdge>,
    pub selected: HashSet<NodeId>,
}

impl NodeGraphState {
    pub fn add_node(
        &mut self,
        kind: impl Into<String>,
        label: impl Into<String>,
        x: f32,
        y: f32,
        inputs: Vec<(String, SocketKind)>,
        outputs: Vec<(String, SocketKind)>,
    ) -> NodeId {
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        self.nodes.insert(
            id,
            GraphNode {
                id,
                kind: kind.into(),
                label: label.into(),
                x,
                y,
                inputs,
                outputs,
                bypassed: false,
            },
        );
        id
    }

    pub fn remove_node(&mut self, id: NodeId) -> bool {
        if self.nodes.remove(&id).is_none() {
            return false;
        }
        self.selected.remove(&id);
        self.edges.retain(|e| e.from_node != id && e.to_node != id);
        true
    }

    /// Connects an output socket to an input socket if types match and no cycle is created.
    pub fn connect(
        &mut self,
        from_node: NodeId,
        from_socket: usize,
        to_node: NodeId,
        to_socket: usize,
    ) -> Result<(), &'static str> {
        if from_node == to_node {
            return Err("cannot connect node to itself");
        }
        let src = self.nodes.get(&from_node).ok_or("unknown source node")?;
        let dst = self.nodes.get(&to_node).ok_or("unknown target node")?;
        let (_, src_kind) = src
            .outputs
            .get(from_socket)
            .ok_or("invalid output socket")?;
        let (_, dst_kind) = dst.inputs.get(to_socket).ok_or("invalid input socket")?;
        if src_kind != dst_kind {
            return Err("socket types do not match");
        }
        if self.would_create_cycle(from_node, to_node) {
            return Err("connection would create a cycle");
        }
        // Replace any existing wire feeding the same input socket.
        self.edges
            .retain(|e| !(e.to_node == to_node && e.to_socket == to_socket));
        self.edges.push(GraphEdge {
            from_node,
            from_socket,
            to_node,
            to_socket,
        });
        Ok(())
    }

    pub fn topo_order(&self) -> Vec<NodeId> {
        let mut in_deg: BTreeMap<NodeId, usize> = self.nodes.keys().map(|&id| (id, 0)).collect();
        for e in &self.edges {
            if let Some(d) = in_deg.get_mut(&e.to_node) {
                *d += 1;
            }
        }
        let mut queue: Vec<NodeId> = in_deg
            .iter()
            .filter_map(|(&id, &d)| if d == 0 { Some(id) } else { None })
            .collect();
        let mut order = Vec::with_capacity(self.nodes.len());
        while let Some(id) = queue.first().copied() {
            queue.remove(0);
            order.push(id);
            for e in &self.edges {
                if e.from_node == id {
                    if let Some(d) = in_deg.get_mut(&e.to_node) {
                        *d = d.saturating_sub(1);
                        if *d == 0 {
                            queue.push(e.to_node);
                        }
                    }
                }
            }
        }
        order
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn edge_count(&self) -> usize {
        self.edges.len()
    }

    fn would_create_cycle(&self, from_node: NodeId, to_node: NodeId) -> bool {
        let mut stack = vec![to_node];
        let mut seen = HashSet::new();
        while let Some(cur) = stack.pop() {
            if cur == from_node {
                return true;
            }
            if !seen.insert(cur) {
                continue;
            }
            for e in &self.edges {
                if e.from_node == cur {
                    stack.push(e.to_node);
                }
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connects_valid_chain_and_blocks_cycle() {
        let mut g = NodeGraphState::default();
        let a = g.add_node(
            "src",
            "Source",
            0.0,
            0.0,
            vec![],
            vec![("out".into(), SocketKind::Image)],
        );
        let b = g.add_node(
            "blur",
            "Blur",
            120.0,
            0.0,
            vec![("in".into(), SocketKind::Image)],
            vec![("out".into(), SocketKind::Image)],
        );
        assert!(g.connect(a, 0, b, 0).is_ok());
        assert!(g.connect(b, 0, a, 0).is_err());
        assert_eq!(g.topo_order(), vec![a, b]);
    }
}
