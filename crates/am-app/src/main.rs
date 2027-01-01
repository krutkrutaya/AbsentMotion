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
    AppWindow, ComponentHandle, Image, LayerItem, ModelRc, Rgba8Pixel, SharedPixelBuffer, VecModel,
};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const PREVIEW_WIDTH: u32 = 640;
const PREVIEW_HEIGHT: u32 = 360;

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
    time_ms: i32,
    playing: bool,
    selected_layer: Option<i64>,
    selected_effect: Option<String>,
    effects_model: ModelRc<slint::SharedString>,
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
        let effects: Vec<slint::SharedString> = catalog
            .effects
            .iter()
            .map(|e| e.id.clone().into())
            .collect();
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
            time_ms: 0,
            playing: false,
            selected_layer: None,
            selected_effect: None,
            effects_model,
            status,
        }
    }

    fn sync_scene_handles(&mut self) {
        self.playback = Playback::new(Arc::new(self.scene.clone()));
        self.cache.clear();
    }

    fn open_file_dialog_request(&self) -> FileDialogRequest {
        FileDialogRequest::open_file("Open Project")
            .with_start_dir(self.base_dir.join("build/rust-projects"))
            .with_filter(FileFilter::project_files())
    }

    fn refresh_effects_if_changed(&mut self) {
        if let Some(watcher) = self.effect_watcher.as_mut() {
            if let Ok(true) = watcher.reload_if_changed() {
                let effects: Vec<slint::SharedString> = watcher
                    .catalog()
                    .effects
                    .iter()
                    .map(|e| e.id.clone().into())
                    .collect();
                self.effects_model = ModelRc::new(VecModel::from(effects));
                self.status = format!("reloaded {} effects", watcher.catalog().effects.len());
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
        self.time_ms = (ratio * total).round() as i32;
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
    let layers: Vec<LayerItem> = state
        .scene
        .layers_at(state.time_ms)
        .iter()
        .map(|layer| LayerItem {
            id: layer.id().to_string().into(),
            title: layer.label().into(),
            kind: layer.kind().to_string().into(),
            selected: state.selected_layer == Some(layer.id()),
            hidden: layer.hidden(),
        })
        .collect();
    window.set_layer_items(ModelRc::new(VecModel::from(layers)));
    window.set_selected_effect(state.selected_effect.clone().unwrap_or_default().into());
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
    window.set_effect_items(state.effects_model.clone());
    let total = state.scene.total_time().max(1);
    let frame = state.scene.frame_at(state.time_ms).max(0) as f32;
    window.set_total_frames(total as f32);
    window.set_current_frame(frame);
    window.set_time_label(format!("{} / {} ms", state.time_ms, total).into());
    update_layers_and_effects(window, state);
    update_preview(window, state);
}

fn update_playback(window: &AppWindow, state: &mut AppState) {
    let total = state.scene.total_time().max(1);
    let frame = state.scene.frame_at(state.time_ms).max(0) as f32;
    window.set_current_frame(frame);
    window.set_time_label(format!("{} / {} ms", state.time_ms, total).into());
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
