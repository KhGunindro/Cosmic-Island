use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QuickNote {
    pub id: u64,
    pub text: String,
    pub done: bool,
}

#[derive(Debug, Clone, Default)]
pub struct NoteStore {
    items: Vec<QuickNote>,
    next_id: u64,
}

impl NoteStore {
    pub fn load() -> Self {
        let path = storage_path();
        let items = fs::read_to_string(&path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Vec<QuickNote>>(&raw).ok())
            .unwrap_or_default();
        let next_id = items.iter().map(|n| n.id).max().unwrap_or(0) + 1;
        Self { items, next_id }
    }

    pub fn items(&self) -> &[QuickNote] {
        &self.items
    }

    pub fn add(&mut self, text: String) {
        let note = QuickNote {
            id: self.next_id,
            text,
            done: false,
        };
        self.next_id += 1;
        self.items.insert(0, note);
        self.save();
    }

    pub fn toggle(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|n| n.id == id) {
            item.done = !item.done;
            self.save();
        }
    }

    pub fn delete(&mut self, id: u64) {
        self.items.retain(|n| n.id != id);
        self.save();
    }

    fn save(&self) {
        let path = storage_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(serialized) = serde_json::to_string_pretty(&self.items) {
            let _ = fs::write(path, serialized);
        }
    }
}

fn storage_path() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("cosmic-applet-island")
        .join("notes.json")
}
