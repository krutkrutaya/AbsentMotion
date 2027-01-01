use crate::color::{format_color, lerp_color, parse_color};
use crate::easing::Easing;
use crate::xml::XmlNode;
use serde_json::{json, Value};

pub const LAYER_TAGS: [&str; 9] = [
    "shape",
    "text",
    "drawing",
    "embedScene",
    "camera",
    "audio",
    "nullobj",
    "model",
    "light",
];

#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub t: f32,
    pub v: String,
    pub e: Option<String>,
}

pub fn keyframes_of(node: &XmlNode) -> Vec<Keyframe> {
    node.children_named("kf")
        .filter_map(|n| {
            let t = n.get("t")?.parse::<f32>().ok()?;
            Some(Keyframe {
                t,
                v: n.get("v").unwrap_or("").to_string(),
                e: n.get("e").map(str::to_string),
            })
        })
        .collect()
}

fn loop_time(t: f32, start: f32, end: f32, mode: Option<&str>, pause: f32) -> f32 {
    let mode = match mode {
        Some("repeat") => 1,
        Some("pingpong") => 2,
        _ => return t,
    };
    let span = end - start;
    if span <= 1e-6 || t < start {
        return t;
    }
    let pause = pause.clamp(0.0, 0.95);
    let cycle = if mode == 2 {
        2.0 * span + pause
    } else {
        span + pause
    };
    let phase = (t - start) % cycle;
    if phase < span {
        start + phase
    } else if mode == 1 || phase < span + pause {
        end
    } else if phase < 2.0 * span + pause {
        start + (2.0 * span + pause - phase)
    } else {
        start
    }
}

pub fn value_at(node: &XmlNode, time: f32) -> Option<String> {
    let keys = keyframes_of(node);
    if keys.is_empty() {
        return node.get("value").map(str::to_string);
    }
    if !time.is_finite() {
        let key = if time > 0.0 {
            keys.last().unwrap()
        } else {
            keys.first().unwrap()
        };
        return Some(key.v.clone());
    }
    let first = keys.first().unwrap().t;
    let last = keys.last().unwrap().t;
    let pause = node
        .get("loopPause")
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.0);
    let t = loop_time(time, first, last, node.get("loop"), pause);
    if !t.is_finite() || t <= first {
        return Some(keys.first().unwrap().v.clone());
    }
    if t >= last {
        return Some(keys.last().unwrap().v.clone());
    }
    let next = keys.iter().position(|k| k.t > t).unwrap_or(keys.len() - 1);
    if next == 0 {
        return Some(keys.last().unwrap().v.clone());
    }
    let a = &keys[next - 1];
    let b = &keys[next];
    if b.t <= a.t {
        return Some(b.v.clone());
    }
    let u = (t - a.t) / (b.t - a.t);
    if b.e.as_deref() == Some("hold") {
        return Some(a.v.clone());
    }
    let factor = match b.e.as_deref() {
        None | Some("") => u,
        Some(text) => Easing::parse(Some(text)).at(u),
    };
    Some(blend_values(&a.v, &b.v, factor))
}

pub fn parse_floats(text: Option<&str>, defaults: &[f32]) -> Vec<f32> {
    let Some(text) = text else {
        return defaults.to_vec();
    };
    let values: Vec<f32> = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .filter_map(|part| part.parse::<f32>().ok())
        .collect();
    if values.is_empty() {
        defaults.to_vec()
    } else {
        values
    }
}

