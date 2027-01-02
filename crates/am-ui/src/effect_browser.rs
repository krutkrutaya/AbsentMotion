//! Effect browser catalog model: categories, favorites, recents, and ranked search.
//!
//! Ported from `shared/kotlin/app/absentmotion/ui/editor/effects/EffectBrowser.kt`.

use std::collections::{BTreeSet, VecDeque};

/// High-level category grouping for the effect browser.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum EffectCategory {
    #[default]
    All,
    Blur,
    Color,
    Distortion,
    Stylize,
    Transform,
    Ai,
    Favorites,
}

impl EffectCategory {
    /// All tabs shown in the browser.
    pub const ALL: [Self; 8] = [
        Self::All,
        Self::Favorites,
        Self::Blur,
        Self::Color,
        Self::Distortion,
        Self::Stylize,
        Self::Transform,
        Self::Ai,
    ];

    /// Classify an effect identifier by naming conventions.
    pub fn classify(effect_id: &str) -> Self {
        let lower = effect_id.to_ascii_lowercase();
        if lower.contains("blur") || lower.contains("sharpen") || lower.contains("glow") {
            Self::Blur
        } else if lower.contains("color")
            || lower.contains("hue")
            || lower.contains("exposure")
            || lower.contains("levels")
            || lower.contains("duotone")
            || lower.contains("chroma")
            || lower.contains("lut")
        {
            Self::Color
        } else if lower.contains("twirl")
            || lower.contains("wave")
            || lower.contains("warp")
            || lower.contains("pinch")
            || lower.contains("swirl")
            || lower.contains("glitch")
            || lower.contains("displace")
        {
            Self::Distortion
        } else if lower.contains("ai")
            || lower.contains("cutout")
            || lower.contains("enhance")
            || lower.contains("denoise")
            || lower.contains("matte")
        {
            Self::Ai
        } else if lower.contains("oscillate")
            || lower.contains("swing")
            || lower.contains("tile")
            || lower.contains("move")
            || lower.contains("spin")
        {
            Self::Transform
        } else {
            Self::Stylize
        }
    }

    /// Display label.
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::Blur => "Blur",
            Self::Color => "Color",
            Self::Distortion => "Distort",
            Self::Stylize => "Stylize",
            Self::Transform => "Move",
            Self::Ai => "AI",
            Self::Favorites => "Favs",
        }
    }
}

/// Entry displayed in the effect browser list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserEffect {
    pub id: String,
    pub category: EffectCategory,
}

/// Stateful browser with category filtering, favorites, recents, and ranked search.
#[derive(Debug, Clone)]
pub struct EffectBrowserState {
    entries: Vec<BrowserEffect>,
    favorites: BTreeSet<String>,
    recents: VecDeque<String>,
    max_recents: usize,
    pub category: EffectCategory,
    pub query: String,
}

impl EffectBrowserState {
    /// Construct a browser initialized with the given effect ids.
    pub fn new(effect_ids: Vec<String>) -> Self {
        let entries = effect_ids
            .into_iter()
            .map(|id| BrowserEffect {
                category: EffectCategory::classify(&id),
                id,
            })
            .collect();
        Self {
            entries,
            favorites: BTreeSet::new(),
            recents: VecDeque::new(),
            max_recents: 16,
            category: EffectCategory::All,
            query: String::new(),
        }
    }

    /// Toggle favorite status for `effect_id`. Returns the new favorite state.
    pub fn toggle_favorite(&mut self, effect_id: &str) -> bool {
        if self.favorites.remove(effect_id) {
            false
        } else {
            self.favorites.insert(effect_id.to_string());
            true
        }
    }

    /// Check whether `effect_id` is favorited.
    pub fn is_favorite(&self, effect_id: &str) -> bool {
        self.favorites.contains(effect_id)
    }

    /// Record an effect as recently used.
    pub fn mark_used(&mut self, effect_id: &str) {
        self.recents.retain(|r| r != effect_id);
        self.recents.push_front(effect_id.to_string());
        while self.recents.len() > self.max_recents {
            self.recents.pop_back();
        }
    }

    /// Return recently used effect ids (most recent first).
    pub fn recents(&self) -> Vec<&str> {
        self.recents.iter().map(String::as_str).collect()
    }

    /// Filter and rank effects by active category, favorites, and search query.
    pub fn filtered(&self) -> Vec<&BrowserEffect> {
        let q = self.query.trim().to_ascii_lowercase();
        let mut ranked: Vec<(u8, &BrowserEffect)> = self
            .entries
            .iter()
            .filter(|e| match self.category {
                EffectCategory::All => true,
                EffectCategory::Favorites => self.favorites.contains(&e.id),
                cat => e.category == cat,
            })
            .filter_map(|e| {
                if q.is_empty() {
                    let fav_rank = u8::from(!self.favorites.contains(&e.id));
                    return Some((fav_rank, e));
                }
                let lower = e.id.to_ascii_lowercase();
                if lower == q {
                    Some((0, e))
                } else if lower.starts_with(&q) {
                    Some((1, e))
                } else if lower.contains(&q) {
                    Some((2, e))
                } else {
                    None
                }
            })
            .collect();
        ranked.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.id.cmp(&b.1.id)));
        ranked.into_iter().map(|(_, e)| e).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classification_favorites_and_ranked_search() {
        let mut browser = EffectBrowserState::new(vec![
            "radialblur".into(),
            "blur".into(),
            "twirl".into(),
            "duotone".into(),
        ]);
        assert_eq!(
            EffectCategory::classify("twirl"),
            EffectCategory::Distortion
        );
        assert_eq!(EffectCategory::classify("duotone"), EffectCategory::Color);
        assert!(browser.toggle_favorite("twirl"));
        browser.mark_used("twirl");
        browser.mark_used("blur");
        assert_eq!(browser.recents(), vec!["blur", "twirl"]);

        browser.query = "blur".into();
        let ids: Vec<&str> = browser.filtered().iter().map(|e| e.id.as_str()).collect();
        assert_eq!(ids, vec!["blur", "radialblur"]);

        browser.query.clear();
        browser.category = EffectCategory::Favorites;
        assert_eq!(browser.filtered().len(), 1);
    }
}
