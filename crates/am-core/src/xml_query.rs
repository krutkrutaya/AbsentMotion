//! Lightweight CSS/XPath-style selector query engine over `XmlNode` trees.

use crate::xml::XmlNode;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AttrOp {
    Exists,
    Equals(String),
    Contains(String),
    StartsWith(String),
    EndsWith(String),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AttrPredicate {
    pub key: String,
    pub op: AttrOp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeStep {
    /// Tag name or `"*"` for any tag.
    pub tag: String,
    pub attrs: Vec<AttrPredicate>,
    pub index: Option<usize>,
    /// `true` for direct child (`>`), `false` for descendant (space).
    pub direct_child: bool,
}

impl NodeStep {
    pub fn matches(&self, node: &XmlNode) -> bool {
        if self.tag != "*" && node.name != self.tag {
            return false;
        }
        for pred in &self.attrs {
            let val = node.get(&pred.key);
            let ok = match &pred.op {
                AttrOp::Exists => val.is_some(),
                AttrOp::Equals(expected) => val == Some(expected.as_str()),
                AttrOp::Contains(sub) => val.is_some_and(|v| v.contains(sub.as_str())),
                AttrOp::StartsWith(pre) => val.is_some_and(|v| v.starts_with(pre.as_str())),
                AttrOp::EndsWith(suf) => val.is_some_and(|v| v.ends_with(suf.as_str())),
            };
            if !ok {
                return false;
            }
        }
        true
    }
}

/// Parse a simple selector such as `scene > shape[fillType=color][0]`.
pub fn parse_selector(input: &str) -> Result<Vec<NodeStep>, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("empty selector".into());
    }
    let mut steps = Vec::new();
    let mut chars = s.chars().peekable();
    let mut direct_child = false;

    while chars.peek().is_some() {
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        if chars.peek() == Some(&'>') {
            direct_child = true;
            chars.next();
            while chars.peek().is_some_and(|c| c.is_whitespace()) {
                chars.next();
            }
        }
        let mut tag = String::new();
        while let Some(&c) = chars.peek() {
            if c.is_alphanumeric() || c == '_' || c == '-' || c == ':' || c == '*' {
                tag.push(c);
                chars.next();
            } else {
                break;
            }
        }
        if tag.is_empty() {
            return Err("expected tag name in selector".into());
        }
        let mut attrs = Vec::new();
        let mut index = None;
        while chars.peek() == Some(&'[') {
            chars.next();
            let mut inner = String::new();
            let mut closed = false;
            for c in chars.by_ref() {
                if c == ']' {
                    closed = true;
                    break;
                }
                inner.push(c);
            }
            if !closed {
                return Err("unclosed '[' in selector".into());
            }
            let trimmed = inner.trim();
            if let Ok(idx) = trimmed.parse::<usize>() {
                index = Some(idx);
            } else if let Some((k, v)) = trimmed.split_once("*=") {
                attrs.push(AttrPredicate {
                    key: k.trim().to_string(),
                    op: AttrOp::Contains(strip_quotes(v)),
                });
            } else if let Some((k, v)) = trimmed.split_once("^=") {
                attrs.push(AttrPredicate {
                    key: k.trim().to_string(),
                    op: AttrOp::StartsWith(strip_quotes(v)),
                });
            } else if let Some((k, v)) = trimmed.split_once("$=") {
                attrs.push(AttrPredicate {
                    key: k.trim().to_string(),
                    op: AttrOp::EndsWith(strip_quotes(v)),
                });
            } else if let Some((k, v)) = trimmed.split_once('=') {
                attrs.push(AttrPredicate {
                    key: k.trim().to_string(),
                    op: AttrOp::Equals(strip_quotes(v)),
                });
            } else if !trimmed.is_empty() {
                attrs.push(AttrPredicate {
                    key: trimmed.to_string(),
                    op: AttrOp::Exists,
                });
            }
        }
        steps.push(NodeStep {
            tag,
            attrs,
            index,
            direct_child,
        });
        direct_child = false;
    }
    Ok(steps)
}

fn strip_quotes(s: &str) -> String {
    let t = s.trim();
    if t.len() >= 2
        && ((t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')))
    {
        t[1..t.len() - 1].to_string()
    } else {
        t.to_string()
    }
}

/// Query all matching nodes under `root` (including `root` for step 0 if it matches).
pub fn query_all<'a>(root: &'a XmlNode, selector: &str) -> Result<Vec<&'a XmlNode>, String> {
    let steps = parse_selector(selector)?;
    let mut current: Vec<&'a XmlNode> = Vec::new();
    if let Some(first) = steps.first() {
        if first.direct_child {
            for ch in &root.children {
                if first.matches(ch) {
                    current.push(ch);
                }
            }
        } else {
            collect_descendants_matching(root, first, true, &mut current);
        }
        if let Some(idx) = first.index {
            current = current.into_iter().nth(idx).into_iter().collect();
        }
    }
    for step in steps.iter().skip(1) {
        let mut next = Vec::new();
        for node in current {
            let mut matched = Vec::new();
            if step.direct_child {
                for ch in &node.children {
                    if step.matches(ch) {
                        matched.push(ch);
                    }
                }
            } else {
                collect_descendants_matching(node, step, false, &mut matched);
            }
            if let Some(idx) = step.index {
                if let Some(one) = matched.into_iter().nth(idx) {
                    next.push(one);
                }
            } else {
                next.extend(matched);
            }
        }
        current = next;
    }
    Ok(current)
}

/// Return the first node matching `selector`.
pub fn query_one<'a>(root: &'a XmlNode, selector: &str) -> Result<Option<&'a XmlNode>, String> {
    Ok(query_all(root, selector)?.into_iter().next())
}

fn collect_descendants_matching<'a>(
    node: &'a XmlNode,
    step: &NodeStep,
    include_self: bool,
    out: &mut Vec<&'a XmlNode>,
) {
    if include_self && step.matches(node) {
        out.push(node);
    }
    for ch in &node.children {
        collect_descendants_matching(ch, step, true, out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queries_descendants_attrs_and_indices() {
        let xml = r##"<scene width="100" height="100">
            <shape id="1" fillType="color"><fillColor value="#ffff0000" /></shape>
            <shape id="2" fillType="gradient"><fillColor value="#ff00ff00" /></shape>
            <text id="3" label="Hero Title" />
        </scene>"##;
        let root = XmlNode::parse(xml).unwrap();
        let all_shapes = query_all(&root, "scene > shape").unwrap();
        assert_eq!(all_shapes.len(), 2);

        let grad = query_one(&root, "shape[fillType='gradient']")
            .unwrap()
            .unwrap();
        assert_eq!(grad.get("id"), Some("2"));

        let hero = query_one(&root, "text[label*='Hero']").unwrap().unwrap();
        assert_eq!(hero.get("id"), Some("3"));

        let second = query_one(&root, "shape[1]").unwrap().unwrap();
        assert_eq!(second.get("id"), Some("2"));
    }

    #[test]
    fn rejects_invalid_selector() {
        assert!(parse_selector("").is_err());
        assert!(parse_selector("shape[unclosed").is_err());
    }
}
