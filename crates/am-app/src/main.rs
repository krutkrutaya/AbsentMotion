use am_assets::{AssetManager, BundleKind, EffectCatalogWatcher};
use am_core::{import_alight_file, mix_scene_audio, EffectCatalog, ProjectStore, Scene, XmlNode};
use am_desktop::{
    FileDialogRequest, FileFilter, MenuBar, ShortcutRegistry, TrayConfig, TrayStatus,
};
use am_engine::{Playback, PlaybackState, PreviewCache};
use am_mcp::McpServer;
use am_render::{
    export_frames, ExportFormat, ExportSettings, FrameBuffer, FrameSource, HybridRenderer,
};
use am_ui::{
    export_preset_ui::{builtin_export_presets, UiExportPreset},
    filter_effects,
    notification_feed::{NoticeSeverity, NotificationFeed},
    ruler_format::{format_ruler_label, RulerFormat},
    timeline_snap::{SnapEngine, SnapSource},
    AppWindow, BlendMode, ComponentHandle, ExportPresetItem, HomeTab, Image, KeyframeMarker,
    LayerItem, ModelRc, ProjectCard, Rgba8Pixel, ScreenTab, SharedPixelBuffer, TimelineViewState,
    UndoStack, VecModel,
};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PREVIEW_WIDTH: u32 = 640;
const PREVIEW_HEIGHT: u32 = 360;

#[derive(Debug, Clone)]
struct UiKeyframe {
    id: String,
    layer_id: i64,
    time_ms: i32,
}

struct AppState {
    base_dir: PathBuf,
    store: ProjectStore,
    renderer: HybridRenderer,
    cache: PreviewCache,
    playback: Playback,
    assets: AssetManager,
    effect_watcher: Option<EffectCatalogWatcher>,
    menu_bar: MenuBar,
    shortcuts: ShortcutRegistry,
    tray: TrayConfig,
    project_id: String,
    scene: Scene,
    undo_stack: UndoStack<Scene>,
    active_screen: ScreenTab,
    home_tab: HomeTab,
    inspector_tab: String,
    timeline_view: TimelineViewState,
    time_ms: i32,
    playing: bool,
    selected_layer: Option<i64>,
    selected_effect: Option<String>,
    effect_search: String,
    all_effects: Vec<String>,
    effects_model: ModelRc<slint::SharedString>,
    keyframes: Vec<UiKeyframe>,
    selected_keyframe: Option<String>,
    next_kf_id: u64,
    snap_engine: SnapEngine,
    ruler_format: RulerFormat,
    export_presets: Vec<UiExportPreset>,
    selected_export_preset_id: String,
    notifications: NotificationFeed,
    status: String,
}

impl AppState {
    fn load_or_create(base_dir: PathBuf) -> Self {
        let store = ProjectStore::new(base_dir.join("build/rust-projects"));
        let effects_dir = base_dir.join("assets/effects");
        let effect_watcher = EffectCatalogWatcher::load(&effects_dir).ok();
        let catalog = effect_watcher
            .as_ref()
            .map(|w| w.catalog().clone())
            .or_else(|| EffectCatalog::load_dir(&effects_dir).ok())
            .unwrap_or_default();

        let mut assets = AssetManager::new();
        for font_dir in ["assets/fonts", "testdata/fonts"] {
            let p = base_dir.join(font_dir);
            if p.is_dir() {
                assets.fonts.scan_dir(&p);
            }
        }
        for (rel, kind) in [
            ("assets/luts", BundleKind::Lut),
            ("assets/textures", BundleKind::Texture),
            ("assets/brushes", BundleKind::BrushPack),
            ("assets/presets", BundleKind::Preset),
        ] {
            let p = base_dir.join(rel);
            if p.is_dir() {
                assets.scan_category(&p, kind);
            }
        }

        let menu_bar = MenuBar::default_editor();
        let shortcuts = ShortcutRegistry::default_editor();
        let tray = TrayConfig::default();
        let cache = PreviewCache::new();
        let renderer = HybridRenderer::new(true);
        let (project_id, scene) = match store.list().into_iter().next() {
            Some(info) => match store.load(&info.id) {
                Ok(scene) => (info.id, scene),
                Err(_) => ("demo".to_string(), demo_scene()),
            },
            None => {
                let scene = demo_scene();
                let _ = store.save("demo", &scene);
                ("demo".to_string(), scene)
            }
        };
        let playback = Playback::new(Arc::new(scene.clone()));
        let status = format!(
            "{} renderer | {} effects | {} fonts | {} shortcuts",
            renderer.backend_name(),
            catalog.effects.len(),
            assets.fonts.len(),
            shortcuts.len(),
        );
        let all_effects: Vec<String> = catalog.effects.iter().map(|e| e.id.clone()).collect();
        let effects: Vec<slint::SharedString> =
            all_effects.iter().cloned().map(Into::into).collect();
        let effects_model = ModelRc::new(VecModel::from(effects));
        Self {
            base_dir,
            store,
            renderer,
            cache,
            playback,
            assets,
            effect_watcher,
            menu_bar,
            shortcuts,
            tray,
            project_id,
            scene,
            undo_stack: UndoStack::new(50),
            active_screen: ScreenTab::Editor,
            home_tab: HomeTab::Projects,
            inspector_tab: "transform".to_string(),
            timeline_view: TimelineViewState::default(),
            time_ms: 0,
            playing: false,
            selected_layer: None,
            selected_effect: None,
            effect_search: String::new(),
            all_effects,
            effects_model,
            keyframes: Vec::new(),
            selected_keyframe: None,
            next_kf_id: 1,
            snap_engine: SnapEngine::default(),
            ruler_format: RulerFormat::Timecode,
            export_presets: builtin_export_presets(),
            selected_export_preset_id: "yt_1080p60".to_string(),
            notifications: NotificationFeed::new(32),
            status,
        }
    }

    fn sync_scene_handles(&mut self) {
        self.playback = Playback::new(Arc::new(self.scene.clone()));
        self.cache.clear();
        self.undo_stack.clear();
        self.keyframes.clear();
        self.selected_keyframe = None;
    }

    fn rebuild_effects_model(&mut self) {
        let filtered: Vec<slint::SharedString> =
            filter_effects(&self.all_effects, &self.effect_search)
                .into_iter()
                .map(|id| id.to_string().into())
                .collect();
        self.effects_model = ModelRc::new(VecModel::from(filtered));
    }

