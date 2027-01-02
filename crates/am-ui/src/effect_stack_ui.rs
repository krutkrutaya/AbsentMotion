//! UI state model for a layer's ordered effect stack (reorder, enable/bypass, duplicate, delete).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StackEffectItem {
    pub instance_id: u64,
    pub effect_id: String,
    pub label: String,
    pub enabled: bool,
    pub expanded: bool,
}

#[derive(Debug, Clone, Default)]
pub struct EffectStackState {
    next_id: u64,
    items: Vec<StackEffectItem>,
}

impl EffectStackState {
    pub fn push(&mut self, effect_id: impl Into<String>, label: impl Into<String>) -> u64 {
        self.next_id = self.next_id.saturating_add(1);
        let id = self.next_id;
        self.items.push(StackEffectItem {
            instance_id: id,
            effect_id: effect_id.into(),
            label: label.into(),
            enabled: true,
            expanded: true,
        });
        id
    }

    pub fn remove(&mut self, instance_id: u64) -> bool {
        let before = self.items.len();
        self.items.retain(|i| i.instance_id != instance_id);
        self.items.len() != before
    }

    pub fn toggle_enabled(&mut self, instance_id: u64) -> Option<bool> {
        let item = self
            .items
            .iter_mut()
            .find(|i| i.instance_id == instance_id)?;
        item.enabled = !item.enabled;
        Some(item.enabled)
    }

    pub fn toggle_expanded(&mut self, instance_id: u64) -> Option<bool> {
        let item = self
            .items
            .iter_mut()
            .find(|i| i.instance_id == instance_id)?;
        item.expanded = !item.expanded;
        Some(item.expanded)
    }

    pub fn move_item(&mut self, from: usize, to: usize) -> bool {
        if from >= self.items.len() || to >= self.items.len() || from == to {
            return false;
        }
        let item = self.items.remove(from);
        self.items.insert(to, item);
        true
    }

    pub fn duplicate(&mut self, instance_id: u64) -> Option<u64> {
        let pos = self
            .items
            .iter()
            .position(|i| i.instance_id == instance_id)?;
        let clone_src = self.items[pos].clone();
        self.next_id = self.next_id.saturating_add(1);
        let new_id = self.next_id;
        self.items.insert(
            pos + 1,
            StackEffectItem {
                instance_id: new_id,
                ..clone_src
            },
        );
        Some(new_id)
    }

    pub fn items(&self) -> &[StackEffectItem] {
        &self.items
    }

    pub fn enabled_count(&self) -> usize {
        self.items.iter().filter(|i| i.enabled).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stack_reorder_toggle_and_duplicate() {
        let mut st = EffectStackState::default();
        let a = st.push("blur", "Blur");
        let b = st.push("glow", "Glow");
        assert!(st.move_item(1, 0));
        assert_eq!(st.items()[0].instance_id, b);
        st.toggle_enabled(a);
        assert_eq!(st.enabled_count(), 1);
        let c = st.duplicate(b).unwrap();
        assert_eq!(st.items().len(), 3);
        assert_eq!(st.items()[1].instance_id, c);
    }
}
