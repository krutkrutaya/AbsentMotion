use am_core::{
    export_alight_file, import_alight_file, import_alight_xml, mix_scene_audio, parse_color,
    EffectCatalog, Layer, ProjectStore, Scene,
};
use am_render::{export_frames, ExportFormat, ExportSettings, FrameSource, HybridRenderer};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

struct McpFrameSource<'a> {
    renderer: &'a HybridRenderer,
    scene: &'a Scene,
    base_dir: &'a Path,
}

impl FrameSource for McpFrameSource<'_> {
    fn render(
        &mut self,
        time_ms: i32,
        width: u32,
        height: u32,
    ) -> Result<am_render::FrameBuffer, String> {
        self.renderer
            .render(self.scene, time_ms, width, height, Some(self.base_dir))
    }
}

pub struct McpServer {
    store: ProjectStore,
    base_dir: PathBuf,
    catalog: Option<EffectCatalog>,
    renderer: HybridRenderer,
    history: Mutex<HashMap<String, Vec<Scene>>>,
}

impl McpServer {
    pub fn new(store: ProjectStore, base_dir: PathBuf, catalog: Option<EffectCatalog>) -> Self {
        Self {
            store,
            base_dir,
            catalog,
            renderer: HybridRenderer::new(true),
            history: Mutex::new(HashMap::new()),
        }
    }

    pub fn with_renderer(
        store: ProjectStore,
        base_dir: PathBuf,
        catalog: Option<EffectCatalog>,
        renderer: HybridRenderer,
    ) -> Self {
        Self {
            store,
            base_dir,
            catalog,
            renderer,
            history: Mutex::new(HashMap::new()),
        }
    }

    fn remember(&self, project: &str, scene: &Scene) {
        if let Ok(mut history) = self.history.lock() {
            let stack = history.entry(project.to_string()).or_default();
            stack.push(scene.clone());
            if stack.len() > 50 {
                stack.remove(0);
            }
        }
    }