    fn set_effect_search(&mut self, query: &str) {
        self.effect_search = query.to_string();
        self.rebuild_effects_model();
    }

    fn set_selected_layer_shape(&mut self, shape: &str) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if self.scene.set_layer_attr(layer_id, "s", Some(shape)) {
            self.status = format!("shape {shape} on layer {layer_id}");
        }
    }

    fn adjust_selected_layer_size(&mut self, delta: f32) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        let next = (200.0 + delta).clamp(16.0, 2000.0);
        let val = format!("{next:.1},{next:.1}");
        if self
            .scene
            .set_layer_property(layer_id, "size", "vec2", &val)
        {
            self.status = format!("size {next:.0}px on layer {layer_id}");
        }
    }

    fn set_selected_layer_text(&mut self, text: &str) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if let Some(node) = self.scene.layer_node_mut(layer_id) {
            let mut content = XmlNode::new("content");
            content.text = text.to_string();
            *node = node.with_child("content", Some(content));
            self.status = format!("updated text on layer {layer_id}");
        }
    }

    fn adjust_selected_layer_font_size(&mut self, delta: f32) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let current = self
            .scene
            .layer_node(layer_id)
            .and_then(|n| n.get("size"))
            .and_then(|s| s.parse::<f32>().ok())
            .unwrap_or(24.0);
        let next = (current + delta).clamp(8.0, 256.0);
        self.push_undo();
        if self
            .scene
            .set_layer_attr(layer_id, "size", Some(&format!("{next:.1}")))
        {
            self.status = format!("font size {next:.0}px on layer {layer_id}");
        }
    }

    fn adjust_selected_layer_border(&mut self, delta: f32) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let current = self
            .scene
            .layer_node(layer_id)
            .and_then(|n| n.child("border"))
            .and_then(|b| b.get("width"))
            .and_then(|w| w.parse::<f32>().ok())
            .unwrap_or(0.0);
        let next = (current + delta).clamp(0.0, 64.0);
        self.push_undo();
        if let Some(node) = self.scene.layer_node_mut(layer_id) {
            let border = node
                .child("border")
                .cloned()
                .unwrap_or_else(|| XmlNode::new("border"))
                .with_attr("width", &format!("{next:.1}"));
            *node = node.with_child("border", Some(border));
            self.status = format!("border width {next:.0}px on layer {layer_id}");
        }
    }

    fn set_selected_layer_border_color(&mut self, hex: &str) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if let Some(node) = self.scene.layer_node_mut(layer_id) {
            let border = node
                .child("border")
                .cloned()
                .unwrap_or_else(|| XmlNode::new("border"))
                .with_attr("color", hex);
            *node = node.with_child("border", Some(border));
            self.status = format!("border color {hex} on layer {layer_id}");
        }
    }

    fn toggle_selected_layer_shadow(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let enabled = self
            .scene
            .layer_node(layer_id)
            .and_then(|n| n.child("shadow"))
            .and_then(|s| s.get("direction"))
            .is_some();
        self.push_undo();
        if let Some(node) = self.scene.layer_node_mut(layer_id) {
            let next = if enabled {
                None
            } else {
                Some(
                    XmlNode::new("shadow")
                        .with_attr("direction", "outside")
                        .with_attr("size", "12"),
                )
            };
            *node = node.with_child("shadow", next);
            self.status = format!(
                "shadow {} on layer {layer_id}",
                if enabled { "off" } else { "on" }
            );
        }
    }

    fn add_keyframe_at_playhead(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let id = format!("kf-{}", self.next_kf_id);
        self.next_kf_id += 1;
        let time_ms = self.time_ms;
        self.keyframes.push(UiKeyframe {
            id: id.clone(),
            layer_id,
            time_ms,
        });
        self.selected_keyframe = Some(id);
        self.status = format!("added keyframe at {time_ms} ms on layer {layer_id}");
    }

    fn pick_keyframe(&mut self, id: &str) {
        if let Some(kf) = self.keyframes.iter().find(|k| k.id == id) {
            self.selected_keyframe = Some(kf.id.clone());
            self.selected_layer = Some(kf.layer_id);
            self.time_ms = kf.time_ms;
            self.playback.set_time(kf.time_ms);
            self.status = format!("jumped to keyframe {} ({} ms)", kf.id, kf.time_ms);
        }
    }

    fn push_undo(&mut self) {
        self.undo_stack.push(self.scene.clone());
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.undo(self.scene.clone()) {
            self.scene = prev;
            self.cache.clear();
            self.status = "undo".to_string();
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.undo_stack.redo(self.scene.clone()) {
            self.scene = next;
            self.cache.clear();
            self.status = "redo".to_string();
        }
    }

    fn toggle_selected_layer_lock(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let locked = self
            .scene
            .layer_node(layer_id)
            .map(|n| n.get("locked") == Some("true"))
            .unwrap_or(false);
        self.push_undo();
        let next = if locked { None } else { Some("true") };
        if self.scene.set_layer_attr(layer_id, "locked", next) {
            self.status = format!(
                "layer {layer_id} {}",
                if locked { "unlocked" } else { "locked" }
            );
        }
    }

    fn nudge_selected_layer(&mut self, dx: f32, dy: f32) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let Some(loc) = self
            .scene
            .layers_at(self.time_ms)
            .iter()
            .find(|l| l.id() == layer_id)
            .map(|l| l.location())
        else {
            return;
        };
        self.push_undo();
        let val = format!("{:.2},{:.2},{:.2}", loc[0] + dx, loc[1] + dy, loc[2]);
        if self.scene.set_layer_transform(layer_id, "location", &val) {
            self.status = format!(
                "moved layer {layer_id} to ({:.0}, {:.0})",
                loc[0] + dx,
                loc[1] + dy
            );
        }
    }

    fn scale_selected_layer(&mut self, delta: f32) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let Some(scale) = self
            .scene
            .layers_at(self.time_ms)
            .iter()
            .find(|l| l.id() == layer_id)
            .map(|l| l.scale())
        else {
            return;
        };
        self.push_undo();
        let nx = (scale[0] + delta).clamp(0.1, 10.0);
        let ny = (scale[1] + delta).clamp(0.1, 10.0);
        let val = format!("{nx:.3},{ny:.3}");
        if self.scene.set_layer_transform(layer_id, "scale", &val) {
            self.status = format!("scaled layer {layer_id} to {nx:.2}x");
        }
    }

    fn rotate_selected_layer(&mut self, delta_deg: f32) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let Some(rot) = self
            .scene
            .layers_at(self.time_ms)
            .iter()
            .find(|l| l.id() == layer_id)
            .map(|l| l.rotation())
        else {
            return;
        };
        self.push_undo();
        let next = (rot + delta_deg).rem_euclid(360.0);
        let val = format!("{next:.2}");
        if self.scene.set_layer_transform(layer_id, "rotation", &val) {
            self.status = format!("rotated layer {layer_id} to {next:.1}°");
        }
    }

    fn set_selected_layer_opacity(&mut self, opacity: f32) {
        let Some(layer_id) = self.selected_layer else {
            return;
        };
        let clamped = opacity.clamp(0.0, 1.0);
        let val = format!("{clamped:.3}");
        if self.scene.set_layer_transform(layer_id, "opacity", &val) {
            self.status = format!("opacity {:.0}%", clamped * 100.0);
        }
    }

    fn set_selected_layer_fill(&mut self, hex: &str) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if self
            .scene
            .set_layer_attr(layer_id, "fillType", Some("color"))
            && self
                .scene
                .set_layer_property(layer_id, "fillColor", "color", hex)
        {
            self.status = format!("fill color {hex} on layer {layer_id}");
        }
    }

    fn set_selected_layer_blend(&mut self, mode: &str) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let parsed = BlendMode::parse(mode);
        self.push_undo();
        let val = if parsed == BlendMode::Normal {
            None
        } else {
            Some(parsed.as_str())
        };
        if self.scene.set_layer_attr(layer_id, "blending", val) {
            self.status = format!("blend {} on layer {layer_id}", parsed.as_str());
        }
    }

    fn step_frame(&mut self, delta: i32) {
        let step = TimelineViewState::frame_step_ms(self.scene.fps());
        let total = self.scene.total_time().max(1) as i32;
        self.time_ms = (self.time_ms + delta * step).clamp(0, total);
        self.playback.set_time(self.time_ms);
    }

    fn reset_playhead(&mut self) {
        self.time_ms = 0;
        self.playback.set_time(0);
    }

    fn export_wav(&mut self) {
        let path = self
            .base_dir
            .join(format!("build/rust-export-{}.wav", self.project_id));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let duration = self.scene.total_time().max(1);
        match mix_scene_audio(&self.scene, Some(&self.base_dir), Some(duration)) {
            Ok(wav) => match wav.save(&path) {
                Ok(()) => self.status = format!("exported {}", path.display()),
                Err(e) => self.status = format!("wav save failed: {e}"),
            },
            Err(e) => self.status = format!("wav mix failed: {e}"),
        }
    }

    fn open_file_dialog_request(&self) -> FileDialogRequest {
        FileDialogRequest::open_file("Open Project")
            .with_start_dir(self.base_dir.join("build/rust-projects"))
            .with_filter(FileFilter::project_files())
    }

    fn refresh_effects_if_changed(&mut self) {
        if let Some(watcher) = self.effect_watcher.as_mut() {
            if let Ok(true) = watcher.reload_if_changed() {
                self.all_effects = watcher
                    .catalog()
                    .effects
                    .iter()
                    .map(|e| e.id.clone())
                    .collect();
                self.rebuild_effects_model();
                self.status = format!("reloaded {} effects", self.all_effects.len());
            }
        }
    }

    fn render(&mut self, width: u32, height: u32) -> Option<FrameBuffer> {
        self.tray.set_status(TrayStatus::Rendering);
        let result = self.renderer.render(
            &self.scene,
            self.time_ms,
            width,
            height,
            Some(&self.base_dir),
        );
        self.tray.set_status(TrayStatus::Idle);
        match result {
            Ok(frame) => Some(frame),
            Err(e) => {
                self.status = format!("render failed: {e}");
                None
            }
        }
    }

    fn new_project(&mut self) {
        let millis = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let id = format!("project-{millis}");
        let scene = demo_scene();
        if let Err(e) = self.store.save(&id, &scene) {
            self.status = format!("new project failed: {e}");
            return;
        }
        self.project_id = id;
        self.scene = scene;
        self.time_ms = 0;
        self.selected_layer = None;
        self.selected_effect = None;
        self.playing = false;
        self.sync_scene_handles();
        self.status = format!("created {}", self.project_id);
    }

    fn open_next_project(&mut self) {
        let projects = self.store.list();
        if projects.is_empty() {
            self.status = "no projects on disk".to_string();
            return;
        }
        let next = projects
            .iter()
            .position(|p| p.id == self.project_id)
            .map(|i| (i + 1) % projects.len())
            .unwrap_or(0);
        let id = projects[next].id.clone();
        match self.store.load(&id) {
            Ok(scene) => {
                self.project_id = id;
                self.scene = scene;
                self.time_ms = 0;
                self.selected_layer = None;
                self.selected_effect = None;
                self.playing = false;
                self.sync_scene_handles();
                self.status = format!("opened {}", self.project_id);
            }
            Err(e) => self.status = format!("open failed: {e}"),
        }
    }

    fn save_project(&mut self) {
        match self.store.save(&self.project_id, &self.scene) {
            Ok(path) => self.status = format!("saved {}", path.display()),
            Err(e) => self.status = format!("save failed: {e}"),
        }
    }

    fn toggle_play(&mut self) {
        self.playing = !self.playing;
        self.playback.set_state(if self.playing {
            PlaybackState::Playing
        } else {
            PlaybackState::Paused
        });
        self.status = if self.playing {
            "playing".to_string()
        } else {
            "paused".to_string()
        };
    }

    fn set_frame_slider(&mut self, value: f32) {
        let total = self.scene.total_time().max(1) as f32;
        let max_frame = self.scene.fps().max(1) as f32 * total / 1000.0;
        let ratio = if max_frame > 0.0 {
            (value / max_frame).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let raw_ms = (ratio * total).round() as i32;
        self.snap_engine.clear();
        for kf in &self.keyframes {
            self.snap_engine.add_target(kf.time_ms, SnapSource::Marker);
        }
        let step_ms = (1000.0 / self.scene.fps().max(1) as f32).round() as i32;
        self.snap_engine.grid_step_ms = Some(step_ms.max(1));
        self.time_ms = self.snap_engine.snap(raw_ms).time_ms.clamp(0, total as i32);
    }

    fn toggle_snap(&mut self) {
        self.snap_engine.enabled = !self.snap_engine.enabled;
        let msg = if self.snap_engine.enabled {
            "timeline snap enabled"
        } else {
            "timeline snap disabled"
        };
        self.notifications.push(
            NoticeSeverity::Info,
            "Snap",
            msg,
            self.time_ms.max(0) as u64,
        );
        self.status = msg.to_string();
    }

    fn cycle_ruler_format(&mut self) {
        self.ruler_format = match self.ruler_format {
            RulerFormat::Timecode => RulerFormat::Frames,
            RulerFormat::Frames => RulerFormat::Seconds,
            RulerFormat::Seconds => RulerFormat::Milliseconds,
            RulerFormat::Milliseconds => RulerFormat::Timecode,
        };
        self.status = format!("ruler format: {}", self.ruler_format_label());
    }

    fn ruler_format_label(&self) -> &'static str {
        match self.ruler_format {
            RulerFormat::Timecode => "TC",
            RulerFormat::Frames => "FR",
            RulerFormat::Seconds => "SEC",
            RulerFormat::Milliseconds => "MS",
        }
    }

    fn select_export_preset(&mut self, id: &str) {
        if let Some(p) = self.export_presets.iter().find(|p| p.id == id) {
            self.selected_export_preset_id = p.id.clone();
            let est = p.estimate_size_mib(self.scene.total_time().max(1) as u64);
            self.status = format!(
                "preset {} ({}x{}, ~{est:.2} MiB)",
                p.label, p.width, p.height
            );
        }
    }

    fn pick_layer(&mut self, id: &str) {
        if let Ok(id) = id.parse::<i64>() {
            if self.scene.layer_node(id).is_some() {
                self.selected_layer = Some(id);
                self.status = format!("layer {id} selected");
            }
        }
    }

    fn pick_effect(&mut self, effect_id: &str) {
        self.selected_effect = Some(effect_id.to_string());
        let Some(layer_id) = self.selected_layer else {
            self.status = format!("{effect_id} selected; pick a layer first");
            return;
        };
        if self.scene.layer_node(layer_id).is_none() {
            self.status = "selected layer disappeared".to_string();
            return;
        }
        self.push_undo();
        let Some(node) = self.scene.layer_node_mut(layer_id) else {
            self.status = "selected layer disappeared".to_string();
            return;
        };
        let effect = XmlNode::new("effect").with_attrs([
            ("id", effect_id.to_string()),
            ("locallyApplied", "true".to_string()),
        ]);
        if !node
            .children
            .iter()
            .any(|c| c.name == "effect" && c.get("id") == Some(effect_id))
        {
            node.children.push(effect);
        }
        self.status = format!("applied {effect_id} to layer {layer_id}");
    }

    fn export_png(&mut self) {
        let width = self.scene.width().clamp(16, 3840);
        let height = self.scene.height().clamp(16, 3840);
        let path = self.base_dir.join(format!(
            "build/rust-export-{}-{}.png",
            self.project_id, self.time_ms
        ));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        match self.renderer.render(
            &self.scene,
            self.time_ms,
            width,
            height,
            Some(&self.base_dir),
        ) {
            Ok(frame) => match frame.save_png(&path) {
                Ok(()) => self.status = format!("exported {}", path.display()),
                Err(e) => self.status = format!("export failed: {e}"),
            },
            Err(e) => self.status = format!("export failed: {e}"),
        }
    }
    fn add_shape(&mut self) {
        self.push_undo();
        let id = self.scene.next_id();
        let x = self.scene.width() as f32 * 0.5 + ((id % 5) as f32 - 2.0) * 40.0;
        let y = self.scene.height() as f32 * 0.5 + ((id % 3) as f32 - 1.0) * 40.0;
        let new_id = self.scene.add_shape(
            &format!("Shape {id}"),
            [200.0, 160.0],
            [x, y, 0.0],
            0xff4e8cff,
        );
        self.selected_layer = Some(new_id);
        self.status = format!("added shape {new_id}");
    }

    fn toggle_selected_layer_visible(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        let hidden = self
            .scene
            .layer_node(layer_id)
            .map(|n| n.get("hidden") == Some("true"))
            .unwrap_or(false);
        self.push_undo();
        if self.scene.set_layer_hidden(layer_id, !hidden) {
            self.status = format!(
                "layer {layer_id} {}",
                if hidden { "shown" } else { "hidden" }
            );
        }
    }

    fn duplicate_selected_layer(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if let Some(new_id) = self.scene.duplicate_layer(layer_id) {
            self.selected_layer = Some(new_id);
            self.status = format!("duplicated {layer_id} -> {new_id}");
        }
    }

    fn delete_selected_layer(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if self.scene.remove_layer(layer_id) {
            self.selected_layer = None;
            self.status = format!("deleted layer {layer_id}");
        }
    }

    fn move_selected_layer_up(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if self.scene.reorder_layer(layer_id, -1) {
            self.status = format!("moved layer {layer_id} up");
        } else {
            self.status = "cannot move layer further up".to_string();
        }
    }

    fn move_selected_layer_down(&mut self) {
        let Some(layer_id) = self.selected_layer else {
            self.status = "pick a layer first".to_string();
            return;
        };
        self.push_undo();
        if self.scene.reorder_layer(layer_id, 1) {
            self.status = format!("moved layer {layer_id} down");
        } else {
            self.status = "cannot move layer further down".to_string();
        }
    }

    fn export_animation(&mut self, format: ExportFormat) {
        let width = self.scene.width().clamp(16, 1280);
        let height = self.scene.height().clamp(16, 1280);
        let ext = match format {
            ExportFormat::Png => "png",
            ExportFormat::Gif => "gif",
            ExportFormat::Mp4 => "mp4",
            ExportFormat::Wav => "wav",
        };
        let path = self
            .base_dir
            .join(format!("build/rust-export-{}.{}", self.project_id, ext));
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let settings = ExportSettings {
            format,
            width,
            height,
            fps: self.scene.fps().max(1).min(30),
            start_ms: 0,
            end_ms: self.scene.total_time().max(1) as i32,
        };
        let mut source = SceneFrameSource {
            renderer: &self.renderer,
            scene: &self.scene,
            base_dir: &self.base_dir,
        };
        match export_frames(&mut source, &settings, &path) {
            Ok(result) => {
                self.status = format!("exported {} frames -> {}", result.frames, result.path)
            }
            Err(e) => self.status = format!("export failed: {e}"),
        }
    }
}

