//! Desktop workspace layout state, recent files LRU, and multi-monitor window bounds clamping.

pub const MAX_RECENT_FILES: usize = 20;

#[derive(Debug, Clone, PartialEq)]
pub struct WindowBounds {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

impl Default for WindowBounds {
    fn default() -> Self {
        Self {
            x: 80,
            y: 60,
            width: 1440,
            height: 900,
            maximized: false,
        }
    }
}

impl WindowBounds {
    pub fn clamp_to_min(&mut self, min_w: u32, min_h: u32) {
        self.width = self.width.max(min_w);
        self.height = self.height.max(min_h);
    }

    pub fn clamp_to_workarea(&mut self, area_x: i32, area_y: i32, area_w: u32, area_h: u32) {
        self.width = self.width.min(area_w.max(320));
        self.height = self.height.min(area_h.max(240));
        let max_x = area_x.saturating_add(area_w.saturating_sub(self.width) as i32);
        let max_y = area_y.saturating_add(area_h.saturating_sub(self.height) as i32);
        self.x = self.x.clamp(area_x, max_x.max(area_x));
        self.y = self.y.clamp(area_y, max_y.max(area_y));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WorkspaceLayout {
    pub window: WindowBounds,
    pub timeline_height_px: u32,
    pub inspector_width_px: u32,
    pub browser_width_px: u32,
    pub show_inspector: bool,
    pub show_browser: bool,
    pub show_timeline: bool,
    pub recent_files: Vec<String>,
}

impl Default for WorkspaceLayout {
    fn default() -> Self {
        Self {
            window: WindowBounds::default(),
            timeline_height_px: 260,
            inspector_width_px: 320,
            browser_width_px: 280,
            show_inspector: true,
            show_browser: true,
            show_timeline: true,
            recent_files: Vec::new(),
        }
    }
}

impl WorkspaceLayout {
    pub fn push_recent(&mut self, path: impl Into<String>) {
        let p = path.into();
        if p.trim().is_empty() {
            return;
        }
        self.recent_files.retain(|existing| existing != &p);
        self.recent_files.insert(0, p);
        self.recent_files.truncate(MAX_RECENT_FILES);
    }

    pub fn remove_recent(&mut self, path: &str) {
        self.recent_files.retain(|existing| existing != path);
    }

    pub fn sanitize(&mut self) {
        self.window.clamp_to_min(640, 480);
        self.timeline_height_px = self.timeline_height_px.clamp(120, 720);
        self.inspector_width_px = self.inspector_width_px.clamp(220, 640);
        self.browser_width_px = self.browser_width_px.clamp(200, 600);
        self.recent_files.truncate(MAX_RECENT_FILES);
    }

    pub fn to_kv_text(&self) -> String {
        let mut lines = vec![
            format!("window.x={}", self.window.x),
            format!("window.y={}", self.window.y),
            format!("window.width={}", self.window.width),
            format!("window.height={}", self.window.height),
            format!("window.maximized={}", self.window.maximized),
            format!("panel.timeline_height={}", self.timeline_height_px),
            format!("panel.inspector_width={}", self.inspector_width_px),
            format!("panel.browser_width={}", self.browser_width_px),
            format!("panel.show_inspector={}", self.show_inspector),
            format!("panel.show_browser={}", self.show_browser),
            format!("panel.show_timeline={}", self.show_timeline),
        ];
        for (i, path) in self.recent_files.iter().enumerate() {
            lines.push(format!("recent.{i}={path}"));
        }
        lines.join("\n")
    }

    pub fn from_kv_text(input: &str) -> Self {
        let mut layout = Self::default();
        let mut recent: Vec<(usize, String)> = Vec::new();
        for line in input.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() || trimmed.starts_with('#') {
                continue;
            }
            let Some((k, v)) = trimmed.split_once('=') else {
                continue;
            };
            match k.trim() {
                "window.x" => {
                    if let Ok(n) = v.trim().parse::<i32>() {
                        layout.window.x = n;
                    }
                }
                "window.y" => {
                    if let Ok(n) = v.trim().parse::<i32>() {
                        layout.window.y = n;
                    }
                }
                "window.width" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        layout.window.width = n;
                    }
                }
                "window.height" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        layout.window.height = n;
                    }
                }
                "window.maximized" => {
                    layout.window.maximized = v.trim().eq_ignore_ascii_case("true");
                }
                "panel.timeline_height" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        layout.timeline_height_px = n;
                    }
                }
                "panel.inspector_width" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        layout.inspector_width_px = n;
                    }
                }
                "panel.browser_width" => {
                    if let Ok(n) = v.trim().parse::<u32>() {
                        layout.browser_width_px = n;
                    }
                }
                "panel.show_inspector" => {
                    layout.show_inspector = v.trim().eq_ignore_ascii_case("true");
                }
                "panel.show_browser" => {
                    layout.show_browser = v.trim().eq_ignore_ascii_case("true");
                }
                "panel.show_timeline" => {
                    layout.show_timeline = v.trim().eq_ignore_ascii_case("true");
                }
                other => {
                    if let Some(idx_s) = other.strip_prefix("recent.") {
                        if let Ok(idx) = idx_s.parse::<usize>() {
                            recent.push((idx, v.trim().to_string()));
                        }
                    }
                }
            }
        }
        recent.sort_by_key(|(i, _)| *i);
        layout.recent_files = recent.into_iter().map(|(_, p)| p).collect();
        layout.sanitize();
        layout
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kv_roundtrip_preserves_recent_order() {
        let mut l = WorkspaceLayout::default();
        l.push_recent("a.amproj");
        l.push_recent("b.amproj");
        l.push_recent("a.amproj");
        l.timeline_height_px = 310;
        let text = l.to_kv_text();
        let parsed = WorkspaceLayout::from_kv_text(&text);
        assert_eq!(parsed.recent_files, vec!["a.amproj", "b.amproj"]);
        assert_eq!(parsed.timeline_height_px, 310);
    }

    #[test]
    fn clamp_keeps_window_on_screen() {
        let mut w = WindowBounds {
            x: 5000,
            y: -100,
            width: 1920,
            height: 1080,
            maximized: false,
        };
        w.clamp_to_workarea(0, 0, 1280, 720);
        assert_eq!(w.width, 1280);
        assert_eq!(w.height, 720);
        assert_eq!(w.x, 0);
        assert_eq!(w.y, 0);
    }
}
