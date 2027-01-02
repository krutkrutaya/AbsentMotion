//! Dockable panel layout state (left/right/bottom/center slots, collapse, and width clamping).

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DockSlot {
    Left,
    Right,
    Bottom,
    Floating,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DockPanel {
    pub id: String,
    pub title: String,
    pub slot: DockSlot,
    pub size_px: f32,
    pub min_px: f32,
    pub max_px: f32,
    pub collapsed: bool,
    pub visible: bool,
}

#[derive(Clone, Debug, Default)]
pub struct PanelDockLayout {
    panels: Vec<DockPanel>,
}

impl PanelDockLayout {
    pub fn default_editor() -> Self {
        Self {
            panels: vec![
                DockPanel {
                    id: "layers".into(),
                    title: "Layers".into(),
                    slot: DockSlot::Left,
                    size_px: 260.0,
                    min_px: 180.0,
                    max_px: 480.0,
                    collapsed: false,
                    visible: true,
                },
                DockPanel {
                    id: "inspector".into(),
                    title: "Inspector".into(),
                    slot: DockSlot::Right,
                    size_px: 300.0,
                    min_px: 220.0,
                    max_px: 520.0,
                    collapsed: false,
                    visible: true,
                },
                DockPanel {
                    id: "timeline".into(),
                    title: "Timeline".into(),
                    slot: DockSlot::Bottom,
                    size_px: 240.0,
                    min_px: 140.0,
                    max_px: 480.0,
                    collapsed: false,
                    visible: true,
                },
            ],
        }
    }

    pub fn resize(&mut self, id: &str, new_size_px: f32) -> bool {
        let Some(p) = self.panels.iter_mut().find(|p| p.id == id) else {
            return false;
        };
        if !new_size_px.is_finite() {
            return false;
        }
        p.size_px = new_size_px.clamp(p.min_px, p.max_px);
        true
    }

    pub fn toggle_collapsed(&mut self, id: &str) -> bool {
        let Some(p) = self.panels.iter_mut().find(|p| p.id == id) else {
            return false;
        };
        p.collapsed = !p.collapsed;
        true
    }

    pub fn move_to_slot(&mut self, id: &str, slot: DockSlot) -> bool {
        let Some(p) = self.panels.iter_mut().find(|p| p.id == id) else {
            return false;
        };
        p.slot = slot;
        true
    }

    pub fn slot_thickness(&self, slot: DockSlot) -> f32 {
        self.panels
            .iter()
            .filter(|p| p.visible && !p.collapsed && p.slot == slot)
            .map(|p| p.size_px)
            .fold(0.0f32, f32::max)
    }

    /// Compute the remaining central preview viewport `(width, height)`.
    pub fn center_viewport(&self, total_w: f32, total_h: f32) -> (f32, f32) {
        let w =
            (total_w - self.slot_thickness(DockSlot::Left) - self.slot_thickness(DockSlot::Right))
                .max(0.0);
        let h = (total_h - self.slot_thickness(DockSlot::Bottom)).max(0.0);
        (w, h)
    }

    pub fn get(&self, id: &str) -> Option<&DockPanel> {
        self.panels.iter().find(|p| p.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_center_viewport_and_clamps_resize() {
        let mut dock = PanelDockLayout::default_editor();
        assert_eq!(dock.center_viewport(1280.0, 720.0), (720.0, 480.0));
        assert!(dock.resize("inspector", 9999.0));
        assert_eq!(dock.get("inspector").unwrap().size_px, 520.0);
        assert!(dock.toggle_collapsed("timeline"));
        assert_eq!(dock.center_viewport(1280.0, 720.0).1, 720.0);
    }
}
