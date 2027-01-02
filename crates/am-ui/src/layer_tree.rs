//! Hierarchical layer tree model for collapsible groups, solo/mute, locking, and z-ordering.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LayerTreeNode {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub label: String,
    pub is_group: bool,
    pub expanded: bool,
    pub visible: bool,
    pub locked: bool,
    pub solo: bool,
    pub color_tag: u32,
}

#[derive(Debug, Clone, Default)]
pub struct LayerTreeState {
    nodes: Vec<LayerTreeNode>,
}

impl LayerTreeState {
    pub fn push(&mut self, node: LayerTreeNode) {
        self.nodes.push(node);
    }

    pub fn nodes(&self) -> &[LayerTreeNode] {
        &self.nodes
    }

    pub fn toggle_expanded(&mut self, id: i64) -> Option<bool> {
        let n = self.nodes.iter_mut().find(|n| n.id == id)?;
        if !n.is_group {
            return Some(false);
        }
        n.expanded = !n.expanded;
        Some(n.expanded)
    }

    pub fn toggle_visible(&mut self, id: i64) -> Option<bool> {
        let n = self.nodes.iter_mut().find(|n| n.id == id)?;
        n.visible = !n.visible;
        Some(n.visible)
    }

    pub fn toggle_locked(&mut self, id: i64) -> Option<bool> {
        let n = self.nodes.iter_mut().find(|n| n.id == id)?;
        n.locked = !n.locked;
        Some(n.locked)
    }

    pub fn toggle_solo(&mut self, id: i64) -> Option<bool> {
        let n = self.nodes.iter_mut().find(|n| n.id == id)?;
        n.solo = !n.solo;
        Some(n.solo)
    }

    /// Returns flattened visible rows with indentation depth, respecting collapsed parent groups.
    pub fn visible_rows(&self) -> Vec<(&LayerTreeNode, usize)> {
        let mut out = Vec::new();
        self.collect_children(None, 0, &mut out);
        out
    }

    fn collect_children<'a>(
        &'a self,
        parent: Option<i64>,
        depth: usize,
        out: &mut Vec<(&'a LayerTreeNode, usize)>,
    ) {
        if depth > 16 {
            return;
        }
        for n in &self.nodes {
            if n.parent_id == parent {
                out.push((n, depth));
                if n.is_group && n.expanded {
                    self.collect_children(Some(n.id), depth + 1, out);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collapsed_group_hides_children() {
        let mut tree = LayerTreeState::default();
        tree.push(LayerTreeNode {
            id: 1,
            parent_id: None,
            label: "Group".into(),
            is_group: true,
            expanded: true,
            visible: true,
            locked: false,
            solo: false,
            color_tag: 0xFF6D_B8FF,
        });
        tree.push(LayerTreeNode {
            id: 2,
            parent_id: Some(1),
            label: "Child".into(),
            is_group: false,
            expanded: false,
            visible: true,
            locked: false,
            solo: false,
            color_tag: 0xFF5B_B4A0,
        });
        assert_eq!(tree.visible_rows().len(), 2);
        tree.toggle_expanded(1);
        assert_eq!(tree.visible_rows().len(), 1);
    }
}
