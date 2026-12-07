//! The project library: several family trees kept side by side.
//!
//! The library is a small JSON index plus one stored document per tree. It is
//! backed by the platform key-value store, so the same code works with files on
//! the desktop and `localStorage` in the browser.

use serde::{Deserialize, Serialize};

use crate::platform::Platform;

const INDEX_KEY: &str = "library.index";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectEntry {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub people: usize,
    #[serde(default)]
    pub updated: String,
    /// Original file path for trees opened from disk, so reopening the same
    /// file updates its library entry instead of creating a duplicate.
    #[serde(default)]
    pub source: Option<String>,
}

impl ProjectEntry {
    pub fn subtitle(&self, people_word: &str) -> String {
        format!("{} {people_word}", self.people)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Library {
    pub entries: Vec<ProjectEntry>,
}

impl Library {
    pub fn load(platform: &dyn Platform) -> Self {
        let entries = platform
            .store_get(INDEX_KEY)
            .and_then(|text| serde_json::from_str::<Vec<ProjectEntry>>(&text).ok())
            .unwrap_or_default();
        Self { entries }
    }

    pub fn save(&self, platform: &mut dyn Platform) {
        if let Ok(text) = serde_json::to_string_pretty(&self.entries) {
            platform.store_set(INDEX_KEY, &text);
        }
    }

    fn project_key(id: &str) -> String {
        format!("library.project.{id}")
    }

    pub fn read(platform: &dyn Platform, id: &str) -> Option<String> {
        platform.store_get(&Self::project_key(id))
    }

    pub fn write(platform: &mut dyn Platform, id: &str, text: &str) {
        platform.store_set(&Self::project_key(id), text);
    }

    pub fn remove(platform: &mut dyn Platform, id: &str) {
        platform.store_remove(&Self::project_key(id));
    }

    /// A fresh id that does not collide with an existing tree.
    pub fn new_id(&self) -> String {
        let base = format!("t{}", kinora_core::id::now_millis());
        let mut id = base.clone();
        let mut suffix = 1;
        while self.entries.iter().any(|entry| entry.id == id) {
            id = format!("{base}-{suffix}");
            suffix += 1;
        }
        id
    }

    pub fn get(&self, id: &str) -> Option<&ProjectEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Insert or update an entry and keep the most recently touched first.
    pub fn touch(&mut self, id: &str, title: &str, people: usize) {
        let source = self.get(id).and_then(|entry| entry.source.clone());
        let updated = kinora_core::now_iso();
        self.entries.retain(|entry| entry.id != id);
        self.entries.insert(
            0,
            ProjectEntry {
                id: id.to_string(),
                title: title.to_string(),
                people,
                updated,
                source,
            },
        );
    }

    /// Remember the file a tree was opened from.
    pub fn set_source(&mut self, id: &str, source: Option<&str>) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.source = source.map(ToString::to_string);
        }
    }

    /// Find the entry that already represents a file or title, if any.
    pub fn find(&self, source: Option<&str>, title: &str) -> Option<&ProjectEntry> {
        self.entries
            .iter()
            .find(|entry| match (source, entry.source.as_deref()) {
                (Some(path), Some(existing)) => path == existing,
                _ => entry.title == title,
            })
    }

    pub fn rename(&mut self, id: &str, title: &str) {
        if let Some(entry) = self.entries.iter_mut().find(|entry| entry.id == id) {
            entry.title = title.to_string();
            entry.updated = kinora_core::now_iso();
        }
    }

    pub fn delete(&mut self, platform: &mut dyn Platform, id: &str) {
        self.entries.retain(|entry| entry.id != id);
        Self::remove(platform, id);
        self.save(platform);
    }
}
