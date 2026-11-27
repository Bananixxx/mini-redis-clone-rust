use std::collections::HashMap;
use crate::entry::Entry;

pub struct Database {
    entries: HashMap<String, Entry>,
}

impl Database {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }

    pub fn set(&mut self, key: String, r#type: String, value: String, ttl: u32) {
        let entry = Entry::new(r#type, value, ttl);
        self.entries.insert(key, entry);
    }

    pub fn get(&self, key: &str) -> Option<&Entry> {
        self.entries.get(key)
    }

    pub fn delete(&mut self, key: &str) -> Option<Entry> {
        self.entries.remove(key)
    }

    pub fn exists(&self, key: &str) -> bool {
        self.entries.contains_key(key)
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }
}

impl Default for Database {
    fn default() -> Self {
        Self::new()
    }
}