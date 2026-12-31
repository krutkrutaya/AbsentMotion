use roxmltree::Document;

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct XmlNode {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    pub children: Vec<XmlNode>,
    pub text: String,
}

impl XmlNode {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            attrs: Vec::new(),
            children: Vec::new(),
            text: String::new(),
        }
    }

    pub fn with_attrs(
        mut self,
        attrs: impl IntoIterator<Item = (impl Into<String>, impl Into<String>)>,
    ) -> Self {
        self.attrs = attrs
            .into_iter()
            .map(|(k, v)| (k.into(), v.into()))
            .collect();
        self
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    pub fn with(&self, key: &str, value: Option<&str>) -> Self {
        let mut next = self.clone();
        next.attrs.retain(|(k, _)| k != key);
        if let Some(v) = value {
            next.attrs.push((key.to_string(), v.to_string()));
        }
        next
    }

    pub fn with_attr(&self, key: &str, value: &str) -> Self {
        self.with(key, Some(value))
    }

    pub fn child(&self, name: &str) -> Option<&XmlNode> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn child_mut(&mut self, name: &str) -> Option<&mut XmlNode> {
        self.children.iter_mut().find(|c| c.name == name)
    }

    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a XmlNode> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    pub fn with_child(&self, name: &str, node: Option<XmlNode>) -> Self {
        let mut next = self.clone();
        let index = next.children.iter().position(|c| c.name == name);
        match (node, index) {
            (Some(n), Some(i)) => next.children[i] = n,
            (Some(n), None) => next.children.push(n),
            (None, Some(i)) => {
                next.children.remove(i);
            }
            (None, None) => {}
        }
        next
    }

    pub fn node_count(&self) -> usize {
        1 + self.children.iter().map(XmlNode::node_count).sum::<usize>()
    }

    pub fn parse(xml: &str) -> Result<XmlNode, String> {
        let doc = Document::parse(xml).map_err(|e| format!("xml parse error: {e}"))?;
        Ok(convert_node(doc.root_element()))
    }

    pub fn to_xml(&self) -> String {
        let mut out = String::from("<?xml version='1.0' encoding='UTF-8' ?>\n");
        self.write_xml(&mut out, 0);
        out
    }

    pub fn write_xml(&self, out: &mut String, depth: usize) {
        for _ in 0..depth {
            out.push_str("  ");
        }
        out.push('<');
        out.push_str(&self.name);
        for (key, value) in &self.attrs {
            out.push(' ');
            out.push_str(key);
            out.push_str("=\"");
            escape_attr(out, value);
            out.push('"');
        }
        if self.children.is_empty() && self.text.is_empty() {
            out.push_str(" />\n");
            return;
        }
        out.push('>');
        if self.children.is_empty() {
            escape_text(out, &self.text);
        } else {
            out.push('\n');
            for child in &self.children {
                child.write_xml(out, depth + 1);
            }
            for _ in 0..depth {
                out.push_str("  ");
            }
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push_str(">\n");
    }
}

fn convert_node(node: roxmltree::Node<'_, '_>) -> XmlNode {
    let attrs = node
        .attributes()
        .map(|a| (a.name().to_string(), a.value().to_string()))
        .collect();
    let children: Vec<XmlNode> = node
        .children()
        .filter(|c| c.is_element())
        .map(convert_node)
        .collect();
    let text = if children.is_empty() {
        node.text().unwrap_or("").to_string()
    } else {
        String::new()
    };
    XmlNode {
        name: node.tag_name().name().to_string(),
        attrs,
        children,
        text,
    }
}

fn escape_attr(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\n' => out.push_str("&#10;"),
            _ => out.push(ch),
        }
    }
}

fn escape_text(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            _ => out.push(ch),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_and_round_trips_a_scene_node() {
        let xml = "<?xml version='1.0' encoding='UTF-8' ?>\n<scene title=\"A &amp; B\" width=\"100\">\n  <shape id=\"1\">\n    <fillColor value=\"#ff112233\" />\n  </shape>\n</scene>\n";
        let node = XmlNode::parse(xml).unwrap();
        assert_eq!(node.name, "scene");
        assert_eq!(node.get("title"), Some("A & B"));
        assert_eq!(node.child("shape").and_then(|s| s.get("id")), Some("1"));
        let out = node.to_xml();
        let again = XmlNode::parse(&out).unwrap();
        assert_eq!(again, node);
        assert!(out.contains("title=\"A &amp; B\""));
    }
}