pub fn format_floats(values: &[f32]) -> String {
    values
        .iter()
        .map(|v| {
            if v.is_finite() {
                format!("{v:.6}")
            } else {
                "0.000000".to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn parse_vector(text: &str) -> Option<Vec<f32>> {
    let parts: Vec<&str> = text
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if parts.is_empty() {
        return None;
    }
    parts.iter().map(|p| p.parse::<f32>().ok()).collect()
}

pub fn blend_values(a: &str, b: &str, factor: f32) -> String {
    if let (Some(ca), Some(cb)) = (parse_color(a), parse_color(b)) {
        return format_color(lerp_color(ca, cb, factor));
    }
    if let (Some(av), Some(bv)) = (parse_vector(a), parse_vector(b)) {
        if av.len() == bv.len() {
            let mixed: Vec<f32> = av
                .iter()
                .zip(bv.iter())
                .map(|(x, y)| x + (y - x) * factor)
                .collect();
            return format_floats(&mixed);
        }
    }
    if factor < 0.5 {
        a.to_string()
    } else {
        b.to_string()
    }
}

fn frame_of_ms(time_ms: i64, fps: i64) -> i64 {
    ((time_ms + 1) * fps + 999) / 1000 - 1
}

#[derive(Clone, Debug)]
pub struct Layer {
    pub node: XmlNode,
    pub t: f32,
    pub start_time: i32,
    pub end_time: i32,
    pub frame: i64,
    pub fps: i64,
}

impl Layer {
    pub fn new(node: &XmlNode, time_ms: i32, fps: i64) -> Self {
        let start = node
            .get("startTime")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        let end = node
            .get("endTime")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0)
            .max(start);
        let length = (end - start).max(1) as f32;
        let frame = frame_of_ms(time_ms as i64, fps.max(1));
        let t = (time_ms - start) as f32 / length;
        Self {
            node: node.clone(),
            t,
            start_time: start,
            end_time: end,
            frame,
            fps: fps.max(1),
        }
    }

    pub fn id(&self) -> i64 {
        self.node
            .get("id")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }

    pub fn kind(&self) -> &str {
        &self.node.name
    }

    pub fn label(&self) -> String {
        if let Some(label) = self.node.get("label") {
            if !label.is_empty() {
                return label.to_string();
            }
        }
        if self.node.name == "text" {
            return self.prop_text("text").unwrap_or_default();
        }
        format!("{} {}", self.node.name, self.id())
    }

    pub fn start_time(&self) -> i32 {
        self.start_time
    }

    pub fn end_time(&self) -> i32 {
        self.end_time
    }

    pub fn hidden(&self) -> bool {
        self.node.get("hidden") == Some("true")
    }

    pub fn active_at(&self, time_ms: i32) -> bool {
        !self.hidden() && time_ms >= self.start_time && time_ms <= self.end_time
    }

    pub fn fill_type(&self) -> &str {
        self.node.get("fillType").unwrap_or("none")
    }

    pub fn fill_color(&self) -> u32 {
        self.node
            .child("fillColor")
            .and_then(|n| value_at(n, self.t))
            .or_else(|| self.prop_text("fillColor"))
            .and_then(|v| parse_color(&v))
            .unwrap_or(0xffffffff)
    }

    pub fn transform_raw(&self, name: &str) -> Option<String> {
        let node = self.node.child("transform")?.child(name)?;
        value_at(node, self.t)
    }

    pub fn transform(&self, name: &str, defaults: &[f32]) -> Vec<f32> {
        parse_floats(self.transform_raw(name).as_deref(), defaults)
    }

    pub fn location(&self) -> [f32; 3] {
        let v = self.transform("location", &[0.0, 0.0, 0.0]);
        [
            v.first().copied().unwrap_or(0.0),
            v.get(1).copied().unwrap_or(0.0),
            v.get(2).copied().unwrap_or(0.0),
        ]
    }

    pub fn pivot(&self) -> [f32; 2] {
        let v = self.transform("pivot", &[0.0, 0.0]);
        [
            v.first().copied().unwrap_or(0.0),
            v.get(1).copied().unwrap_or(0.0),
        ]
    }

    pub fn scale(&self) -> [f32; 2] {
        let v = self.transform("scale", &[1.0, 1.0]);
        [
            v.first().copied().unwrap_or(1.0),
            v.get(1).copied().unwrap_or(1.0),
        ]
    }

    pub fn rotation(&self) -> f32 {
        -self
            .transform("rotation", &[0.0])
            .first()
            .copied()
            .unwrap_or(0.0)
    }

    pub fn skew(&self) -> [f32; 2] {
        let v = self.transform("skew", &[0.0, 0.0]);
        [
            v.first().copied().unwrap_or(0.0).to_degrees(),
            v.get(1).copied().unwrap_or(0.0).to_degrees(),
        ]
    }

    pub fn opacity(&self) -> f32 {
        self.transform("opacity", &[1.0])
            .first()
            .copied()
            .unwrap_or(1.0)
            .clamp(0.0, 1.0)
    }

    pub fn prop_text(&self, name: &str) -> Option<String> {
        let property = self
            .node
            .children_named("property")
            .find(|p| p.get("name") == Some(name))?;
        value_at(property, self.t)
    }

    pub fn prop(&self, name: &str) -> Option<Vec<f32>> {
        self.prop_text(name)
            .map(|text| parse_floats(Some(&text), &[]))
    }

    pub fn size(&self) -> [f32; 2] {
        let values = self.prop("size").unwrap_or_default();
        [
            values.first().copied().unwrap_or(100.0),
            values.get(1).copied().unwrap_or(100.0),
        ]
    }

    pub fn shape(&self) -> &str {
        self.node.get("s").unwrap_or("").trim_start_matches('.')
    }

    pub fn fill_image(&self) -> Option<&str> {
        self.node
            .get("fillImage")
            .or_else(|| self.node.get("fillVideo"))
    }

    pub fn media_fill_mode(&self) -> &str {
        self.node.get("mediaFillMode").unwrap_or("fill")
    }

    pub fn effects(&self) -> Vec<&XmlNode> {
        self.node.children_named("effect").collect()
    }

    pub fn parent_id(&self) -> Option<i64> {
        self.node.get("parent").and_then(|v| v.parse().ok())
    }

    pub fn is_clipping_mask(&self) -> bool {
        self.node.get("clippingMask") == Some("true")
    }

    pub fn nested_node(&self) -> Option<&XmlNode> {
        if self.node.name == "embedScene" {
            self.node.child("scene")
        } else {
            None
        }
    }

    pub fn nested_scene(&self) -> Option<Scene> {
        self.nested_node().map(|node| Scene { node: node.clone() })
    }

    pub fn effect_prop_text(&self, effect: &XmlNode, name: &str) -> Option<String> {
        let property = effect
            .children_named("property")
            .find(|p| p.get("name") == Some(name))?;
        value_at(property, self.t)
    }

    pub fn effect_prop(&self, effect: &XmlNode, name: &str, default: f32) -> f32 {
        self.effect_prop_text(effect, name)
            .and_then(|v| parse_floats(Some(&v), &[default]).first().copied())
            .unwrap_or(default)
    }

    pub fn effect_blur_sigma(&self) -> f32 {
        let mut sigma: f32 = 0.0;
        for effect in self.effects() {
            let id = effect.get("id").unwrap_or("");
            if id == "absent.blur" || id == "blur" || id == "absent.boxblur" {
                let strength = self.effect_prop(effect, "strength", 10.0);
                let radius = self.effect_prop(effect, "radius", strength);
                sigma = sigma.max((strength.max(radius) / 10.0).clamp(0.0, 64.0));
            } else if id == "absent.softglow" || id == "absent.glow" || id == "absent.shadow" {
                let blur = self.effect_prop(effect, "blur", 0.0);
                sigma = sigma.max((blur / 10.0).clamp(0.0, 64.0));
            }
        }
        sigma
    }
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub node: XmlNode,
}

impl Scene {
    pub fn new(
        title: &str,
        width: u32,
        height: u32,
        fps: u32,
        total_time: u32,
        bg_color: u32,
    ) -> Self {
        let node = XmlNode::new("scene").with_attrs([
            ("title", title.to_string()),
            ("width", width.to_string()),
            ("height", height.to_string()),
            ("exportWidth", width.to_string()),
            ("exportHeight", height.to_string()),
            ("precompose", "dynamicResolution".to_string()),
            ("bgcolor", format_color(bg_color)),
            ("totalTime", total_time.to_string()),
            ("fps", fps.to_string()),
            ("am", "app.absentmotion".to_string()),
            ("amplatform", "rust".to_string()),
            ("retime", "freeze".to_string()),
            ("retimeAdaptFPS", "false".to_string()),
        ]);
        Self { node }
    }

    pub fn parse(xml: &str) -> Result<Self, String> {
        let node = XmlNode::parse(xml)?;
        if node.name != "scene" {
            return Err(format!("expected <scene>, found <{}>", node.name));
        }
        Ok(Self { node })
    }

    pub fn to_xml(&self) -> String {
        self.node.to_xml()
    }

    pub fn title(&self) -> String {
        self.node.get("title").unwrap_or("").to_string()
    }

    pub fn width(&self) -> u32 {
        self.node
            .get("width")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1080)
    }

    pub fn height(&self) -> u32 {
        self.node
            .get("height")
            .and_then(|v| v.parse().ok())
            .unwrap_or(1080)
    }

    pub fn fps(&self) -> u32 {
        self.node
            .get("fps")
            .and_then(|v| v.parse::<u32>().ok())
            .filter(|v| *v > 0)
            .unwrap_or(30)
    }

    pub fn total_time(&self) -> u32 {
        self.node
            .get("totalTime")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0)
    }

    pub fn bg_color(&self) -> u32 {
        self.node.get("bgcolor").and_then(parse_color).unwrap_or(0)
    }

    pub fn frame_start(&self, frame: i64) -> i32 {
        (frame * 1000 / self.fps() as i64) as i32
    }

    pub fn frame_at(&self, time_ms: i32) -> i64 {
        frame_of_ms(time_ms as i64, self.fps() as i64)
    }

    pub fn layer_nodes(&self) -> Vec<&XmlNode> {
        self.node
            .children
            .iter()
            .filter(|c| LAYER_TAGS.contains(&c.name.as_str()))
            .collect()
    }

    pub fn layer_nodes_mut(&mut self) -> impl Iterator<Item = &mut XmlNode> {
        self.node
            .children
            .iter_mut()
            .filter(|c| LAYER_TAGS.contains(&c.name.as_str()))
    }

    pub fn layers_at(&self, time_ms: i32) -> Vec<Layer> {
        let fps = self.fps() as i64;
        self.layer_nodes()
            .into_iter()
            .map(|n| Layer::new(n, time_ms, fps))
            .collect()
    }

    pub fn layer_node(&self, id: i64) -> Option<&XmlNode> {
        self.layer_nodes()
            .into_iter()
            .find(|n| n.get("id").and_then(|v| v.parse::<i64>().ok()) == Some(id))
    }

    pub fn layer_node_mut(&mut self, id: i64) -> Option<&mut XmlNode> {
        self.layer_nodes_mut()
            .find(|n| n.get("id").and_then(|v| v.parse::<i64>().ok()) == Some(id))
    }

    pub fn next_id(&self) -> i64 {
        let max = self
            .node
            .children
            .iter()
            .filter_map(|c| c.get("id").and_then(|v| v.parse::<i64>().ok()))
            .max()
            .unwrap_or(1000);
        max + 1
    }

    pub fn add_shape(
        &mut self,
        label: &str,
        size: [f32; 2],
        location: [f32; 3],
        color: u32,
    ) -> i64 {
        let id = self.next_id();
        let start = 0;
        let end = self.total_time().max(1000) as i32;
        let node = XmlNode::new("shape")
            .with_attrs([
                ("id", id.to_string()),
                ("label", label.to_string()),
                ("startTime", start.to_string()),
                ("endTime", end.to_string()),
                ("fillType", "color".to_string()),
                ("mediaFillMode", "fill".to_string()),
                ("s", ".rect".to_string()),
            ])
            .with_child(
                "transform",
                Some(XmlNode::new("transform").with_child(
                    "location",
                    Some(XmlNode::new("location").with_attr("value", &format_floats(&location))),
                )),
            )
            .with_child(
                "fillColor",
                Some(XmlNode::new("fillColor").with_attr("value", &format_color(color))),
            )
            .with_child(
                "property",
                Some(XmlNode::new("property").with_attrs([
                    ("name", "size".to_string()),
                    ("type", "vec2".to_string()),
                    ("value", format_floats(&size)),
                ])),
            );
        self.node.children.push(node);
        id
    }

    pub fn remove_layer(&mut self, id: i64) -> bool {
        let before = self.node.children.len();
        self.node.children.retain(|c| {
            !(LAYER_TAGS.contains(&c.name.as_str())
                && c.get("id").and_then(|v| v.parse::<i64>().ok()) == Some(id))
        });
        self.node.children.len() != before
    }

    pub fn set_layer_hidden(&mut self, id: i64, hidden: bool) -> bool {
        if let Some(node) = self.layer_node_mut(id) {
            let updated = node.with("hidden", if hidden { Some("true") } else { None });
            *node = updated;
            true
        } else {
            false
        }
    }

    pub fn with_title(&self, title: &str) -> Self {
        Self {
            node: self.node.with("title", Some(title)),
        }
    }

    pub fn set_layer_transform(&mut self, id: i64, name: &str, value: &str) -> bool {
        let Some(node) = self.layer_node_mut(id) else {
            return false;
        };
        let transform = node
            .child("transform")
            .cloned()
            .unwrap_or_else(|| XmlNode::new("transform"));
        let child = XmlNode::new(name).with_attr("value", value);
        let transform = transform.with_child(name, Some(child));
        *node = node.with_child("transform", Some(transform));
        true
    }

    pub fn set_layer_property(&mut self, id: i64, name: &str, kind: &str, value: &str) -> bool {
        let Some(node) = self.layer_node_mut(id) else {
            return false;
        };
        let property =
            XmlNode::new("property").with_attrs([("name", name), ("type", kind), ("value", value)]);
        let mut next = node.clone();
        if let Some(index) = next
            .children
            .iter()
            .position(|c| c.name == "property" && c.get("name") == Some(name))
        {
            next.children[index] = property;
        } else {
            next.children.push(property);
        }
        *node = next;
        true
    }

    pub fn set_layer_attr(&mut self, id: i64, key: &str, value: Option<&str>) -> bool {
        let Some(node) = self.layer_node_mut(id) else {
            return false;
        };
        let next = node.with(key, value);
        *node = next;
        true
    }

    pub fn add_effect(&mut self, id: i64, effect_id: &str) -> bool {
        let Some(node) = self.layer_node_mut(id) else {
            return false;
        };
        if node
            .children
            .iter()
            .any(|c| c.name == "effect" && c.get("id") == Some(effect_id))
        {
            return true;
        }
        node.children.push(
            XmlNode::new("effect").with_attrs([("id", effect_id), ("locallyApplied", "true")]),
        );
        true
    }

    pub fn set_effect_property(
        &mut self,
        layer_id: i64,
        effect_id: &str,
        name: &str,
        value: &str,
    ) -> bool {
        let Some(node) = self.layer_node_mut(layer_id) else {
            return false;
        };
        let Some(effect) = node
            .children
            .iter_mut()
            .find(|c| c.name == "effect" && c.get("id") == Some(effect_id))
        else {
            return false;
        };
        let property = XmlNode::new("property").with_attrs([("name", name), ("value", value)]);
        if let Some(index) = effect
            .children
            .iter()
            .position(|c| c.name == "property" && c.get("name") == Some(name))
        {
            effect.children[index] = property;
        } else {
            effect.children.push(property);
        }
        true
    }

    pub fn remove_effect(&mut self, layer_id: i64, effect_id: &str) -> bool {
        let Some(node) = self.layer_node_mut(layer_id) else {
            return false;
        };
        let before = node.children.len();
        node.children
            .retain(|c| !(c.name == "effect" && c.get("id") == Some(effect_id)));
        node.children.len() != before
    }

    pub fn duplicate_layer(&mut self, id: i64) -> Option<i64> {
        let index = self.node.children.iter().position(|c| {
            LAYER_TAGS.contains(&c.name.as_str())
                && c.get("id").and_then(|v| v.parse::<i64>().ok()) == Some(id)
        })?;
        let new_id = self.next_id();
        let mut clone = self.node.children[index].clone();
        clone = clone.with("id", Some(&new_id.to_string()));
        self.node.children.insert(index + 1, clone);
        Some(new_id)
    }

    pub fn add_marker(&mut self, time_ms: i32, beat: bool) -> bool {
        let mut attrs = vec![("t".to_string(), time_ms.max(0).to_string())];
        if beat {
            attrs.push(("beat".to_string(), "1".to_string()));
        }
        self.node
            .children
            .push(XmlNode::new("bookmark").with_attrs(attrs));
        true
    }

    pub fn markers(&self) -> Vec<Value> {
        self.node
            .children
            .iter()
            .filter(|c| c.name == "bookmark")
            .map(|c| {
                json!({
                    "time": c.get("t").and_then(|v| v.parse::<i32>().ok()).unwrap_or(0),
                    "beat": c.get("beat") == Some("1"),
                })
            })
            .collect()
    }

    pub fn remove_marker(&mut self, time_ms: i32) -> usize {
        let before = self.node.children.len();
        self.node.children.retain(|c| {
            !(c.name == "bookmark"
                && c.get("t").and_then(|v| v.parse::<i32>().ok()) == Some(time_ms))
        });
        before - self.node.children.len()
    }

    pub fn reorder_layer(&mut self, layer_id: i64, delta: i32) -> bool {
        let layer_positions: Vec<usize> = self
            .node
            .children
            .iter()
            .enumerate()
            .filter(|(_, c)| LAYER_TAGS.contains(&c.name.as_str()))
            .map(|(i, _)| i)
            .collect();
        let Some(pos_index) = layer_positions.iter().position(|&i| {
            self.node.children[i]
                .get("id")
                .and_then(|v| v.parse::<i64>().ok())
                == Some(layer_id)
        }) else {
            return false;
        };
        let target_index = pos_index as i32 + delta;
        if target_index < 0 || target_index as usize >= layer_positions.len() {
            return false;
        }
        let a = layer_positions[pos_index];
        let b = layer_positions[target_index as usize];
        self.node.children.swap(a, b);
        true
    }

    pub fn layer_keyframes(&self, layer_id: i64, target: Option<&str>) -> Option<Value> {
        let node = self.layer_node(layer_id)?;
        let mut out = serde_json::Map::new();
        let mut collect = |name: String, kf_node: &XmlNode| {
            let keys: Vec<Value> = keyframes_of(kf_node)
                .into_iter()
                .map(|k| {
                    json!({
                        "t": k.t,
                        "v": k.v,
                        "e": k.e,
                    })
                })
                .collect();
            if !keys.is_empty() {
                out.insert(name, json!(keys));
            }
        };
        if let Some(transform) = node.child("transform") {
            for child in &transform.children {
                if let Some(target) = target {
                    if child.name != target {
                        continue;
                    }
                }
                collect(child.name.clone(), child);
            }
        }
        for prop in node.children_named("property") {
            let name = prop.get("name").unwrap_or("").to_string();
            if let Some(target) = target {
                if name != target {
                    continue;
                }
            }
            collect(name, prop);
        }
        Some(Value::Object(out))
    }

    pub fn set_project_settings(
        &mut self,
        title: Option<&str>,
        width: Option<u32>,
        height: Option<u32>,
        fps: Option<u32>,
        total_time: Option<u32>,
        bgcolor: Option<&str>,
    ) -> bool {
        if let Some(title) = title {
            let node = self.node.clone().with("title", Some(title));
            self.node = node;
        }
        if let Some(width) = width {
            let node = self.node.clone().with("width", Some(&width.to_string()));
            self.node = node;
            let node = self
                .node
                .clone()
                .with("exportWidth", Some(&width.to_string()));
            self.node = node;
        }
        if let Some(height) = height {
            let node = self.node.clone().with("height", Some(&height.to_string()));
            self.node = node;
            let node = self
                .node
                .clone()
                .with("exportHeight", Some(&height.to_string()));
            self.node = node;
        }
        if let Some(fps) = fps {
            let node = self.node.clone().with("fps", Some(&fps.to_string()));
            self.node = node;
        }
        if let Some(total_time) = total_time {
            let node = self
                .node
                .clone()
                .with("totalTime", Some(&total_time.to_string()));
            self.node = node;
        }
        if let Some(bgcolor) = bgcolor {
            let node = self.node.clone().with("bgcolor", Some(bgcolor));
            self.node = node;
        }
        true
    }

    pub fn set_keyframe(&mut self, layer_id: i64, target: &str, time_ms: i32, value: &str) -> bool {
        let Some(node) = self.layer_node(layer_id).cloned() else {
            return false;
        };
        let start = node
            .get("startTime")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0);
        let end = node
            .get("endTime")
            .and_then(|v| v.parse::<f32>().ok())
            .unwrap_or(0.0)
            .max(start);
        let length = (end - start).max(1.0);
        let t = (time_ms as f32 - start) / length;
        let transform_names = [
            "location", "pivot", "scale", "rotation", "skew", "tilt", "opacity",
        ];
        let is_transform = transform_names.contains(&target);
        let (mut parent, mut child) = if is_transform {
            let transform = node
                .child("transform")
                .cloned()
                .unwrap_or_else(|| XmlNode::new("transform"));
            let child = transform
                .child(target)
                .cloned()
                .unwrap_or_else(|| XmlNode::new(target));
            (transform, child)
        } else {
            let property = node
                .children_named("property")
                .find(|p| p.get("name") == Some(target))
                .cloned()
                .unwrap_or_else(|| {
                    let kind = if value.starts_with('#') {
                        "color"
                    } else if value.contains(',') {
                        if value.matches(',').count() >= 2 {
                            "vec3"
                        } else {
                            "vec2"
                        }
                    } else {
                        "float"
                    };
                    XmlNode::new("property").with_attrs([("name", target), ("type", kind)])
                });
            (property.clone(), property)
        };
        let mut keys: Vec<XmlNode> = child.children_named("kf").cloned().collect();
        keys.retain(|key| {
            key.get("t")
                .and_then(|v| v.parse::<f32>().ok())
                .map(|old| (old - t).abs() > 1e-4)
                .unwrap_or(true)
        });
        keys.push(
            XmlNode::new("kf").with_attrs([("t", format!("{t:.6}")), ("v", value.to_string())]),
        );
        keys.sort_by(|a, b| {
            let ta = a
                .get("t")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0);
            let tb = b
                .get("t")
                .and_then(|v| v.parse::<f32>().ok())
                .unwrap_or(0.0);
            ta.partial_cmp(&tb).unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut children: Vec<XmlNode> = child
            .children
            .iter()
            .filter(|c| c.name != "kf")
            .cloned()
            .collect();
        children.extend(keys);
        child = child.with("value", None);
        child.children = children;
        let mut updated = node;
        if is_transform {
            parent = parent.with_child(target, Some(child));
            updated = updated.with_child("transform", Some(parent));
        } else {
            let property_index = updated
                .children
                .iter()
                .position(|c| c.name == "property" && c.get("name") == Some(target));
            match property_index {
                Some(index) => updated.children[index] = child,
                None => updated.children.push(child),
            }
        }
        if let Some(slot) = self.layer_node_mut(layer_id) {
            *slot = updated;
            true
        } else {
            false
        }
    }

    pub fn delete_keyframes(&mut self, layer_id: i64, target: Option<&str>) -> bool {
        fn strip(node: &mut XmlNode) {
            let before = node.children.len();
            node.children.retain(|c| c.name != "kf");
            if node.children.len() != before {
                node.text.clear();
            }
            for child in &mut node.children {
                strip(child);
            }
        }
        let Some(node) = self.layer_node(layer_id).cloned() else {
            return false;
        };
        let mut updated = node;
        let mut changed = false;
        if let Some(target) = target {
            if let Some(transform) = updated.child("transform").cloned() {
                let mut transform = transform;
                if let Some(element) = transform.child(target).cloned() {
                    let mut element = element;
                    let before = element.children.len();
                    element.children.retain(|c| c.name != "kf");
                    changed = element.children.len() != before;
                    transform = transform.with_child(target, Some(element));
                    updated = updated.with_child("transform", Some(transform));
                }
            }
            if !changed {
                let index = updated
                    .children
                    .iter()
                    .position(|c| c.name == "property" && c.get("name") == Some(target));
                if let Some(index) = index {
                    let before = updated.children[index].children.len();
                    updated.children[index].children.retain(|c| c.name != "kf");
                    changed = updated.children[index].children.len() != before;
                }
            }
        } else {
            strip(&mut updated);
            changed = !self
                .layer_node(layer_id)
                .map(|old| old == &updated)
                .unwrap_or(false);
        }
        if !changed {
            return false;
        }
        if let Some(slot) = self.layer_node_mut(layer_id) {
            *slot = updated;
            true
        } else {
            false
        }
    }

    pub fn split_layer(&mut self, layer_id: i64, time_ms: i32) -> Option<i64> {
        let index = self.node.children.iter().position(|c| {
            LAYER_TAGS.contains(&c.name.as_str())
                && c.get("id").and_then(|v| v.parse::<i64>().ok()) == Some(layer_id)
        })?;
        let node = self.node.children[index].clone();
        let start = node
            .get("startTime")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(0);
        let end = node
            .get("endTime")
            .and_then(|v| v.parse::<i32>().ok())
            .unwrap_or(start);
        if time_ms <= start || time_ms >= end {
            return None;
        }
        let new_id = self.next_id();
        let first = node.with("endTime", Some(&(time_ms - 1).to_string()));
        let second = node
            .with("id", Some(&new_id.to_string()))
            .with("startTime", Some(&time_ms.to_string()));
        self.node.children[index] = first;
        self.node.children.insert(index + 1, second);
        Some(new_id)
    }

    pub fn summary(&self) -> Value {
        let layers: Vec<Value> = self
            .layers_at(0)
            .iter()
            .map(|layer| {
                json!({
                    "id": layer.id(),
                    "kind": layer.kind(),
                    "label": layer.label(),
                    "startTime": layer.start_time(),
                    "endTime": layer.end_time(),
                    "hidden": layer.hidden(),
                })
            })
            .collect();
        json!({
            "title": self.title(),
            "width": self.width(),
            "height": self.height(),
            "fps": self.fps(),
            "totalTime": self.total_time(),
            "layers": layers,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r##"<?xml version='1.0' encoding='UTF-8' ?>
<scene title="Test" width="640" height="360" bgcolor="#ff101820" totalTime="1000" fps="30">
  <shape id="1" label="Box" startTime="0" endTime="1000" fillType="color" s=".rect">
    <transform>
      <location>
        <kf t="0" v="100,100,0" />
        <kf t="1" v="300,100,0" e="linear" />
      </location>
      <opacity value="0.5" />
    </transform>
    <fillColor value="#ffff0000" />
    <property name="size" type="vec2" value="80,60" />
    <effect id="absent.blur"><property name="strength" value="20" /></effect>
  </shape>
</scene>
"##;

    #[test]
    fn parses_scene_and_samples_keyframes() {
        let scene = Scene::parse(SAMPLE).unwrap();
        assert_eq!(scene.title(), "Test");
        assert_eq!(scene.width(), 640);
        assert_eq!(scene.fps(), 30);
        assert_eq!(scene.bg_color(), 0xff101820);
        let layers = scene.layers_at(500);
        assert_eq!(layers.len(), 1);
        let layer = &layers[0];
        assert_eq!(layer.id(), 1);
        assert_eq!(layer.label(), "Box");
        let loc = layer.location();
        assert!((loc[0] - 200.0).abs() < 1.0);
        assert!((loc[1] - 100.0).abs() < 0.01);
        assert!((layer.opacity() - 0.5).abs() < 0.01);
        assert_eq!(layer.fill_color(), 0xffff0000);
        assert_eq!(layer.size(), [80.0, 60.0]);
        assert!(layer.effect_blur_sigma() > 0.0);
    }

    #[test]
    fn adds_and_removes_layers_and_round_trips_xml() {
        let mut scene = Scene::new("New", 320, 180, 30, 500, 0xff000000);
        let id = scene.add_shape("Red", [100.0, 50.0], [160.0, 90.0, 0.0], 0xffff0000);
        assert_eq!(scene.layers_at(0).len(), 1);
        let xml = scene.to_xml();
        let parsed = Scene::parse(&xml).unwrap();
        assert_eq!(parsed.summary()["layers"][0]["id"], id);
        assert!(scene.set_layer_hidden(id, true));
        assert!(scene.layers_at(0)[0].hidden());
        assert!(scene.remove_layer(id));
        assert!(scene.layers_at(0).is_empty());
    }

    #[test]
    fn blends_vectors_and_colors_linearly() {
        assert_eq!(
            blend_values("0,0,0", "10,20,30", 0.5),
            "5.000000,10.000000,15.000000"
        );
        assert_eq!(blend_values("#ff000000", "#ffffffff", 0.5), "#ff808080");
    }

    #[test]
    fn markers_can_be_added_listed_and_removed() {
        let mut scene = Scene::new("Markers", 100, 100, 30, 1000, 0xff000000);
        assert!(scene.markers().is_empty());
        scene.add_marker(100, false);
        scene.add_marker(500, true);
        let markers = scene.markers();
        assert_eq!(markers.len(), 2);
        assert_eq!(markers[0]["time"], 100);
        assert_eq!(markers[0]["beat"], false);
        assert_eq!(markers[1]["time"], 500);
        assert_eq!(markers[1]["beat"], true);
        assert_eq!(scene.remove_marker(100), 1);
        assert_eq!(scene.markers().len(), 1);
        assert_eq!(scene.remove_marker(999), 0);
    }

    #[test]
    fn reorders_layers_within_the_stack() {
        let mut scene = Scene::new("Order", 100, 100, 30, 1000, 0xff000000);
        let a = scene.add_shape("A", [10.0, 10.0], [50.0, 50.0, 0.0], 0xffff0000);
        let b = scene.add_shape("B", [10.0, 10.0], [60.0, 60.0, 0.0], 0xff00ff00);
        let c = scene.add_shape("C", [10.0, 10.0], [70.0, 70.0, 0.0], 0xff0000ff);
        assert_eq!(
            scene
                .layers_at(0)
                .iter()
                .map(|l| l.id())
                .collect::<Vec<_>>(),
            vec![a, b, c]
        );
        assert!(scene.reorder_layer(c, -1));
        assert_eq!(
            scene
                .layers_at(0)
                .iter()
                .map(|l| l.id())
                .collect::<Vec<_>>(),
            vec![a, c, b]
        );
        assert!(scene.reorder_layer(a, 1));
        assert_eq!(
            scene
                .layers_at(0)
                .iter()
                .map(|l| l.id())
                .collect::<Vec<_>>(),
            vec![c, a, b]
        );
        assert!(!scene.reorder_layer(c, -1), "cannot move past the top");
        assert!(!scene.reorder_layer(b, 1), "cannot move past the bottom");
    }

    #[test]
    fn layer_keyframes_reports_transform_and_property_keys() {
        let scene = Scene::parse(SAMPLE).unwrap();
        let keys = scene.layer_keyframes(1, None).unwrap();
        assert!(keys["location"].is_array(), "{keys}");
        assert_eq!(keys["location"][0]["t"], 0.0);
        assert_eq!(keys["location"][1]["v"], "300,100,0");
        let only_location = scene.layer_keyframes(1, Some("location")).unwrap();
        assert!(only_location["location"].is_array());
        assert!(only_location.get("opacity").is_none());
        assert!(scene.layer_keyframes(999, None).is_none());
    }

    #[test]
    fn project_settings_update_layout_attrs() {
        let mut scene = Scene::new("Old", 100, 100, 30, 1000, 0xff000000);
        assert!(scene.set_project_settings(
            Some("New"),
            Some(640),
            Some(480),
            Some(60),
            Some(2000),
            Some("#ff112233")
        ));
        assert_eq!(scene.title(), "New");
        assert_eq!(scene.width(), 640);
        assert_eq!(scene.height(), 480);
        assert_eq!(scene.fps(), 60);
        assert_eq!(scene.total_time(), 2000);
        assert_eq!(scene.bg_color(), 0xff112233);
        assert_eq!(scene.node.get("exportWidth"), Some("640"));
        assert_eq!(scene.node.get("exportHeight"), Some("480"));
    }
}
