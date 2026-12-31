use am_core::{parse_color, EffectCatalog, ProjectStore, Scene};
use am_render::HybridRenderer;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::PathBuf;

pub struct McpServer {
    store: ProjectStore,
    base_dir: PathBuf,
    catalog: Option<EffectCatalog>,
    renderer: HybridRenderer,
}

impl McpServer {
    pub fn new(store: ProjectStore, base_dir: PathBuf, catalog: Option<EffectCatalog>) -> Self {
        Self {
            store,
            base_dir,
            catalog,
            renderer: HybridRenderer::new(true),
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
            "name": "list_effects",
            "description": "Search the shared effects catalog.",
            "inputSchema": { "type": "object", "properties": { "query": { "type": "string" } }, "additionalProperties": false }
        },
        {
            "name": "render_frame",
            "description": "Render one frame with Skia/wgpu and save it as PNG.",
            "inputSchema": { "type": "object", "properties": { "project": { "type": "string" }, "time_ms": { "type": "integer" }, "width": { "type": "integer" }, "height": { "type": "integer" }, "out": { "type": "string" } }, "required": ["project"], "additionalProperties": false }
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
    }
}
