use crate::scene::Scene;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProjectInfo {
    pub id: String,
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub fps: u32,
    pub total_time: u32,
}

#[derive(Clone, Debug)]
pub struct ProjectStore {
    root: PathBuf,
}

impl ProjectStore {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn ensure(&self) -> Result<(), String> {
        fs::create_dir_all(&self.root).map_err(|e| {
            format!(
                "cannot create project directory {}: {e}",
                self.root.display()
            )
        })
    }

    fn path_for(&self, id: &str) -> PathBuf {
        self.root.join(format!("{}.xml", sanitize_id(id)))
    }

    pub fn list(&self) -> Vec<ProjectInfo> {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut projects = Vec::new();
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("xml") {
                continue;
            }
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let Ok(scene) = Scene::parse(&text) else {
                continue;
            };
            let id = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string();
            projects.push(ProjectInfo {
                id,
                title: scene.title(),
                width: scene.width(),
                height: scene.height(),
                fps: scene.fps(),
                total_time: scene.total_time(),
            });
        }
        projects.sort_by(|a, b| a.id.cmp(&b.id));
        projects
    }

    pub fn load(&self, id: &str) -> Result<Scene, String> {
        let path = self.path_for(id);
        let text = fs::read_to_string(&path)
            .map_err(|e| format!("cannot read project {}: {e}", path.display()))?;
        Scene::parse(&text)
    }

    pub fn save(&self, id: &str, scene: &Scene) -> Result<PathBuf, String> {
        self.ensure()?;
        let path = self.path_for(id);
        let temp = path.with_extension("xml.tmp");
        fs::write(&temp, scene.to_xml())
            .map_err(|e| format!("cannot write {}: {e}", temp.display()))?;
        fs::rename(&temp, &path)
            .or_else(|_| {
                fs::remove_file(&path).ok();
                fs::rename(&temp, &path)
            })
            .map_err(|e| format!("cannot replace {}: {e}", path.display()))?;
        Ok(path)
    }

    pub fn create(
        &self,
        id: &str,
        title: &str,
        width: u32,
        height: u32,
        fps: u32,
        total_time: u32,
        bg_color: u32,
    ) -> Result<Scene, String> {
        let scene = Scene::new(title, width, height, fps, total_time, bg_color);
        self.save(id, &scene)?;
        Ok(scene)
    }

    pub fn delete(&self, id: &str) -> Result<(), String> {
        let path = self.path_for(id);
        if path.exists() {
            fs::remove_file(&path).map_err(|e| format!("cannot delete {}: {e}", path.display()))?;
        }
        Ok(())
    }
}

pub fn sanitize_id(id: &str) -> String {
    let cleaned: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('_');
    if trimmed.is_empty() {
        "project".to_string()
    } else {
        trimmed.chars().take(64).collect()
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    pub theme: String,
    pub memory_profile: String,
    pub last_project: Option<String>,
    pub recent: Vec<String>,
    pub export_dir: Option<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: "system".to_string(),
            memory_profile: "Auto".to_string(),
            last_project: None,
            recent: Vec::new(),
            export_dir: None,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Self {
        fs::read_to_string(path)
            .ok()
            .and_then(|text| serde_json::from_str::<Settings>(&text).ok())
            .map(Settings::normalize)
            .unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create settings directory: {e}"))?;
        }
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| format!("cannot encode settings: {e}"))?;
        fs::write(path, text).map_err(|e| format!("cannot write settings {}: {e}", path.display()))
    }

    fn normalize(mut self) -> Self {
        if !matches!(
            self.theme.as_str(),
            "system" | "daylight" | "lightgreen" | "dark" | "light"
        ) {
            self.theme = "system".to_string();
        }
        if !matches!(self.memory_profile.as_str(), "Auto" | "Low" | "Normal") {
            self.memory_profile = "Auto".to_string();
        }
        self
    }

    pub fn memory_profile_choice(value: Option<&str>) -> &'static str {
        match value {
            Some("Low") | Some("low") => "Low",
            Some("Normal") | Some("normal") => "Normal",
            _ => "Auto",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_store_saves_lists_loads_and_deletes() {
        let dir = tempfile::tempdir().unwrap();
        let store = ProjectStore::new(dir.path());
        let scene = store
            .create("demo", "Demo", 640, 360, 30, 1000, 0xff000000)
            .unwrap();
        assert_eq!(scene.title(), "Demo");
        let list = store.list();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "demo");
        assert_eq!(list[0].title, "Demo");
        let loaded = store.load("demo").unwrap();
        assert_eq!(loaded.width(), 640);
        store.delete("demo").unwrap();
        assert!(store.list().is_empty());
    }

    #[test]
    fn settings_default_to_auto_and_persist() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let defaults = Settings::load(&path);
        assert_eq!(defaults.memory_profile, "Auto");
        let mut settings = defaults.clone();
        settings.memory_profile = "Low".to_string();
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).memory_profile, "Low");
        settings.memory_profile = "Bogus".to_string();
        settings.save(&path).unwrap();
        assert_eq!(Settings::load(&path).memory_profile, "Auto");
        assert_eq!(Settings::memory_profile_choice(None), "Auto");
        assert_eq!(Settings::memory_profile_choice(Some("low")), "Low");
    }

    #[test]
    fn sanitizes_project_ids() {
        assert_eq!(sanitize_id("my project!"), "my_project");
        assert_eq!(sanitize_id("___"), "project");
    }
}
