//! Minimal localization string tables (English / Russian) with fallback resolution.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Locale {
    #[default]
    En,
    Ru,
}

impl Locale {
    pub fn code(&self) -> &'static str {
        match self {
            Self::En => "en",
            Self::Ru => "ru",
        }
    }

    pub fn from_code(code: &str) -> Self {
        let lower = code.trim().to_ascii_lowercase();
        if lower.starts_with("ru") {
            Self::Ru
        } else {
            Self::En
        }
    }
}

pub fn tr(locale: Locale, key: &'static str) -> &'static str {
    match locale {
        Locale::Ru => tr_ru(key).unwrap_or_else(|| tr_en(key).unwrap_or(key)),
        Locale::En => tr_en(key).unwrap_or(key),
    }
}

fn tr_en(key: &str) -> Option<&'static str> {
    Some(match key {
        "home.projects" => "Projects",
        "home.templates" => "Templates",
        "home.elements" => "Elements",
        "home.tutorials" => "Tutorials",
        "editor.timeline" => "Timeline",
        "editor.layers" => "Layers",
        "editor.effects" => "Effects",
        "editor.properties" => "Properties",
        "editor.export" => "Export",
        "panel.move_transform" => "Move & Transform",
        "panel.color_fill" => "Color & Fill",
        "panel.blending" => "Blending & Opacity",
        "panel.border_shadow" => "Border & Shadow",
        "panel.edit_shape" => "Edit Shape",
        "panel.edit_text" => "Edit Text",
        "action.undo" => "Undo",
        "action.redo" => "Redo",
        "action.save" => "Save",
        "action.cancel" => "Cancel",
        "action.delete" => "Delete",
        _ => return None,
    })
}

fn tr_ru(key: &str) -> Option<&'static str> {
    Some(match key {
        "home.projects" => "Проекты",
        "home.templates" => "Шаблоны",
        "home.elements" => "Элементы",
        "home.tutorials" => "Уроки",
        "editor.timeline" => "Таймлайн",
        "editor.layers" => "Слои",
        "editor.effects" => "Эффекты",
        "editor.properties" => "Свойства",
        "editor.export" => "Экспорт",
        "panel.move_transform" => "Движение и трансформ",
        "panel.color_fill" => "Цвет и заливка",
        "panel.blending" => "Наложение и прозрачность",
        "panel.border_shadow" => "Обводка и тень",
        "panel.edit_shape" => "Форма",
        "panel.edit_text" => "Текст",
        "action.undo" => "Отменить",
        "action.redo" => "Повторить",
        "action.save" => "Сохранить",
        "action.cancel" => "Отмена",
        "action.delete" => "Удалить",
        _ => return None,
    })
}

/// Simple Russian/English plural selector for item counts.
pub fn plural_layers(locale: Locale, count: usize) -> String {
    match locale {
        Locale::En => {
            if count == 1 {
                "1 layer".to_string()
            } else {
                format!("{count} layers")
            }
        }
        Locale::Ru => {
            let n10 = count % 10;
            let n100 = count % 100;
            let word = if (11..=19).contains(&n100) {
                "слоёв"
            } else if n10 == 1 {
                "слой"
            } else if (2..=4).contains(&n10) {
                "слоя"
            } else {
                "слоёв"
            };
            format!("{count} {word}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_locales_and_fallback() {
        assert_eq!(tr(Locale::Ru, "editor.timeline"), "Таймлайн");
        assert_eq!(tr(Locale::En, "editor.timeline"), "Timeline");
        assert_eq!(tr(Locale::Ru, "unknown.key"), "unknown.key");
        assert_eq!(plural_layers(Locale::Ru, 1), "1 слой");
        assert_eq!(plural_layers(Locale::Ru, 3), "3 слоя");
        assert_eq!(plural_layers(Locale::Ru, 12), "12 слоёв");
    }
}