fn demo_scene() -> Scene {
    let mut scene = Scene::new("Rust Demo", 1280, 720, 60, 3000, 0xff10131c);
    scene.add_shape("Red box", [320.0, 220.0], [400.0, 360.0, 0.0], 0xffee4767);
    scene.add_shape("Green box", [260.0, 260.0], [640.0, 360.0, 0.0], 0xff3ddc97);
    scene.add_shape("Blue box", [320.0, 220.0], [880.0, 360.0, 0.0], 0xff4e8cff);
    scene
}

fn update_layers_and_effects(window: &AppWindow, state: &AppState) {
    let total = state.scene.total_time().max(1) as f32;
    let active_layers = state.scene.layers_at(state.time_ms);
    let mut selected_label = String::new();
    let mut transform_summary = "Select a layer to inspect".to_string();
    let mut selected_opacity = 1.0f32;
    let mut selected_blend = "normal".to_string();
    let mut selected_shape = ".rect".to_string();
    let mut selected_text = String::new();
    let mut selected_shadow = false;
    let layers: Vec<LayerItem> = active_layers
        .iter()
        .map(|layer| {
            let locked = state
                .scene
                .layer_node(layer.id())
                .map(|n| n.get("locked") == Some("true"))
                .unwrap_or(false);
            let is_sel = state.selected_layer == Some(layer.id());
            if is_sel {
                selected_label = layer.label().to_string();
                let loc = layer.location();
                let sc = layer.scale();
                let rot = layer.rotation();
                selected_opacity = layer.opacity().clamp(0.0, 1.0);
                if let Some(node) = state.scene.layer_node(layer.id()) {
                    selected_blend = node.get("blending").unwrap_or("normal").to_string();
                    selected_shape = node.get("s").unwrap_or(".rect").to_string();
                    selected_text = node
                        .child("content")
                        .map(|c| c.text.clone())
                        .unwrap_or_default();
                    selected_shadow = node
                        .child("shadow")
                        .and_then(|s| s.get("direction"))
                        .is_some();
                }
                transform_summary = format!(
                    "Pos ({:.0}, {:.0})  Scale {:.2}x  Rot {:.0}°\nTime {}–{} ms",
                    loc[0],
                    loc[1],
                    sc[0],
                    rot,
                    layer.start_time(),
                    layer.end_time()
                );
            }
            let start_frac = (layer.start_time() as f32 / total).clamp(0.0, 1.0);
            let end_frac = (layer.end_time() as f32 / total).clamp(start_frac + 0.02, 1.0);
            LayerItem {
                id: layer.id().to_string().into(),
                title: layer.label().into(),
                kind: layer.kind().to_string().into(),
                selected: is_sel,
                hidden: layer.hidden(),
                locked,
                start_frac,
                end_frac,
            }
        })
        .collect();
    let cards: Vec<ProjectCard> = state
        .store
        .list()
        .into_iter()
        .map(|info| ProjectCard {
            id: info.id.clone().into(),
            title: info.title.into(),
            meta: format!(
                "{} · {}x{}",
                info.id,
                state.scene.width(),
                state.scene.height()
            )
            .into(),
        })
        .collect();
    let kf_markers: Vec<KeyframeMarker> = state
        .keyframes
        .iter()
        .map(|kf| KeyframeMarker {
            id: kf.id.clone().into(),
            layer_id: kf.layer_id.to_string().into(),
            time_frac: (kf.time_ms as f32 / total).clamp(0.0, 1.0),
            selected: state.selected_keyframe.as_deref() == Some(kf.id.as_str()),
        })
        .collect();
    window.set_layer_items(ModelRc::new(VecModel::from(layers)));
    window.set_keyframe_markers(ModelRc::new(VecModel::from(kf_markers)));
    window.set_project_cards(ModelRc::new(VecModel::from(cards)));
    window.set_selected_effect(state.selected_effect.clone().unwrap_or_default().into());
    window.set_effect_search(state.effect_search.clone().into());
    window.set_selected_layer_label(selected_label.into());
    window.set_transform_summary(transform_summary.into());
    window.set_selected_layer_opacity(selected_opacity);
    window.set_selected_layer_blend(selected_blend.into());
    window.set_selected_layer_shape(selected_shape.into());
    window.set_selected_layer_text(selected_text.into());
    window.set_selected_layer_shadow(selected_shadow);
    window.set_inspector_tab(state.inspector_tab.clone().into());
    window.set_home_tab(state.home_tab.as_str().into());
}