    pub fn handle(&self, request: &Value) -> Option<Value> {
        let id = request.get("id").cloned();
        let method = request.get("method").and_then(Value::as_str).unwrap_or("");
        if id.is_none() {
            return None;
        }
        let id = id.unwrap_or(Value::Null);
        let response = match method {
            "initialize" => Ok(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "absentmotion-rust", "version": am_core::RUST_REWRITE_VERSION }
            })),
            "ping" => Ok(json!({})),
            "tools/list" => Ok(json!({ "tools": tool_list() })),
            "tools/call" => {
                let params = request.get("params").cloned().unwrap_or(Value::Null);
                let name = params.get("name").and_then(Value::as_str).unwrap_or("");
                let args = params
                    .get("arguments")
                    .cloned()
                    .unwrap_or_else(|| json!({}));
                match self.call_tool(name, &args) {
                    Ok(text) => Ok(json!({
                        "content": [{ "type": "text", "text": text }],
                        "isError": false
                    })),
                    Err(message) => Ok(json!({
                        "content": [{ "type": "text", "text": message }],
                        "isError": true
                    })),
                }
            }
            _ => Err((-32601, format!("unknown method: {method}"))),
        };
        Some(match response {
            Ok(result) => json!({ "jsonrpc": "2.0", "id": id, "result": result }),
            Err((code, message)) => {
                json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
            }
        })
    }

    fn call_tool(&self, name: &str, args: &Value) -> Result<String, String> {
        let mutating = matches!(
            name,
            "add_shape"
                | "set_layer_hidden"
                | "set_layer_visible"
                | "set_layer"
                | "delete_layer"
                | "duplicate_layer"
                | "add_effect"
                | "set_effect"
                | "remove_effect"
                | "add_marker"
                | "delete_marker"
                | "reorder_layer"
                | "set_layer_parent"
                | "set_project_settings"
                | "set_keyframe"
                | "delete_keyframes"
                | "split_layer"
        );
        if mutating {
            if let Some(project) = args.get("project").and_then(Value::as_str) {
                if let Ok(scene) = self.store.load(project) {
                    self.remember(project, &scene);
                }
            }
        }
        match name {
            "list_projects" => {
                let list = self.store.list();
                serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
            }
            "get_project" => {
                let id = required_str(args, "project")?;
                let scene = self.store.load(id)?;
                serde_json::to_string_pretty(&scene.summary()).map_err(|e| e.to_string())
            }
            "create_project" => {
                let title = args
                    .get("title")
                    .and_then(Value::as_str)
                    .unwrap_or("Untitled");
                let id = args
                    .get("id")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| am_core::store::sanitize_id(title));
                let width = args.get("width").and_then(Value::as_u64).unwrap_or(1080) as u32;
                let height = args.get("height").and_then(Value::as_u64).unwrap_or(1920) as u32;
                let fps = args.get("fps").and_then(Value::as_u64).unwrap_or(30) as u32;
                let total = args
                    .get("totalTime")
                    .and_then(Value::as_u64)
                    .unwrap_or(3000) as u32;
                let bg = args
                    .get("background")
                    .and_then(Value::as_str)
                    .and_then(parse_color)
                    .unwrap_or(0xff10131c);
                let mut scene = Scene::new(title, width, height, fps, total, bg);
                scene.add_shape(
                    "Red box",
                    [width as f32 * 0.3, height as f32 * 0.3],
                    [width as f32 * 0.5, height as f32 * 0.5, 0.0],
                    0xffff5566,
                );
                self.store.save(&id, &scene)?;
                Ok(json!({ "id": am_core::store::sanitize_id(&id), "title": title }).to_string())
            }
            "add_shape" => {
                let id = required_str(args, "project")?;
                let mut scene = self.store.load(id)?;
                let label = args.get("label").and_then(Value::as_str).unwrap_or("Shape");
                let x = args
                    .get("x")
                    .and_then(Value::as_f64)
                    .unwrap_or(scene.width() as f64 * 0.5) as f32;
                let y = args
                    .get("y")
                    .and_then(Value::as_f64)
                    .unwrap_or(scene.height() as f64 * 0.5) as f32;
                let w = args.get("width").and_then(Value::as_f64).unwrap_or(200.0) as f32;
                let h = args.get("height").and_then(Value::as_f64).unwrap_or(200.0) as f32;
                let color = args
                    .get("color")
                    .and_then(Value::as_str)
                    .and_then(parse_color)
                    .unwrap_or(0xffff5566);
                let layer_id = scene.add_shape(label, [w, h], [x, y, 0.0], color);
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer_id }).to_string())
            }
            "set_layer_hidden" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let hidden = args.get("hidden").and_then(Value::as_bool).unwrap_or(true);
                let mut scene = self.store.load(id)?;
                if !scene.set_layer_hidden(layer, hidden) {
                    return Err(format!("layer {layer} not found"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "hidden": hidden }).to_string())
            }
            "set_layer" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let mut scene = self.store.load(id)?;
                let Some(node) = scene.layer_node(layer).cloned() else {
                    return Err(format!("layer {layer} not found"));
                };
                let base = am_core::Layer::new(&node, 0, scene.fps() as i64).location();
                if let Some(label) = args.get("label").and_then(Value::as_str) {
                    scene.set_layer_attr(layer, "label", Some(label));
                }
                if let Some(hidden) = args.get("hidden").and_then(Value::as_bool) {
                    scene.set_layer_hidden(layer, hidden);
                }
                if args.get("x").is_some() || args.get("y").is_some() {
                    let x = args
                        .get("x")
                        .and_then(Value::as_f64)
                        .map(|v| v as f32)
                        .unwrap_or(base[0]);
                    let y = args
                        .get("y")
                        .and_then(Value::as_f64)
                        .map(|v| v as f32)
                        .unwrap_or(base[1]);
                    scene.set_layer_transform(
                        layer,
                        "location",
                        &format!("{x:.6},{y:.6},{:.6}", base[2]),
                    );
                }
                if let Some(scale) = args.get("scale").and_then(Value::as_f64) {
                    scene.set_layer_transform(layer, "scale", &format!("{scale:.6},{scale:.6}"));
                }
                if let Some(rotation) = args.get("rotation").and_then(Value::as_f64) {
                    scene.set_layer_transform(layer, "rotation", &format!("{:.6}", -rotation));
                }
                if let Some(opacity) = args.get("opacity").and_then(Value::as_f64) {
                    scene.set_layer_transform(
                        layer,
                        "opacity",
                        &format!("{:.6}", opacity.clamp(0.0, 1.0)),
                    );
                }
                let width = args.get("width").and_then(Value::as_f64);
                let height = args.get("height").and_then(Value::as_f64);
                if width.is_some() || height.is_some() {
                    let current = am_core::Layer::new(&node, 0, scene.fps() as i64).size();
                    let w = width.map(|v| v as f32).unwrap_or(current[0]);
                    let h = height.map(|v| v as f32).unwrap_or(current[1]);
                    scene.set_layer_property(layer, "size", "vec2", &format!("{w:.6},{h:.6}"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "updated": true }).to_string())
            }
            "delete_layer" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let mut scene = self.store.load(id)?;
                if !scene.remove_layer(layer) {
                    return Err(format!("layer {layer} not found"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "deleted": true }).to_string())
            }
            "add_effect" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let effect = required_str(args, "effect")?;
                let mut scene = self.store.load(id)?;
                if !scene.add_effect(layer, effect) {
                    return Err(format!("layer {layer} not found"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "effect": effect }).to_string())
            }
            "set_effect" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let effect = required_str(args, "effect")?;
                let property = required_str(args, "property")?;
                let value = args.get("value").cloned().unwrap_or(Value::Null);
                let text = match value {
                    Value::String(s) => s,
                    other => other.to_string(),
                };
                let mut scene = self.store.load(id)?;
                if !scene.set_effect_property(layer, effect, property, &text) {
                    return Err(format!(
                        "effect {effect} or property {property} not found on layer {layer}"
                    ));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "effect": effect, "property": property, "value": text }).to_string())
            }
            "import_alight" => {
                let catalog = self.catalog.as_ref();
                let imported = if let Some(xml) = args.get("xml").and_then(Value::as_str) {
                    import_alight_xml(xml, catalog, Some(&self.base_dir))?
                } else if let Some(path) = args.get("path").and_then(Value::as_str) {
                    let full = if Path::new(path).is_absolute() {
                        PathBuf::from(path)
                    } else {
                        self.base_dir.join(path)
                    };
                    import_alight_file(&full, catalog, Some(&self.base_dir))?
                } else {
                    return Err("import_alight needs either xml or path".to_string());
                };
                let id = args
                    .get("project")
                    .and_then(Value::as_str)
                    .map(|s| am_core::store::sanitize_id(s))
                    .unwrap_or_else(|| {
                        let derived = am_core::store::sanitize_id(&imported.scene.title());
                        if derived == "project" {
                            "imported".to_string()
                        } else {
                            derived
                        }
                    });
                self.store.save(&id, &imported.scene)?;
                let mut summary = imported.summary();
                if let Some(object) = summary.as_object_mut() {
                    object.insert("project".to_string(), json!(id));
                }
                serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())
            }
            "export_alight" => {
                let id = required_str(args, "project")?;
                let scene = self.store.load(id)?;
                let out = args
                    .get("out")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("build/alight-{id}.xml"));
                let out_path = if Path::new(&out).is_absolute() {
                    PathBuf::from(&out)
                } else {
                    self.base_dir.join(&out)
                };
                export_alight_file(&scene, &out_path)?;
                Ok(json!({
                    "path": out_path.display().to_string(),
                    "title": scene.title(),
                })
                .to_string())
            }
            "set_keyframe" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let property = required_str(args, "property")?;
                let time = args.get("time").and_then(Value::as_i64).unwrap_or(0) as i32;
                let value = args.get("value").cloned().unwrap_or(Value::Null);
                let text = match value {
                    Value::String(s) => s,
                    other => other.to_string(),
                };
                let mut scene = self.store.load(id)?;
                if !scene.set_keyframe(layer_id, property, time, &text) {
                    return Err(format!("layer {layer_id} not found"));
                }
                self.store.save(id, &scene)?;
                Ok(
                    json!({ "layer": layer_id, "property": property, "time": time, "value": text })
                        .to_string(),
                )
            }
            "delete_keyframes" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let property = args.get("property").and_then(Value::as_str);
                let mut scene = self.store.load(id)?;
                if !scene.delete_keyframes(layer_id, property) {
                    return Err(format!("no keyframes removed on layer {layer_id}"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer_id, "property": property }).to_string())
            }
            "split_layer" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let time = args.get("time").and_then(Value::as_i64).unwrap_or(0) as i32;
                let mut scene = self.store.load(id)?;
                let new_id = scene
                    .split_layer(layer_id, time)
                    .ok_or_else(|| format!("cannot split layer {layer_id} at {time}ms"))?;
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": new_id, "source": layer_id, "time": time }).to_string())
            }
            "undo" => {
                let id = required_str(args, "project")?;
                let previous = {
                    let mut history = self
                        .history
                        .lock()
                        .map_err(|_| "history lock poisoned".to_string())?;
                    history.get_mut(id).and_then(|stack| stack.pop())
                };
                let Some(scene) = previous else {
                    return Err(format!("nothing to undo for project {id}"));
                };
                self.store.save(id, &scene)?;
                Ok(json!({ "project": id, "restored": true }).to_string())
            }
            "set_layer_visible" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let mut scene = self.store.load(id)?;
                let Some(node) = scene.layer_node(layer_id).cloned() else {
                    return Err(format!("layer {layer_id} not found"));
                };
                let current_hidden = node.get("hidden") == Some("true");
                let visible = args
                    .get("visible")
                    .and_then(Value::as_bool)
                    .unwrap_or(current_hidden);
                if !scene.set_layer_hidden(layer_id, !visible) {
                    return Err(format!("layer {layer_id} not found"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer_id, "visible": visible }).to_string())
            }
            "get_layer" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let scene = self.store.load(id)?;
                let node = scene
                    .layer_node(layer_id)
                    .ok_or_else(|| format!("layer {layer_id} not found"))?
                    .clone();
                let layer = Layer::new(&node, 0, scene.fps() as i64);
                let effects: Vec<Value> = layer
                    .effects()
                    .iter()
                    .map(|effect| {
                        let props: Vec<Value> = effect
                            .children_named("property")
                            .map(|p| json!({ "name": p.get("name"), "value": layer.effect_prop_text(effect, p.get("name").unwrap_or("")) }))
                            .collect();
                        json!({ "id": effect.get("id"), "hidden": effect.get("hidden") == Some("true"), "properties": props })
                    })
                    .collect();
                let summary = json!({
                    "id": layer.id(),
                    "kind": layer.kind(),
                    "label": layer.label(),
                    "startTime": layer.start_time(),
                    "endTime": layer.end_time(),
                    "hidden": layer.hidden(),
                    "location": layer.location(),
                    "pivot": layer.pivot(),
                    "scale": layer.scale(),
                    "rotation": layer.rotation(),
                    "opacity": layer.opacity(),
                    "size": layer.size(),
                    "fillType": layer.fill_type(),
                    "fillColor": am_core::format_color(layer.fill_color()),
                    "effects": effects,
                });
                serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())
            }
            "duplicate_layer" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let mut scene = self.store.load(id)?;
                let new_id = scene
                    .duplicate_layer(layer_id)
                    .ok_or_else(|| format!("layer {layer_id} not found"))?;
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": new_id, "source": layer_id }).to_string())
            }
            "remove_effect" => {
                let id = required_str(args, "project")?;
                let layer_id = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let effect = required_str(args, "effect")?;
                let mut scene = self.store.load(id)?;
                if !scene.remove_effect(layer_id, effect) {
                    return Err(format!("effect {effect} not found on layer {layer_id}"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer_id, "removed": effect }).to_string())
            }
            "describe_effect" => {
                let effect_id = required_str(args, "effect")?;
                let Some(catalog) = &self.catalog else {
                    return Err("effects catalog is not available".to_string());
                };
                let effect = catalog
                    .find(effect_id)
                    .ok_or_else(|| format!("effect {effect_id} not found"))?;
                let summary = json!({
                    "id": effect.id,
                    "name": effect.name,
                    "category": effect.category,
                    "native": effect.native,
                    "description": effect.description,
                    "params": effect.params.iter().map(|p| json!({
                        "id": p.id, "label": p.label, "type": p.kind, "default": p.default,
                        "min": p.min, "max": p.max, "options": p.options
                    })).collect::<Vec<_>>(),
                });
                serde_json::to_string_pretty(&summary).map_err(|e| e.to_string())
            }
            "add_marker" => {
                let id = required_str(args, "project")?;
                let time = args.get("time").and_then(Value::as_i64).unwrap_or(0) as i32;
                let beat = args.get("beat").and_then(Value::as_bool).unwrap_or(false);
                let mut scene = self.store.load(id)?;
                scene.add_marker(time, beat);
                self.store.save(id, &scene)?;
                Ok(json!({ "time": time, "beat": beat }).to_string())
            }
            "list_markers" => {
                let id = required_str(args, "project")?;
                let scene = self.store.load(id)?;
                serde_json::to_string_pretty(&scene.markers()).map_err(|e| e.to_string())
            }
            "delete_marker" => {
                let id = required_str(args, "project")?;
                let time = args.get("time").and_then(Value::as_i64).unwrap_or(0) as i32;
                let mut scene = self.store.load(id)?;
                let removed = scene.remove_marker(time);
                if removed == 0 {
                    return Err(format!("no marker at time {time}ms"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "time": time, "removed": removed }).to_string())
            }
            "reorder_layer" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let delta = args.get("delta").and_then(Value::as_i64).unwrap_or(-1) as i32;
                let mut scene = self.store.load(id)?;
                if !scene.reorder_layer(layer, delta) {
                    return Err(format!("cannot reorder layer {layer} by delta {delta}"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "delta": delta }).to_string())
            }
            "set_layer_parent" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let parent = args.get("parent").and_then(Value::as_i64);
                let mut scene = self.store.load(id)?;
                let parent_str = parent.map(|p| p.to_string());
                if !scene.set_layer_attr(layer, "parent", parent_str.as_deref()) {
                    return Err(format!("layer {layer} not found"));
                }
                self.store.save(id, &scene)?;
                Ok(json!({ "layer": layer, "parent": parent }).to_string())
            }
            "get_keyframes" => {
                let id = required_str(args, "project")?;
                let layer = args
                    .get("layer")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| "layer must be an integer".to_string())?;
                let target = args.get("property").and_then(Value::as_str);
                let scene = self.store.load(id)?;
                let keys = scene.layer_keyframes(layer, target);
                Ok(json!(keys.unwrap_or(Value::Null)).to_string())
            }
            "set_project_settings" => {
                let id = required_str(args, "project")?;
                let mut scene = self.store.load(id)?;
                let title = args.get("title").and_then(Value::as_str);
                let width = args.get("width").and_then(Value::as_u64).map(|v| v as u32);
                let height = args.get("height").and_then(Value::as_u64).map(|v| v as u32);
                let fps = args.get("fps").and_then(Value::as_u64).map(|v| v as u32);
                let total_time = args
                    .get("totalTime")
                    .and_then(Value::as_u64)
                    .map(|v| v as u32);
                let bgcolor = args.get("bgcolor").and_then(Value::as_str);
                scene.set_project_settings(title, width, height, fps, total_time, bgcolor);
                self.store.save(id, &scene)?;
                Ok(json!({ "title": title, "width": width, "height": height, "fps": fps, "totalTime": total_time, "bgcolor": bgcolor }).to_string())
            }
            "export_video" => {
                let id = required_str(args, "project")?;
                let scene = self.store.load(id)?;
                let format_text = args.get("format").and_then(Value::as_str).unwrap_or("mp4");
                let format = ExportFormat::parse(format_text)
                    .ok_or_else(|| format!("unknown export format: {format_text}"))?;
                let width = args
                    .get("width")
                    .and_then(Value::as_u64)
                    .unwrap_or(scene.width() as u64) as u32;
                let height = args
                    .get("height")
                    .and_then(Value::as_u64)
                    .unwrap_or(scene.height() as u64) as u32;
                let fps = args
                    .get("fps")
                    .and_then(Value::as_u64)
                    .unwrap_or(scene.fps() as u64)
                    .max(1) as u32;
                let start_ms = args
                    .get("start_ms")
                    .and_then(Value::as_i64)
                    .unwrap_or(0)
                    .max(0) as i32;
                let end_ms = args
                    .get("end_ms")
                    .and_then(Value::as_i64)
                    .unwrap_or(scene.total_time() as i64) as i32;
                let ext = match format {
                    ExportFormat::Png => "png",
                    ExportFormat::Gif => "gif",
                    ExportFormat::Mp4 => "mp4",
                    ExportFormat::Wav => "wav",
                };
                let out = args
                    .get("out")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("build/rust-export-{id}.{ext}"));
                let out_path = if Path::new(&out).is_absolute() {
                    PathBuf::from(&out)
                } else {
                    self.base_dir.join(&out)
                };
                if format == ExportFormat::Wav {
                    let duration = (end_ms - start_ms).max(0) as u32;
                    let wav = mix_scene_audio(&scene, Some(&self.base_dir), Some(duration))?;
                    if let Some(parent) = out_path.parent() {
                        if !parent.as_os_str().is_empty() {
                            std::fs::create_dir_all(parent)
                                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
                        }
                    }
                    wav.save(&out_path)
                        .map_err(|e| format!("cannot save wav: {e}"))?;
                    Ok(json!({
                        "path": out_path.display().to_string(),
                        "duration_ms": end_ms - start_ms,
                        "format": "wav",
                    })
                    .to_string())
                } else {
                    let settings = ExportSettings {
                        format,
                        width,
                        height,
                        fps,
                        start_ms,
                        end_ms,
                    };
                    let mut source = McpFrameSource {
                        renderer: &self.renderer,
                        scene: &scene,
                        base_dir: &self.base_dir,
                    };
                    let result = export_frames(&mut source, &settings, &out_path)?;
                    Ok(json!({
                        "path": result.path,
                        "frames": result.frames,
                        "width": result.width,
                        "height": result.height,
                        "backend": self.renderer.backend_name(),
                    })
                    .to_string())
                }
            }
            "list_effects" => {
                let Some(catalog) = &self.catalog else {
                    return Err("effects catalog is not available".to_string());
                };
                let query = args.get("query").and_then(Value::as_str).unwrap_or("");
                let list: Vec<Value> = catalog
                    .search(query)
                    .into_iter()
                    .map(|e| json!({ "id": e.id, "name": e.name, "category": e.category, "params": e.params.len() }))
                    .collect();
                serde_json::to_string_pretty(&list).map_err(|e| e.to_string())
            }
            "render_frame" => {
                let id = required_str(args, "project")?;
                let scene = self.store.load(id)?;
                let time_ms = args.get("time_ms").and_then(Value::as_i64).unwrap_or(0) as i32;
                let width = args
                    .get("width")
                    .and_then(Value::as_u64)
                    .unwrap_or(scene.width() as u64) as u32;
                let height = args
                    .get("height")
                    .and_then(Value::as_u64)
                    .unwrap_or(scene.height() as u64) as u32;
                let out = args
                    .get("out")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("build/rust-render-{id}-{time_ms}.png"));
                let frame =
                    self.renderer
                        .render(&scene, time_ms, width, height, Some(&self.base_dir))?;
                frame.save_png(std::path::Path::new(&out))?;
                Ok(json!({ "path": out, "width": width, "height": height, "backend": self.renderer.backend_name() }).to_string())
            }
            "scene_timeline_sheet" => {
                let id = required_str(args, "project")?;
                let scene = self.store.load(id)?;
                let count = args
                    .get("frames")
                    .and_then(Value::as_u64)
                    .unwrap_or(9)
                    .clamp(1, 64) as u32;
                let columns = args
                    .get("columns")
                    .and_then(Value::as_u64)
                    .unwrap_or(3)
                    .clamp(1, 16) as u32;
                let cell_w = args.get("width").and_then(Value::as_u64).unwrap_or(160) as u32;
                let cell_h = args.get("height").and_then(Value::as_u64).unwrap_or(90) as u32;
                let out = args
                    .get("out")
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .unwrap_or_else(|| format!("build/rust-sheet-{id}.png"));
                let total = scene.total_time().max(1) as i64;
                let rows = (count + columns - 1) / columns;
                let sheet_w = columns * cell_w;
                let sheet_h = rows * cell_h;
                let mut sheet = am_render::FrameBuffer::new(sheet_w, sheet_h);
                let mut times = Vec::new();
                for i in 0..count {
                    let t = if count <= 1 {
                        0
                    } else {
                        (total * i as i64 / (count as i64 - 1)) as i32
                    };
                    times.push(t);
                    let frame =
                        self.renderer
                            .render(&scene, t, cell_w, cell_h, Some(&self.base_dir))?;
                    let col = i % columns;
                    let row = i / columns;
                    for y in 0..cell_h.min(frame.height) {
                        for x in 0..cell_w.min(frame.width) {
                            let px = frame.pixel(x, y);
                            sheet.set_pixel(col * cell_w + x, row * cell_h + y, px);
                        }
                    }
                }
                let out_path = if Path::new(&out).is_absolute() {
                    PathBuf::from(&out)
                } else {
                    self.base_dir.join(&out)
                };
                sheet.save_png(&out_path)?;
                Ok(json!({
                    "path": out_path.display().to_string(),
                    "width": sheet_w,
                    "height": sheet_h,
                    "frames": count,
                    "columns": columns,
                    "times": times,
                })
                .to_string())
            }
            _ => Err(format!("unknown tool: {name}")),
        }
    }

    pub fn run_stdio(&self) -> Result<(), String> {
        let stdin = std::io::stdin();
        let mut stdout = std::io::stdout().lock();
        for line in stdin.lock().lines() {
            let line = line.map_err(|e| format!("stdin: {e}"))?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let request: Value = match serde_json::from_str(trimmed) {
                Ok(v) => v,
                Err(e) => {
                    let response = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("parse error: {e}") } });
                    writeln!(stdout, "{response}").map_err(|e| e.to_string())?;
                    stdout.flush().map_err(|e| e.to_string())?;
                    continue;
                }
            };
            if let Some(response) = self.handle(&request) {
                writeln!(stdout, "{response}").map_err(|e| e.to_string())?;
                stdout.flush().map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }
}

