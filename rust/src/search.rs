use crate::icons;
use crate::plugins::Host;
use crate::providers;
use crate::ResultItem;
use slint::Image;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use walkdir::WalkDir;

#[derive(Clone)]
pub enum Action {
    Open(PathBuf),
    Url(String),
    Run(String),
    System(&'static str),
    Copy(String),
    Plugin {
        plugin: usize,
        method: String,
        parameters: Vec<serde_json::Value>,
    },
}

struct Entry {
    title: String,
    subtitle: String,
    haystack: String,
    action: Action,
    source: &'static str,
}

pub struct Engine {
    entries: Vec<Entry>,
    last: Vec<Action>,
    last_titles: Vec<String>,
    history: crate::history::History,
    rank: bool,
    host: Rc<RefCell<Host>>,
}

impl Engine {
    pub fn new(host: Rc<RefCell<Host>>, rank: bool, history_size: i64) -> Self {
        Engine {
            entries: Vec::new(),
            last: Vec::new(),
            last_titles: Vec::new(),
            history: crate::history::History::load(history_size),
            rank,
            host,
        }
    }

    /// Rust settings tab: usage ranking and how much history is kept.
    pub fn configure(&mut self, rank: bool, history_size: i64) {
        self.rank = rank;
        self.history.set_limit(history_size);
    }

    pub fn prime(&mut self) {
        let mut roots: Vec<PathBuf> = Vec::new();
        if let Ok(appdata) = std::env::var("APPDATA") {
            roots.push(PathBuf::from(appdata).join("Microsoft/Windows/Start Menu/Programs"));
        }
        if let Ok(programdata) = std::env::var("ProgramData") {
            roots.push(PathBuf::from(programdata).join("Microsoft/Windows/Start Menu/Programs"));
        }
        for root in roots {
            for entry in WalkDir::new(&root).max_depth(4).into_iter().filter_map(|e| e.ok()) {
                let path = entry.path();
                let is_shortcut = path
                    .extension()
                    .map(|ext| ext.eq_ignore_ascii_case("lnk"))
                    .unwrap_or(false);
                if !is_shortcut {
                    continue;
                }
                if let Some(name) = path.file_stem().and_then(|s| s.to_str()) {
                    self.push(name, "Application", path.to_path_buf());
                }
            }
        }

        let mut file_roots: Vec<PathBuf> = Vec::new();
        if let Ok(profile) = std::env::var("USERPROFILE") {
            let base = PathBuf::from(profile);
            file_roots.push(base.join("Desktop"));
            file_roots.push(base.join("Downloads"));
            file_roots.push(base.join("Documents"));
        }

        let mut collected = 0usize;
        'outer: for root in file_roots {
            for entry in WalkDir::new(&root).max_depth(3).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file() {
                    continue;
                }
                let path = entry.path();
                if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                    let parent = path
                        .parent()
                        .and_then(|p| p.to_str())
                        .unwrap_or("")
                        .to_string();
                    self.push(name, &parent, path.to_path_buf());
                    collected += 1;
                    if collected > 12000 {
                        break 'outer;
                    }
                }
            }
        }
    }

    fn push(&mut self, title: &str, subtitle: &str, path: PathBuf) {
        let source = if path
            .extension()
            .map(|ext| ext.eq_ignore_ascii_case("lnk"))
            .unwrap_or(false)
        {
            "Application"
        } else {
            "File"
        };
        self.entries.push(Entry {
            title: title.to_string(),
            subtitle: subtitle.to_string(),
            haystack: title.to_lowercase(),
            action: Action::Open(path),
            source,
        });
    }

    pub fn query(&mut self, text: &str) -> Vec<ResultItem> {
        let needle = text.trim().to_lowercase();

        let mut items: Vec<ResultItem> = Vec::new();
        let mut actions: Vec<Action> = Vec::new();
        let mut titles: Vec<String> = Vec::new();

        for hit in providers::query(text.trim()) {
            titles.push(hit.title.clone());
            items.push(ResultItem {
                title: hit.title.as_str().into(),
                subtitle: hit.subtitle.as_str().into(),
                source: hit.source.into(),
                initial: initial_of(hit.source),
                icon: Image::default(),
            });
            actions.push(hit.action);
        }

        let plugin_names = self.host.borrow().names();
        let plugin_hits = self.host.borrow_mut().query(text.trim());
        for hit in plugin_hits {
            let source = plugin_names.get(hit.plugin).cloned().unwrap_or_default();
            titles.push(hit.title.clone());
            items.push(ResultItem {
                title: hit.title.as_str().into(),
                subtitle: hit.subtitle.as_str().into(),
                source: source.as_str().into(),
                initial: initial_of(&source),
                icon: Image::default(),
            });
            actions.push(Action::Plugin {
                plugin: hit.plugin,
                method: hit.method,
                parameters: hit.parameters,
            });
        }

        let mut scored: Vec<(i32, usize)> = Vec::new();
        for (index, entry) in self.entries.iter().enumerate() {
            let boost = if self.rank {
                self.history.boost(&entry.title)
            } else {
                0
            };
            if needle.is_empty() {
                // Flow Launcher opens with an empty box, not a listing of the whole index.
                continue;
            }
            if let Some(score) = score(&entry.haystack, &needle) {
                scored.push((score + boost, index));
            }
        }

        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored.truncate(12);

        for (_, index) in scored {
            let entry = &self.entries[index];
            titles.push(entry.title.clone());
            let icon = match &entry.action {
                Action::Open(path) => icons::for_path(path),
                _ => Image::default(),
            };
            items.push(ResultItem {
                title: entry.title.as_str().into(),
                subtitle: entry.subtitle.as_str().into(),
                source: entry.source.into(),
                initial: "".into(),
                icon,
            });
            actions.push(entry.action.clone());
        }

        self.last = actions;
        self.last_titles = titles;
        items
    }

    pub fn record(&mut self, index: usize) {
        if let Some(title) = self.last_titles.get(index).cloned() {
            self.history.record(&title);
        }
    }

    pub fn target_at(&self, index: usize) -> Option<Action> {
        self.last.get(index).cloned()
    }
}

/// The letter shown in the icon tile when a result has no file icon.
fn initial_of(text: &str) -> slint::SharedString {
    text.chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_default()
        .into()
}

fn score(haystack: &str, needle: &str) -> Option<i32> {
    if haystack.starts_with(needle) {
        return Some(1000 - haystack.len() as i32);
    }
    if let Some(position) = haystack.find(needle) {
        return Some(500 - position as i32);
    }
    let mut chars = haystack.chars();
    for wanted in needle.chars() {
        loop {
            match chars.next() {
                Some(current) if current == wanted => break,
                Some(_) => continue,
                None => return None,
            }
        }
    }
    Some(100 - haystack.len() as i32)
}
