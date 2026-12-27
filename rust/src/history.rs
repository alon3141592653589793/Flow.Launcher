use std::collections::HashMap;
use std::path::PathBuf;

pub struct History {
    counts: HashMap<String, u32>,
    limit: usize,
}

impl History {
    pub fn load(size: i64) -> Self {
        let counts = path()
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<HashMap<String, u32>>(&text).ok())
            .unwrap_or_default();
        let mut history = History {
            counts,
            limit: clamp_limit(size),
        };
        history.prune();
        history
    }

    /// "Remembered launches" in the Rust settings tab. 0 keeps nothing.
    pub fn set_limit(&mut self, size: i64) {
        self.limit = clamp_limit(size);
        self.prune();
        self.persist();
    }

    pub fn boost(&self, title: &str) -> i32 {
        let count = self.counts.get(title).copied().unwrap_or(0).min(20);
        count as i32 * 40
    }

    pub fn record(&mut self, title: &str) {
        let entry = self.counts.entry(title.to_string()).or_insert(0);
        *entry += 1;
        self.prune();
        self.persist();
    }

    /// Drops the least launched titles so history.json never grows past the limit.
    fn prune(&mut self) {
        if self.limit == 0 {
            self.counts.clear();
            return;
        }
        while self.counts.len() > self.limit {
            let weakest = self
                .counts
                .iter()
                .min_by_key(|(_, count)| **count)
                .map(|(title, _)| title.clone());
            match weakest {
                Some(title) => {
                    self.counts.remove(&title);
                }
                None => break,
            }
        }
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

fn clamp_limit(size: i64) -> usize {
    size.clamp(0, 2000) as usize
}

fn path() -> Option<PathBuf> {
    crate::settings::data_dir().map(|dir| dir.join("history.json"))
}
