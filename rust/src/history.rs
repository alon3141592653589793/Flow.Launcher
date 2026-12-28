use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::paths;

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct History {
    pub recent: Vec<String>,
    pub usage: BTreeMap<String, u32>,
    pub favorites: Vec<String>,
}

impl History {
    pub fn record_query(&mut self, query: &str) {
        let query = query.trim();
        if query.chars().count() < 2 {
            return;
        }
        self.recent.retain(|item| !item.eq_ignore_ascii_case(query));
        self.recent.insert(0, query.to_string());
        self.recent.truncate(50);
        self.save();
    }

    pub fn record_use(&mut self, title: &str) {
        if title.trim().is_empty() {
            return;
        }
        let counter = self.usage.entry(title.to_string()).or_insert(0);
        *counter = counter.saturating_add(1);
        self.save();
    }

    pub fn boost(&self, title: &str) -> i32 {
        let used = self.usage.get(title).copied().unwrap_or(0).min(40) as i32;
        let favorite = if self
            .favorites
            .iter()
            .any(|item| item.eq_ignore_ascii_case(title))
        {
            5000
        } else {
            0
        };
        used * 120 + favorite
    }

    pub fn save(&self) {
        if let Ok(text) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(paths::history_file(), text);
        }
    }
}

pub fn load() -> History {
    if let Ok(text) = std::fs::read_to_string(paths::history_file()) {
        if let Ok(history) = serde_json::from_str::<History>(&text) {
            return history;
        }
    }
    let seeded = crate::import::seed_history();
    seeded.save();
    seeded
}