fn update_preview(window: &AppWindow, state: &mut AppState) {
    if let Some(frame) = state.render(PREVIEW_WIDTH, PREVIEW_HEIGHT) {
        let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(
            &frame.rgba,
            frame.width,
            frame.height,
        );
        window.set_preview(Image::from_rgba8(pixels));
    }
    window.set_status_text(state.status.clone().into());
}

fn update_ui(window: &AppWindow, state: &mut AppState) {
    window.set_project_title(state.scene.title().into());
    window.set_playing(state.playing);
    window.set_snap_enabled(state.snap_engine.enabled);
    window.set_ruler_format_label(state.ruler_format_label().into());
    window.set_active_screen(state.active_screen.as_str().into());
    window.set_can_undo(state.undo_stack.can_undo());
    window.set_can_redo(state.undo_stack.can_redo());
    window.set_timeline_zoom(state.timeline_view.zoom);
    window.set_effect_items(state.effects_model.clone());
    let total = state.scene.total_time().max(1);
    let fps = state.scene.fps().max(1) as f32;
    let max_frames = (fps * total as f32 / 1000.0).max(1.0);
    let frame = state.scene.frame_at(state.time_ms).max(0) as f32;
    let preset_items: Vec<ExportPresetItem> = state
        .export_presets
        .iter()
        .map(|p| {
            let est = p.estimate_size_mib(total as u64);
            ExportPresetItem {
                id: p.id.clone().into(),
                label: p.label.clone().into(),
                meta: format!(
                    "{} · {}x{} · ~{est:.1} MiB",
                    p.aspect_label(),
                    p.width,
                    p.height
                )
                .into(),
                selected: p.id == state.selected_export_preset_id,
            }
        })
        .collect();
    window.set_export_preset_items(ModelRc::new(VecModel::from(preset_items)));
    let summary = state
        .export_presets
        .iter()
        .find(|p| p.id == state.selected_export_preset_id)
        .map(|p| {
            let est = p.estimate_size_mib(total as u64);
            format!(
                "Selected: {} ({}x{} @ {} fps, {}, ~{est:.2} MiB)",
                p.label, p.width, p.height, p.fps, p.container,
            )
        })
        .unwrap_or_default();
    window.set_preset_summary(summary.into());
    window.set_total_frames(max_frames);
    window.set_current_frame(frame);
    let cur_lbl = format_ruler_label(state.time_ms, fps, state.ruler_format);
    let tot_lbl = format_ruler_label(total.min(i32::MAX as u32) as i32, fps, state.ruler_format);
    window.set_time_label(format!("{cur_lbl} / {tot_lbl}").into());
    update_layers_and_effects(window, state);
    update_preview(window, state);
}

