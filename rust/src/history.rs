use std::collections::HashMap;
use std::path::PathBuf;

pub struct History {
    counts: HashMap<String, u32>,
}

impl History {
    pub fn load() -> Self {
        let counts = path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<HashMap<String, u32>>(&text).ok())
            .unwrap_or_default();
        History { counts }
    }

    pub fn boost(&self, title: &str) -> i32 {
        let count = self.counts.get(title).copied().unwrap_or(0).min(20);
        count as i32 * 40
    }

    pub fn record(&mut self, title: &str) {
        let entry = self.counts.entry(title.to_string()).or_insert(0);
        *entry += 1;
        self.persist();
    }

    fn persist(&self) {
        if let Some(path) = path() {
            if let Some(dir) = path.parent() {
                let _ = std::fs::create_dir_all(dir);
            }
            if let Ok(text) = serde_json::to_string(&self.counts) {
                let _ = std::fs::write(path, text);
            }
        }
    }
}

fn path() -> Option<PathBuf> {
    crate::settings::data_dir().map(|dir| dir.join("history.json"))
}
