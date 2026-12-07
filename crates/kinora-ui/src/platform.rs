//! The small platform boundary: file dialogs, autosave and recent projects.

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecentEntry {
    pub path: String,
    pub title: String,
    pub modified: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedText {
    pub name: String,
    pub text: String,
    pub path: Option<String>,
}

pub trait Platform {
    fn is_web(&self) -> bool {
        false
    }

    /// Begin opening a file. Native implementations block and return content;
    /// the web implementation opens a picker and returns `None`, then
    /// [`Platform::poll_picked`] returns the file.
    fn open_file(&mut self, title: &str) -> Option<NamedText>;

    /// Save text, returning a display name/path on success.
    fn save_file(&mut self, title: &str, suggested: &str, text: &str) -> Option<String>;

    /// Save to an already-known path without showing a dialog.
    fn save_path(&mut self, path: &str, text: &str) -> bool;

    fn save_autosave(&mut self, text: &str);
    fn load_autosave(&mut self) -> Option<String>;
    fn recents(&self) -> Vec<RecentEntry>;
    fn remember(&mut self, path: &str, title: &str);
    fn forget_recents(&mut self);

    fn poll_picked(&mut self) -> Option<NamedText> {
        None
    }

    fn read_path(&self, _path: &str) -> Option<NamedText> {
        None
    }

    fn open_url(&self, url: &str);
    fn default_project_dir(&self) -> Option<String>;

    /// Small persistent key-value store used for the project library and
    /// interface preferences. Native builds keep files under the app data
    /// directory; the browser uses `localStorage`.
    fn store_get(&self, _key: &str) -> Option<String> {
        None
    }

    fn store_set(&mut self, _key: &str, _value: &str) {}

    fn store_remove(&mut self, _key: &str) {}
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use std::fs;
    use std::path::{Path, PathBuf};

    use directories::{ProjectDirs, UserDirs};
    use tinyfiledialogs as tfd;

    use super::{NamedText, Platform, RecentEntry};

    const FILTERS: &[&str] = &["*.kin", "*.json", "*.ged", "*.gedcom"];
    const FILTER_LABEL: &str = "Kinora projects and GEDCOM files";

    pub struct NativePlatform {
        data_dir: Option<PathBuf>,
        recent: Vec<RecentEntry>,
    }

    impl NativePlatform {
        pub fn new() -> Self {
            let data_dir = ProjectDirs::from("app", "kinora", "Kinora")
                .map(|dirs| dirs.data_dir().to_path_buf());
            if let Some(dir) = &data_dir {
                let _ = fs::create_dir_all(dir);
            }
            let mut recent = Vec::new();
            if let Some(dir) = &data_dir {
                if let Ok(text) = fs::read_to_string(dir.join("recent.json")) {
                    recent = serde_json::from_str(&text).unwrap_or_default();
                }
            }
            Self { data_dir, recent }
        }

        fn store_path(&self, key: &str) -> Option<PathBuf> {
            let dir = self.data_dir.as_ref()?.join("store");
            let _ = fs::create_dir_all(&dir);
            let safe: String = key
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || c == '-' || c == '_' || c == '.' {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            Some(dir.join(format!("{safe}.json")))
        }

        fn save_recent(&self) {
            if let Some(dir) = &self.data_dir {
                if let Ok(text) = serde_json::to_string_pretty(&self.recent) {
                    let _ = fs::write(dir.join("recent.json"), text);
                }
            }
        }

        fn documents_dir(&self) -> PathBuf {
            UserDirs::new()
                .and_then(|dirs| dirs.document_dir().map(Path::to_path_buf))
                .unwrap_or_else(|| PathBuf::from("."))
                .join("Kinora")
        }
    }

    impl Platform for NativePlatform {
        fn open_file(&mut self, title: &str) -> Option<NamedText> {
            let start = self.documents_dir().to_string_lossy().to_string();
            let path = tfd::open_file_dialog(title, &start, Some((FILTERS, FILTER_LABEL)))?;
            let text = fs::read_to_string(&path).ok()?;
            let name = Path::new(&path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| path.clone());
            Some(NamedText {
                name,
                text,
                path: Some(path),
            })
        }

        fn save_file(&mut self, title: &str, suggested: &str, text: &str) -> Option<String> {
            let start = self
                .documents_dir()
                .join(suggested)
                .to_string_lossy()
                .to_string();
            let mut path = tfd::save_file_dialog_with_filter(title, &start, FILTERS, FILTER_LABEL)?;
            if Path::new(&path).extension().is_none() {
                let extension = Path::new(suggested)
                    .extension()
                    .map(|e| e.to_string_lossy().to_string())
                    .unwrap_or_else(|| "kin".to_string());
                path = format!("{path}.{extension}");
            }
            fs::write(&path, text).ok()?;
            Some(path)
        }

        fn save_path(&mut self, path: &str, text: &str) -> bool {
            fs::write(path, text).is_ok()
        }

        fn save_autosave(&mut self, text: &str) {
            if let Some(dir) = &self.data_dir {
                let _ = fs::create_dir_all(dir);
                let _ = fs::write(dir.join("autosave.kin"), text);
            }
        }

        fn load_autosave(&mut self) -> Option<String> {
            let dir = self.data_dir.as_ref()?;
            fs::read_to_string(dir.join("autosave.kin")).ok()
        }

        fn recents(&self) -> Vec<RecentEntry> {
            self.recent.clone()
        }

        fn remember(&mut self, path: &str, title: &str) {
            self.recent.retain(|entry| entry.path != path);
            self.recent.insert(
                0,
                RecentEntry {
                    path: path.to_string(),
                    title: title.to_string(),
                    modified: kinora_core::now_iso(),
                },
            );
            self.recent.truncate(8);
            self.save_recent();
        }

        fn forget_recents(&mut self) {
            self.recent.clear();
            self.save_recent();
        }

        fn read_path(&self, path: &str) -> Option<NamedText> {
            let text = fs::read_to_string(path).ok()?;
            Some(NamedText {
                name: Path::new(path)
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| path.to_string()),
                text,
                path: Some(path.to_string()),
            })
        }

        fn open_url(&self, url: &str) {
            #[cfg(target_os = "windows")]
            let _ = std::process::Command::new("cmd")
                .args(["/C", "start", "", url])
                .spawn();
            #[cfg(target_os = "macos")]
            let _ = std::process::Command::new("open").arg(url).spawn();
            #[cfg(all(unix, not(target_os = "macos")))]
            let _ = std::process::Command::new("xdg-open").arg(url).spawn();
        }

        fn default_project_dir(&self) -> Option<String> {
            let dir = self.documents_dir();
            let _ = fs::create_dir_all(&dir);
            Some(dir.to_string_lossy().to_string())
        }

        fn store_get(&self, key: &str) -> Option<String> {
            let path = self.store_path(key)?;
            fs::read_to_string(path).ok()
        }

        fn store_set(&mut self, key: &str, value: &str) {
            if let Some(path) = self.store_path(key) {
                let _ = fs::write(path, value);
            }
        }

        fn store_remove(&mut self, key: &str) {
            if let Some(path) = self.store_path(key) {
                let _ = fs::remove_file(path);
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod web {
    use wasm_bindgen::prelude::*;

    use super::{NamedText, Platform, RecentEntry};

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(js_namespace = window, js_name = kinora_open_text)]
        fn js_open_text();

        #[wasm_bindgen(js_namespace = window, js_name = kinora_take_file)]
        fn js_take_file() -> Option<String>;

        #[wasm_bindgen(js_namespace = window, js_name = kinora_save_text)]
        fn js_save_text(name: &str, text: &str);

        #[wasm_bindgen(js_namespace = window, js_name = kinora_storage_get)]
        fn js_storage_get(key: &str) -> Option<String>;

        #[wasm_bindgen(js_namespace = window, js_name = kinora_storage_set)]
        fn js_storage_set(key: &str, value: &str);

        #[wasm_bindgen(js_namespace = window, js_name = kinora_storage_remove)]
        fn js_storage_remove(key: &str);
    }

    pub struct WebPlatform;

    impl WebPlatform {
        pub fn new() -> Self {
            Self
        }
    }

    impl Platform for WebPlatform {
        fn is_web(&self) -> bool {
            true
        }

        fn open_file(&mut self, _title: &str) -> Option<NamedText> {
            js_open_text();
            None
        }

        fn save_file(&mut self, _title: &str, suggested: &str, text: &str) -> Option<String> {
            js_save_text(suggested, text);
            Some(suggested.to_string())
        }

        fn save_path(&mut self, path: &str, text: &str) -> bool {
            js_save_text(path, text);
            true
        }

        fn save_autosave(&mut self, text: &str) {
            js_storage_set("kinora.autosave", text);
        }

        fn load_autosave(&mut self) -> Option<String> {
            js_storage_get("kinora.autosave")
        }

        fn recents(&self) -> Vec<RecentEntry> {
            js_storage_get("kinora.recent")
                .and_then(|text| serde_json::from_str(&text).ok())
                .unwrap_or_default()
        }

        fn remember(&mut self, path: &str, title: &str) {
            let mut entries = self.recents();
            entries.retain(|entry| entry.path != path);
            entries.insert(
                0,
                RecentEntry {
                    path: path.to_string(),
                    title: title.to_string(),
                    modified: kinora_core::now_iso(),
                },
            );
            entries.truncate(8);
            if let Ok(text) = serde_json::to_string(&entries) {
                js_storage_set("kinora.recent", &text);
            }
        }

        fn forget_recents(&mut self) {
            js_storage_set("kinora.recent", "[]");
        }

        fn poll_picked(&mut self) -> Option<NamedText> {
            let raw = js_take_file()?;
            let value: serde_json::Value = serde_json::from_str(&raw).ok()?;
            let name = value
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or("import")
                .to_string();
            let text = value.get("text").and_then(|v| v.as_str())?.to_string();
            Some(NamedText {
                name,
                text,
                path: None,
            })
        }

        fn open_url(&self, url: &str) {
            if let Some(window) = web_sys::window() {
                let _ = window.open_with_url_and_target(url, "_blank");
            }
        }

        fn default_project_dir(&self) -> Option<String> {
            None
        }

        fn store_get(&self, key: &str) -> Option<String> {
            js_storage_get(key)
        }

        fn store_set(&mut self, key: &str, value: &str) {
            js_storage_set(key, value);
        }

        fn store_remove(&mut self, key: &str) {
            js_storage_remove(key);
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn native() -> Box<dyn Platform> {
    Box::new(native::NativePlatform::new())
}

#[cfg(target_arch = "wasm32")]
pub fn web() -> Box<dyn Platform> {
    Box::new(web::WebPlatform::new())
}