fn required_str<'a>(args: &'a Value, key: &str) -> Result<&'a str, String> {
    args.get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string argument: {key}"))
}

fn tool_list() -> Value {
    json!([
        {
            "name": "list_projects",
            "description": "List projects saved by AbsentMotion Rust.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        },
        {
            "name": "get_project",
            "description": "Show a project's settings and layers.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "create_project",
            "description": "Create a new project with a default shape.",
            "inputSchema": { "type": "object", "properties": { "title": { "type": "string" }, "id": { "type": "string" }, "width": { "type": "integer" }, "height": { "type": "integer" }, "fps": { "type": "integer" }, "totalTime": { "type": "integer" }, "background": { "type": "string" } }, "additionalProperties": false }
        },
        {
            "name": "add_shape",
            "description": "Add a coloured rectangle layer to a project.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "label": { "type": "string" }, "x": { "type": "number" }, "y": { "type": "number" }, "width": { "type": "number" }, "height": { "type": "number" }, "color": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "set_layer_hidden",
            "description": "Hide or show a layer.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "hidden": { "type": "boolean" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "set_layer",
            "description": "Change a layer's label, position, scale, rotation, opacity, size or visibility.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "label": { "type": "string" }, "x": { "type": "number" }, "y": { "type": "number" }, "width": { "type": "number" }, "height": { "type": "number" }, "scale": { "type": "number" }, "rotation": { "type": "number" }, "opacity": { "type": "number" }, "hidden": { "type": "boolean" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "delete_layer",
            "description": "Delete a layer from a project.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "add_effect",
            "description": "Put an effect from the catalog on a layer.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "effect": { "type": "string" } }, "required": ["project", "layer", "effect"], "additionalProperties": false }
        },
        {
            "name": "set_effect",
            "description": "Set a property value of an effect on a layer.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "effect": { "type": "string" }, "property": { "type": "string" }, "value": {} }, "required": ["project", "layer", "effect", "property", "value"], "additionalProperties": false }
        },
        {
            "name": "import_alight",
            "description": "Import an Alight Motion scene XML or archive and save it as a project.",
            "inputSchema": { "type": "object", "properties": { "path": { "type": "string" }, "xml": { "type": "string" }, "project": { "type": "string" } }, "additionalProperties": false }
        },
        {
            "name": "export_alight",
            "description": "Export a project as an Alight Motion compatible XML scene file.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "out": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "set_keyframe",
            "description": "Set a property value at a time and make it a keyframe.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "property": { "type": "string" }, "time": { "type": "integer" }, "value": {} }, "required": ["project", "layer", "property", "time", "value"], "additionalProperties": false }
        },
        {
            "name": "delete_keyframes",
            "description": "Remove the keyframes of one property, or of every property of the layer.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "property": { "type": "string" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "split_layer",
            "description": "Cut a layer in two at a time.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "time": { "type": "integer" } }, "required": ["project", "layer", "time"], "additionalProperties": false }
        },
        {
            "name": "undo",
            "description": "Undo the last change this server made to a project.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "set_layer_visible",
            "description": "Show or hide a layer. Without visible, the current state is flipped.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "visible": { "type": "boolean" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "get_layer",
            "description": "Show a layer's transform, size, fill and effects.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "duplicate_layer",
            "description": "Copy a layer and place the copy above it.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "remove_effect",
            "description": "Take an effect off a layer.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "effect": { "type": "string" } }, "required": ["project", "layer", "effect"], "additionalProperties": false }
        },
        {
            "name": "describe_effect",
            "description": "Show an effect's settings with their ranges and default values.",
            "inputSchema": { "type": "object", "properties": { "effect": { "type": "string" } }, "required": ["effect"], "additionalProperties": false }
        },
        {
            "name": "add_marker",
            "description": "Add a marker to the timeline.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "time": { "type": "integer" }, "beat": { "type": "boolean" } }, "required": ["project", "time"], "additionalProperties": false }
        },
        {
            "name": "list_markers",
            "description": "List all bookmarks/markers in a project.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "delete_marker",
            "description": "Remove a bookmark/marker at a specific time.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "time": { "type": "integer" } }, "required": ["project", "time"], "additionalProperties": false }
        },
        {
            "name": "reorder_layer",
            "description": "Move a layer up/down in the layer stack. delta=-1 moves up, 1 moves down.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "delta": { "type": "integer" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "set_layer_parent",
            "description": "Set or clear a layer's parent (for hierarchical transforms).",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "parent": { "type": "integer" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "get_keyframes",
            "description": "Get keyframes for a layer property (or all properties if none specified).",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "layer": { "type": "integer" }, "property": { "type": "string" } }, "required": ["project", "layer"], "additionalProperties": false }
        },
        {
            "name": "set_project_settings",
            "description": "Change project title, size, fps, duration, or background color.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "title": { "type": "string" }, "width": { "type": "integer" }, "height": { "type": "integer" }, "fps": { "type": "integer" }, "totalTime": { "type": "integer" }, "bgcolor": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "export_video",
            "description": "Export the project as PNG, GIF, MP4 (ffmpeg) or WAV (mixed scene audio) and return the path.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "format": { "type": "string" }, "width": { "type": "integer" }, "height": { "type": "integer" }, "fps": { "type": "integer" }, "start_ms": { "type": "integer" }, "end_ms": { "type": "integer" }, "out": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "list_effects",
            "description": "Search the shared effects catalog.",
            "inputSchema": { "type": "object", "properties": { "query": { "type": "string" } }, "additionalProperties": false }
        },
        {
            "name": "render_frame",
            "description": "Render one frame with Skia/wgpu and save it as PNG.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "time_ms": { "type": "integer" }, "width": { "type": "integer" }, "height": { "type": "integer" }, "out": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        },
        {
            "name": "scene_timeline_sheet",
            "description": "Render a contact sheet (grid of frames across the timeline) as one PNG.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "frames": { "type": "integer" }, "columns": { "type": "integer" }, "width": { "type": "integer" }, "height": { "type": "integer" }, "out": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
        }
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(dir: &std::path::Path, base: PathBuf) -> McpServer {
        let store = ProjectStore::new(dir);
        let catalog = EffectCatalog::load_dir(&base.join("assets/effects")).ok();
        McpServer::with_renderer(store, base, catalog, HybridRenderer::new(false))
    }

    #[test]
    fn handles_initialize_and_tools_list() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base);
        let init = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {} }))
            .unwrap();
        assert_eq!(init["result"]["serverInfo"]["name"], "absentmotion-rust");
        let list = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" }))
            .unwrap();
        let names: Vec<&str> = list["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        assert!(names.contains(&"list_projects"));
        assert!(names.contains(&"render_frame"));
        assert!(server
            .handle(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
            .is_none());
    }

    #[test]
    fn creates_renders_and_lists_a_project() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base.clone());
        let created = server.handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "create_project", "arguments": { "id": "demo", "title": "Demo", "width": 160, "height": 90, "totalTime": 500 } } })).unwrap();
        assert_eq!(created["result"]["isError"], false);
        let listed = server.handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "list_projects", "arguments": {} } })).unwrap();
        let text = listed["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("\"id\": \"demo\""), "{text}");
        let out = dir.path().join("frame.png");
        let rendered = server.handle(&json!({ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "render_frame", "arguments": { "project": "demo", "time_ms": 0, "width": 160, "height": 90, "out": out.to_string_lossy() } } })).unwrap();
        assert_eq!(rendered["result"]["isError"], false, "{rendered}");
        assert!(out.is_file());
        let effects = server.handle(&json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "list_effects", "arguments": { "query": "blur" } } })).unwrap();
        assert!(effects["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("blur"));
        let set_layer = server.handle(&json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "set_layer", "arguments": { "project": "demo", "layer": 1001, "x": 80, "y": 45, "scale": 0.5, "rotation": 15, "opacity": 0.75, "label": "Moved" } } })).unwrap();
        assert_eq!(set_layer["result"]["isError"], false, "{set_layer}");
        let add_effect = server.handle(&json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "add_effect", "arguments": { "project": "demo", "layer": 1001, "effect": "blur" } } })).unwrap();
        assert_eq!(add_effect["result"]["isError"], false, "{add_effect}");
        let set_effect = server.handle(&json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "set_effect", "arguments": { "project": "demo", "layer": 1001, "effect": "blur", "property": "strength", "value": 30 } } })).unwrap();
        assert_eq!(set_effect["result"]["isError"], false, "{set_effect}");
        let project = server.store.load("demo").unwrap();
        let layer = project.layer_node(1001).unwrap();
        let sampled = am_core::Layer::new(layer, 0, project.fps() as i64);
        let loc = sampled.location();
        assert!(
            (loc[0] - 80.0).abs() < 0.01 && (loc[1] - 45.0).abs() < 0.01,
            "{loc:?}"
        );
        assert!((sampled.scale()[0] - 0.5).abs() < 0.01);
        assert!((sampled.opacity() - 0.75).abs() < 0.01);
        assert_eq!(sampled.label(), "Moved");
        assert!((sampled.effect_blur_sigma() - 3.0).abs() < 0.01);
        let deleted = server.handle(&json!({ "jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": { "name": "delete_layer", "arguments": { "project": "demo", "layer": 1001 } } })).unwrap();
        assert_eq!(deleted["result"]["isError"], false, "{deleted}");
        assert!(server
            .store
            .load("demo")
            .unwrap()
            .layer_node(1001)
            .is_none());

        let added = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": "add_shape", "arguments": { "project": "demo", "label": "Extra", "width": 20, "height": 20, "color": "#ff00ff00" } } }))
            .unwrap();
        assert_eq!(added["result"]["isError"], false, "{added}");
        let added_value: Value =
            serde_json::from_str(added["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        let layer_id = added_value["layer"].as_i64().unwrap();
        let layer = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 10, "method": "tools/call", "params": { "name": "get_layer", "arguments": { "project": "demo", "layer": layer_id } } }))
            .unwrap();
        let layer_text = layer["result"]["content"][0]["text"].as_str().unwrap();
        assert!(layer_text.contains("\"label\": \"Extra\""), "{layer_text}");
        let duplicated = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 11, "method": "tools/call", "params": { "name": "duplicate_layer", "arguments": { "project": "demo", "layer": layer_id } } }))
            .unwrap();
        assert_eq!(duplicated["result"]["isError"], false, "{duplicated}");
        let hidden = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 12, "method": "tools/call", "params": { "name": "set_layer_visible", "arguments": { "project": "demo", "layer": layer_id } } }))
            .unwrap();
        let hidden_value: Value =
            serde_json::from_str(hidden["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(hidden_value["visible"], json!(false), "{hidden}");
        let effect = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 13, "method": "tools/call", "params": { "name": "add_effect", "arguments": { "project": "demo", "layer": layer_id, "effect": "blur" } } }))
            .unwrap();
        assert_eq!(effect["result"]["isError"], false, "{effect}");
        let removed = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 14, "method": "tools/call", "params": { "name": "remove_effect", "arguments": { "project": "demo", "layer": layer_id, "effect": "blur" } } }))
            .unwrap();
        assert_eq!(removed["result"]["isError"], false, "{removed}");
        let described = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 15, "method": "tools/call", "params": { "name": "describe_effect", "arguments": { "effect": "blur" } } }))
            .unwrap();
        assert!(described["result"]["content"][0]["text"]
            .as_str()
            .unwrap()
            .contains("strength"));
        let marker = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 16, "method": "tools/call", "params": { "name": "add_marker", "arguments": { "project": "demo", "time": 250, "beat": true } } }))
            .unwrap();
        assert_eq!(marker["result"]["isError"], false, "{marker}");
        let gif_out = dir.path().join("export.gif");
        let exported = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 17, "method": "tools/call", "params": { "name": "export_video", "arguments": { "project": "demo", "format": "gif", "width": 16, "height": 16, "fps": 10, "start_ms": 0, "end_ms": 200, "out": gif_out.to_string_lossy() } } }))
            .unwrap();
        assert_eq!(exported["result"]["isError"], false, "{exported}");
        assert!(gif_out.is_file());
    }

    #[test]
    fn keyframes_split_and_undo_work() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base);
        let created = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "create_project", "arguments": { "id": "kf", "title": "KF", "width": 100, "height": 100, "totalTime": 1000 } } }))
            .unwrap();
        assert_eq!(created["result"]["isError"], false, "{created}");
        let added = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "add_shape", "arguments": { "project": "kf", "label": "Moving", "width": 20, "height": 20, "x": 10, "y": 20 } } }))
            .unwrap();
        let added_value: Value =
            serde_json::from_str(added["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        let layer_id = added_value["layer"].as_i64().unwrap();
        for (id, time, value) in [(3, 0, "10,20,0"), (4, 500, "110,20,0")] {
            let result = server
                .handle(&json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": "set_keyframe", "arguments": { "project": "kf", "layer": layer_id, "property": "location", "time": time, "value": value } } }))
                .unwrap();
            assert_eq!(result["result"]["isError"], false, "{result}");
        }
        let scene = server.store.load("kf").unwrap();
        let node = scene.layer_node(layer_id).unwrap().clone();
        let layer = am_core::Layer::new(&node, 250, scene.fps() as i64);
        let location = layer.location();
        assert!(
            (location[0] - 60.0).abs() < 1.0,
            "keyframed location: {location:?}"
        );
        let deleted = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "delete_keyframes", "arguments": { "project": "kf", "layer": layer_id, "property": "location" } } }))
            .unwrap();
        assert_eq!(deleted["result"]["isError"], false, "{deleted}");
        let scene = server.store.load("kf").unwrap();
        let node = scene.layer_node(layer_id).unwrap().clone();
        let layer = am_core::Layer::new(&node, 250, scene.fps() as i64);
        assert_eq!(layer.location(), [0.0, 0.0, 0.0]);
        let split = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "split_layer", "arguments": { "project": "kf", "layer": layer_id, "time": 250 } } }))
            .unwrap();
        assert_eq!(split["result"]["isError"], false, "{split}");
        let split_value: Value =
            serde_json::from_str(split["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        let new_id = split_value["layer"].as_i64().unwrap();
        let scene = server.store.load("kf").unwrap();
        assert!(scene.layer_node(new_id).is_some());
        let original = scene.layer_node(layer_id).unwrap();
        assert_eq!(original.get("endTime"), Some("249"));
        let second = scene.layer_node(new_id).unwrap();
        assert_eq!(second.get("startTime"), Some("250"));
        let undone = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "undo", "arguments": { "project": "kf" } } }))
            .unwrap();
        assert_eq!(undone["result"]["isError"], false, "{undone}");
        let scene = server.store.load("kf").unwrap();
        assert!(scene.layer_node(new_id).is_none());
        assert_eq!(
            scene.layer_node(layer_id).unwrap().get("endTime"),
            Some("1000")
        );

        let alight_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../testdata/alight/effects-fixture.xml");
        let imported = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": { "name": "import_alight", "arguments": { "path": "testdata/alight/effects-fixture.xml", "project": "alight-fixture" } } }))
            .unwrap();
        let _ = alight_path;
        assert_eq!(imported["result"]["isError"], false, "{imported}");
        let text = imported["result"]["content"][0]["text"].as_str().unwrap();
        assert!(text.contains("\"project\": \"alight-fixture\""), "{text}");
        let project = server.store.load("alight-fixture").unwrap();
        assert_eq!(project.node.get("am"), Some("app.absentmotion"));
        assert!(!project.layers_at(0).is_empty());
    }

    #[test]
    fn wav_export_produces_audio_file() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base);
        let _ = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "create_project", "arguments": { "id": "wavtest", "title": "WAV", "width": 100, "height": 100, "totalTime": 1000 } } }))
            .unwrap();
        let wav_out = dir.path().join("out.wav");
        let exported = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "export_video", "arguments": { "project": "wavtest", "format": "wav", "out": wav_out.to_string_lossy() } } }))
            .unwrap();
        assert_eq!(exported["result"]["isError"], false, "{exported}");
        assert!(wav_out.is_file());
        let size = std::fs::metadata(&wav_out).unwrap().len();
        assert!(
            size > 44,
            "wav file too small, should have RIFF header + data"
        );
        let bytes = std::fs::read(&wav_out).unwrap();
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[8..12], b"WAVE");
    }

    #[test]
    fn markers_keyframes_ordering_and_settings_tools_work() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base);
        let created = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "create_project", "arguments": { "id": "t1", "title": "T1", "width": 100, "height": 100, "totalTime": 1000, "fps": 30 } } }))
            .unwrap();
        assert_eq!(created["result"]["isError"], false, "{created}");

        for (id, time) in [(2, 100), (3, 500)] {
            let r = server
                .handle(&json!({ "jsonrpc": "2.0", "id": id, "method": "tools/call", "params": { "name": "add_marker", "arguments": { "project": "t1", "time": time } } }))
                .unwrap();
            assert_eq!(r["result"]["isError"], false, "{r}");
        }
        let listed = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 4, "method": "tools/call", "params": { "name": "list_markers", "arguments": { "project": "t1" } } }))
            .unwrap();
        let markers = listed["result"]["content"][0]["text"].as_str().unwrap();
        assert!(
            markers.contains("100") && markers.contains("500"),
            "{markers}"
        );
        let removed = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 5, "method": "tools/call", "params": { "name": "delete_marker", "arguments": { "project": "t1", "time": 100 } } }))
            .unwrap();
        assert_eq!(removed["result"]["isError"], false, "{removed}");
        let scene = server.store.load("t1").unwrap();
        assert_eq!(scene.markers().len(), 1);

        // Shapes for ordering
        let a = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 6, "method": "tools/call", "params": { "name": "add_shape", "arguments": { "project": "t1", "label": "A" } } }))
            .unwrap();
        let a_id: i64 =
            serde_json::from_str::<Value>(a["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap()["layer"]
                .as_i64()
                .unwrap();
        let b = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 7, "method": "tools/call", "params": { "name": "add_shape", "arguments": { "project": "t1", "label": "B" } } }))
            .unwrap();
        let b_id: i64 =
            serde_json::from_str::<Value>(b["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap()["layer"]
                .as_i64()
                .unwrap();
        let reordered = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 8, "method": "tools/call", "params": { "name": "reorder_layer", "arguments": { "project": "t1", "layer": b_id, "delta": -1 } } }))
            .unwrap();
        assert_eq!(reordered["result"]["isError"], false, "{reordered}");
        let scene = server.store.load("t1").unwrap();
        let order: Vec<i64> = scene.layers_at(0).iter().map(|l| l.id()).collect();
        let b_pos = order.iter().position(|&id| id == b_id).unwrap();
        let a_pos = order.iter().position(|&id| id == a_id).unwrap();
        assert!(b_pos < a_pos, "B should now be before A: {order:?}");

        let parented = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 9, "method": "tools/call", "params": { "name": "set_layer_parent", "arguments": { "project": "t1", "layer": a_id, "parent": b_id } } }))
            .unwrap();
        assert_eq!(parented["result"]["isError"], false, "{parented}");
        let scene = server.store.load("t1").unwrap();
        assert_eq!(
            scene.layer_node(a_id).unwrap().get("parent"),
            Some(b_id.to_string().as_str())
        );

        let kf = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 10, "method": "tools/call", "params": { "name": "set_keyframe", "arguments": { "project": "t1", "layer": a_id, "property": "location", "time": 0, "value": "10,10,0" } } }))
            .unwrap();
        assert_eq!(kf["result"]["isError"], false, "{kf}");
        let keys = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 11, "method": "tools/call", "params": { "name": "get_keyframes", "arguments": { "project": "t1", "layer": a_id } } }))
            .unwrap();
        let keys_text = keys["result"]["content"][0]["text"].as_str().unwrap();
        assert!(keys_text.contains("location"), "{keys_text}");
        assert!(keys_text.contains("10,10,0"), "{keys_text}");

        let settings = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 12, "method": "tools/call", "params": { "name": "set_project_settings", "arguments": { "project": "t1", "title": "Renamed", "fps": 60, "totalTime": 2000 } } }))
            .unwrap();
        assert_eq!(settings["result"]["isError"], false, "{settings}");
        let scene = server.store.load("t1").unwrap();
        assert_eq!(scene.title(), "Renamed");
        assert_eq!(scene.fps(), 60);
        assert_eq!(scene.total_time(), 2000);
    }

    #[test]
    fn export_alight_works() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base);
        let created = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "create_project", "arguments": { "id": "t2", "title": "Export", "width": 100, "height": 100, "totalTime": 1000 } } }))
            .unwrap();
        assert_eq!(created["result"]["isError"], false, "{created}");
        let out = dir.path().join("out.xml");
        let exported = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "export_alight", "arguments": { "project": "t2", "out": out.to_string_lossy() } } }))
            .unwrap();
        assert_eq!(exported["result"]["isError"], false, "{exported}");
        assert!(out.is_file());
        let text = std::fs::read_to_string(&out).unwrap();
        assert!(text.contains("com.alightcreative.motion"), "{text}");
        assert!(text.contains("amplatform=\"android\""), "{text}");
        assert!(text.contains("amver=\"1028425\""), "{text}");
    }

    #[test]
    fn timeline_sheet_writes_a_contact_sheet_png() {
        let dir = tempfile::tempdir().unwrap();
        let base = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
        let server = server(dir.path(), base);
        let created = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "create_project", "arguments": { "id": "sheet", "title": "Sheet", "width": 80, "height": 60, "totalTime": 1000 } } }))
            .unwrap();
        assert_eq!(created["result"]["isError"], false, "{created}");
        let out = dir.path().join("sheet.png");
        let sheet = server
            .handle(&json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "scene_timeline_sheet", "arguments": { "project": "sheet", "frames": 4, "columns": 2, "width": 40, "height": 30, "out": out.to_string_lossy() } } }))
            .unwrap();
        assert_eq!(sheet["result"]["isError"], false, "{sheet}");
        assert!(out.is_file());
        let value: Value =
            serde_json::from_str(sheet["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
        assert_eq!(value["width"], 80);
        assert_eq!(value["height"], 60);
        assert_eq!(value["frames"], 4);
        assert_eq!(value["times"].as_array().unwrap().len(), 4);
    }
}