fn update_playback(window: &AppWindow, state: &mut AppState) {
    let total = state.scene.total_time().max(1);
    let fps = state.scene.fps().max(1) as f32;
    let frame = state.scene.frame_at(state.time_ms).max(0) as f32;
    window.set_current_frame(frame);
    let cur_lbl = format_ruler_label(state.time_ms, fps, state.ruler_format);
    let tot_lbl = format_ruler_label(total.min(i32::MAX as u32) as i32, fps, state.ruler_format);
    window.set_time_label(format!("{cur_lbl} / {tot_lbl}").into());
    update_preview(window, state);
}

fn refresh(weak: &slint::Weak<AppWindow>, state: &Rc<RefCell<AppState>>) {
    if let Some(window) = weak.upgrade() {
        let mut state = state.borrow_mut();
        update_ui(&window, &mut state);
    }
}

fn refresh_playback(weak: &slint::Weak<AppWindow>, state: &Rc<RefCell<AppState>>) {
    if let Some(window) = weak.upgrade() {
        let mut state = state.borrow_mut();
        update_playback(&window, &mut state);
    }
}

fn run_gui() -> Result<(), String> {
    let state = Rc::new(RefCell::new(AppState::load_or_create(find_base_dir())));
    let window = AppWindow::new().map_err(|e| format!("slint window: {e}"))?;
    let weak = window.as_weak();

    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_new_project(move || {
            state.borrow_mut().new_project();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_open_project(move || {
            state.borrow_mut().open_next_project();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_save_project(move || {
            state.borrow_mut().save_project();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_toggle_play(move || {
            state.borrow_mut().toggle_play();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_timeline_changed(move |value| {
            state.borrow_mut().set_frame_slider(value);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_layer_picked(move |id| {
            state.borrow_mut().pick_layer(&id);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_effect_picked(move |effect| {
            state.borrow_mut().pick_effect(&effect);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_export_png(move || {
            state.borrow_mut().export_png();
            refresh(&weak, &state);
        });
    }

    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_add_shape(move || {
            state.borrow_mut().add_shape();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_toggle_layer_visible(move || {
            state.borrow_mut().toggle_selected_layer_visible();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_duplicate_layer(move || {
            state.borrow_mut().duplicate_selected_layer();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_delete_layer(move || {
            state.borrow_mut().delete_selected_layer();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_move_layer_up(move || {
            state.borrow_mut().move_selected_layer_up();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_move_layer_down(move || {
            state.borrow_mut().move_selected_layer_down();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_export_gif(move || {
            state.borrow_mut().export_animation(ExportFormat::Gif);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_export_mp4(move || {
            state.borrow_mut().export_animation(ExportFormat::Mp4);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_export_wav(move || {
            state.borrow_mut().export_wav();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_toggle_layer_lock(move || {
            state.borrow_mut().toggle_selected_layer_lock();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_nudge_layer(move |dx, dy| {
            state.borrow_mut().nudge_selected_layer(dx, dy);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_undo(move || {
            state.borrow_mut().undo();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_redo(move || {
            state.borrow_mut().redo();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_screen_selected(move |screen| {
            state.borrow_mut().active_screen = ScreenTab::parse(&screen);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_zoom_changed(move |z| {
            state.borrow_mut().timeline_view.set_zoom(z);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_step_prev_frame(move || {
            state.borrow_mut().step_frame(-1);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_step_next_frame(move || {
            state.borrow_mut().step_frame(1);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_reset_playhead(move || {
            state.borrow_mut().reset_playhead();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_scale_layer(move |ds| {
            state.borrow_mut().scale_selected_layer(ds);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_rotate_layer(move |dr| {
            state.borrow_mut().rotate_selected_layer(dr);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_opacity_changed(move |o| {
            state.borrow_mut().set_selected_layer_opacity(o);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_color_selected(move |hex| {
            state.borrow_mut().set_selected_layer_fill(&hex);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_blend_selected(move |mode| {
            state.borrow_mut().set_selected_layer_blend(&mode);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_inspector_tab_selected(move |tab| {
            state.borrow_mut().inspector_tab = tab.to_string();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_home_tab_selected(move |tab| {
            state.borrow_mut().home_tab = HomeTab::parse(&tab);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_effect_search_changed(move |query| {
            state.borrow_mut().set_effect_search(&query);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_shape_selected(move |shape| {
            state.borrow_mut().set_selected_layer_shape(&shape);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_shape_size_delta(move |delta| {
            state.borrow_mut().adjust_selected_layer_size(delta);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_text_changed(move |text| {
            state.borrow_mut().set_selected_layer_text(&text);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_text_size_delta(move |delta| {
            state.borrow_mut().adjust_selected_layer_font_size(delta);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_border_width_delta(move |delta| {
            state.borrow_mut().adjust_selected_layer_border(delta);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_border_color_selected(move |hex| {
            state.borrow_mut().set_selected_layer_border_color(&hex);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_shadow_toggled(move || {
            state.borrow_mut().toggle_selected_layer_shadow();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_add_keyframe(move || {
            state.borrow_mut().add_keyframe_at_playhead();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_keyframe_picked(move |id| {
            state.borrow_mut().pick_keyframe(&id);
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_toggle_snap(move || {
            state.borrow_mut().toggle_snap();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_cycle_ruler_format(move || {
            state.borrow_mut().cycle_ruler_format();
            refresh(&weak, &state);
        });
    }
    {
        let state = state.clone();
        let weak = weak.clone();
        window.on_export_preset_selected(move |id| {
            state.borrow_mut().select_export_preset(&id);
            refresh(&weak, &state);
        });
    }

    refresh(&weak, &state);

    let timer = slint::Timer::default();
    {
        let state = state.clone();
        let weak = weak.clone();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(33),
            move || {
                let playing = {
                    let mut state = state.borrow_mut();
                    if !state.playing {
                        false
                    } else {
                        let total = state.scene.total_time().max(1) as i32;
                        state.time_ms = (state.time_ms + 33) % total;
                        true
                    }
                };
                if playing {
                    refresh_playback(&weak, &state);
                }
            },
        );
    }

    window.run().map_err(|e| format!("slint run: {e}"))?;
    drop(timer);
    Ok(())
}

fn find_base_dir() -> PathBuf {
    if let Ok(dir) = std::env::var("AM_BASE_DIR") {
        let path = PathBuf::from(dir);
        if path.join("assets/effects").is_dir() {
            return path.canonicalize().unwrap_or(path);
        }
    }
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    for candidate in [
        cwd.clone(),
        cwd.join(".."),
        cwd.join("../.."),
        cwd.join("../../.."),
    ] {
        if candidate.join("assets/effects").is_dir() {
            return candidate.canonicalize().unwrap_or(candidate);
        }
    }
    cwd
}

fn arg_value(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}

fn run_headless(args: &[String]) -> Result<(), String> {
    let base = find_base_dir();
    let scene = match arg_value(args, "--scene") {
        Some(path) => {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("cannot read {path}: {e}"))?;
            Scene::parse(&text)?
        }
        None => demo_scene(),
    };
    let time_ms = arg_value(args, "--time")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let width = arg_value(args, "--width")
        .and_then(|v| v.parse().ok())
        .unwrap_or(scene.width());
    let height = arg_value(args, "--height")
        .and_then(|v| v.parse().ok())
        .unwrap_or(scene.height());
    let out = arg_value(args, "--out").unwrap_or_else(|| "build/rust-headless.png".to_string());
    let renderer = HybridRenderer::new(!args.iter().any(|a| a == "--no-gpu"));
    let frame = renderer.render(&scene, time_ms, width, height, Some(Path::new(&base)))?;
    let out_path = if Path::new(&out).is_absolute() {
        PathBuf::from(&out)
    } else {
        base.join(&out)
    };
    frame.save_png(&out_path)?;
    println!(
        "rendered '{}' at {} ms, {}x{}, backend {} -> {}",
        scene.title(),
        time_ms,
        width,
        height,
        renderer.backend_name(),
        out_path.display()
    );
    Ok(())
}

struct SceneFrameSource<'a> {
    renderer: &'a HybridRenderer,
    scene: &'a Scene,
    base_dir: &'a Path,
}

impl FrameSource for SceneFrameSource<'_> {
    fn render(&mut self, time_ms: i32, width: u32, height: u32) -> Result<FrameBuffer, String> {
        self.renderer
            .render(self.scene, time_ms, width, height, Some(self.base_dir))
    }
}

fn run_export(args: &[String]) -> Result<(), String> {
    let base = find_base_dir();
    let scene = match arg_value(args, "--scene") {
        Some(path) => {
            let text =
                std::fs::read_to_string(&path).map_err(|e| format!("cannot read {path}: {e}"))?;
            Scene::parse(&text)?
        }
        None => {
            let store = ProjectStore::new(base.join("build/rust-projects"));
            match store.list().into_iter().next() {
                Some(info) => store.load(&info.id).unwrap_or_else(|_| demo_scene()),
                None => demo_scene(),
            }
        }
    };
    let format_text = arg_value(args, "--format")
        .or_else(|| {
            args.iter()
                .find_map(|a| a.strip_prefix("--export=").map(str::to_string))
        })
        .or_else(|| arg_value(args, "--export").filter(|v| !v.starts_with("--")))
        .unwrap_or_else(|| "mp4".to_string());
    let format = ExportFormat::parse(&format_text)
        .ok_or_else(|| format!("unknown export format: {format_text}"))?;
    let width = arg_value(args, "--width")
        .and_then(|v| v.parse().ok())
        .unwrap_or(scene.width());
    let height = arg_value(args, "--height")
        .and_then(|v| v.parse().ok())
        .unwrap_or(scene.height());
    let fps = arg_value(args, "--fps")
        .and_then(|v| v.parse().ok())
        .unwrap_or(scene.fps());
    let start_ms = arg_value(args, "--start")
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    let end_ms = arg_value(args, "--end")
        .and_then(|v| v.parse().ok())
        .unwrap_or(scene.total_time() as i32);
    let default_out = match format {
        ExportFormat::Png => "build/rust-export.png",
        ExportFormat::Gif => "build/rust-export.gif",
        ExportFormat::Mp4 => "build/rust-export.mp4",
        ExportFormat::Wav => "build/rust-export.wav",
    };
    let out = arg_value(args, "--out").unwrap_or_else(|| default_out.to_string());
    let out_path = if Path::new(&out).is_absolute() {
        PathBuf::from(&out)
    } else {
        base.join(&out)
    };
    if format == ExportFormat::Wav {
        let duration = (end_ms - start_ms).max(0) as u32;
        let wav = mix_scene_audio(&scene, Some(&base), Some(duration))?;
        if let Some(parent) = out_path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
            }
        }
        wav.save(&out_path)
            .map_err(|e| format!("cannot save wav: {e}"))?;
        println!(
            "exported '{}' (duration {}ms) as WAV -> {}",
            scene.title(),
            end_ms - start_ms,
            out_path.display()
        );
        return Ok(());
    }
    let renderer = HybridRenderer::new(!args.iter().any(|a| a == "--no-gpu"));
    let settings = ExportSettings {
        format,
        width,
        height,
        fps,
        start_ms,
        end_ms,
    };
    let mut source = SceneFrameSource {
        renderer: &renderer,
        scene: &scene,
        base_dir: Path::new(&base),
    };
    let result = export_frames(&mut source, &settings, &out_path)?;
    println!(
        "exported '{}' ({} frames, {}x{}) with {} -> {}",
        scene.title(),
        result.frames,
        result.width,
        result.height,
        renderer.backend_name(),
        result.path
    );
    Ok(())
}

fn run_import_alight(args: &[String]) -> Result<(), String> {
    let path = arg_value(args, "--import-alight")
        .ok_or_else(|| "missing path after --import-alight".to_string())?;
    let base = find_base_dir();
    let catalog = EffectCatalog::load_dir(&base.join("assets/effects")).ok();
    let full = if Path::new(&path).is_absolute() {
        PathBuf::from(&path)
    } else {
        base.join(&path)
    };
    let imported = import_alight_file(&full, catalog.as_ref(), Some(&base))?;
    let id = arg_value(args, "--id").unwrap_or_else(|| {
        let derived = am_core::store::sanitize_id(&imported.scene.title());
        if derived == "project" {
            "imported".to_string()
        } else {
            derived
        }
    });
    let store = ProjectStore::new(base.join("build/rust-projects"));
    store.save(&id, &imported.scene)?;
    println!(
        "imported '{}' as project '{}': {} layers, {} effects mapped, {} unknown, {} media added ({} missing)",
        imported.scene.title(),
        id,
        imported.scene.layer_nodes().len(),
        imported.mapped_effects,
        imported.unknown_effects.len(),
        imported.added_media,
        imported.missing_media.len()
    );
    Ok(())
}

fn run_mcp() -> Result<(), String> {
    let base = find_base_dir();
    let store = ProjectStore::new(base.join("build/rust-projects"));
    let catalog = EffectCatalog::load_dir(&base.join("assets/effects")).ok();
    let server = McpServer::new(store, base, catalog);
    server.run_stdio()
}

fn print_help() {
    println!("AbsentMotion Rust rewrite ({})", env!("CARGO_PKG_VERSION"));
    println!("  am-app                      start the Slint + Skia + wgpu editor");
    println!("  am-app --version            print version and exit");
    println!("  am-app --info               print subsystem summary (desktop, assets, engine)");
    println!("  am-app --mcp                run the MCP backend over stdio");
    println!("  am-app --headless [--scene file.xml] [--time ms] [--width n] [--height n] [--out file.png] [--no-gpu]");
    println!("  am-app --export <png|gif|mp4|wav> [--scene file.xml] [--out path] [--width n] [--height n] [--fps n] [--start ms] [--end ms] [--no-gpu]");
    println!("  am-app --import-alight <file.xml|archive> [--id project-id]");
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CliMode {
    Help,
    Version,
    Info,
    Mcp,
    ImportAlight,
    Headless,
    Export,
    Gui,
}

fn parse_cli_mode(args: &[String]) -> CliMode {
    if args.iter().any(|a| a == "--help" || a == "-h") {
        CliMode::Help
    } else if args.iter().any(|a| a == "--version" || a == "-V") {
        CliMode::Version
    } else if args.iter().any(|a| a == "--info") {
        CliMode::Info
    } else if args.iter().any(|a| a == "--mcp") {
        CliMode::Mcp
    } else if args.iter().any(|a| a == "--import-alight") {
        CliMode::ImportAlight
    } else if args.iter().any(|a| a == "--headless") {
        CliMode::Headless
    } else if args
        .iter()
        .any(|a| a == "--export" || a.starts_with("--export="))
    {
        CliMode::Export
    } else {
        CliMode::Gui
    }
}

fn run_info() -> Result<(), String> {
    let base = find_base_dir();
    let mut state = AppState::load_or_create(base);
    state.refresh_effects_if_changed();
    let _req = state.open_file_dialog_request();
    println!("version: {}", env!("CARGO_PKG_VERSION"));
    println!("menus: {}", state.menu_bar.menus.len());
    println!("shortcuts: {}", state.shortcuts.len());
    println!("fonts: {}", state.assets.fonts.len());
    println!("assets: {}", state.assets.len());
    println!("cache_entries: {}", state.cache.len());
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = match parse_cli_mode(&args) {
        CliMode::Help => {
            print_help();
            Ok(())
        }
        CliMode::Version => {
            println!("am-app {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        CliMode::Info => run_info(),
        CliMode::Mcp => run_mcp(),
        CliMode::ImportAlight => run_import_alight(&args),
        CliMode::Headless => run_headless(&args),
        CliMode::Export => run_export(&args),
        CliMode::Gui => run_gui(),
    };
    if let Err(error) = result {
        eprintln!("am-app: {error}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_mode_dispatch() {
        let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        assert_eq!(parse_cli_mode(&s(&[])), CliMode::Gui);
        assert_eq!(parse_cli_mode(&s(&["--help"])), CliMode::Help);
        assert_eq!(parse_cli_mode(&s(&["--version"])), CliMode::Version);
        assert_eq!(parse_cli_mode(&s(&["--info"])), CliMode::Info);
        assert_eq!(parse_cli_mode(&s(&["--mcp"])), CliMode::Mcp);
        assert_eq!(parse_cli_mode(&s(&["--headless"])), CliMode::Headless);
        assert_eq!(parse_cli_mode(&s(&["--export=mp4"])), CliMode::Export);
        assert_eq!(
            parse_cli_mode(&s(&["--import-alight", "a.xml"])),
            CliMode::ImportAlight
        );
    }

    #[test]
    fn arg_value_extracts_flag() {
        let args = vec![
            "--scene".to_string(),
            "demo.xml".to_string(),
            "--time".to_string(),
            "500".to_string(),
        ];
        assert_eq!(arg_value(&args, "--scene").as_deref(), Some("demo.xml"));
        assert_eq!(arg_value(&args, "--time").as_deref(), Some("500"));
        assert_eq!(arg_value(&args, "--missing"), None);
    }

    #[test]
    fn app_state_wires_desktop_assets_and_engine() {
        let menu = MenuBar::default_editor();
        let shortcuts = ShortcutRegistry::default_editor();
        let tray = TrayConfig::default();
        let scene = demo_scene();
        let playback = Playback::new(Arc::new(scene.clone()));
        let cache = PreviewCache::new();
        let assets = AssetManager::new();

        assert!(menu.find_action("file.save").is_some());
        assert!(!shortcuts.is_empty());
        assert_eq!(tray.status, TrayStatus::Idle);
        assert_eq!(playback.total_time(), scene.total_time() as i32);
        assert!(cache.is_empty());
        assert!(assets.is_empty());
    }
}
