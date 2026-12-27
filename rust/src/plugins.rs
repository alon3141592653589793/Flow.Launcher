use serde_json::Value;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant};

pub struct PluginHit {
    pub plugin: usize,
    pub title: String,
    pub subtitle: String,
    pub method: String,
    pub parameters: Vec<Value>,
}

struct Plugin {
    name: String,
    keyword: String,
    child: Child,
    stdin: ChildStdin,
    responses: Receiver<Value>,
    next_id: u64,
}

impl Plugin {
    fn send(&mut self, request: &Value) -> bool {
        let mut line = request.to_string();
        line.push('\n');
        if self.stdin.write_all(line.as_bytes()).is_err() {
            return false;
        }
        self.stdin.flush().is_ok()
    }

    fn receive(&mut self, id: u64, timeout: Duration) -> Option<Value> {
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.checked_duration_since(Instant::now())?;
            let value = self.responses.recv_timeout(remaining).ok()?;
            if value.get("id").and_then(|v| v.as_u64()) == Some(id) {
                return Some(value);
            }
        }
    }
}

impl Drop for Plugin {
    fn drop(&mut self) {
        let _ = self.child.kill();
    }
}

pub struct Host {
    plugins: Vec<Plugin>,
    loaded: bool,
    custom: String,
}

impl Host {
    pub fn new() -> Self {
        Host {
            plugins: Vec::new(),
            loaded: false,
            custom: String::new(),
        }
    }

    /// custom is the plugin folder from the Rust settings tab. Empty means
    /// the folder is detected from APPDATA / ProgramData.
    pub fn load(&mut self, custom: &str) {
        self.custom = custom.to_string();
        if self.loaded {
            return;
        }
        self.loaded = true;
        for dir in plugin_dirs(custom) {
            let entries = match std::fs::read_dir(&dir) {
                Ok(entries) => entries,
                Err(_) => continue,
            };
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();
                if !path.is_dir() {
                    continue;
                }
                if let Some(plugin) = start(&path) {
                    self.plugins.push(plugin);
                }
            }
        }
    }

    pub fn names(&self) -> Vec<String> {
        self.plugins.iter().map(|p| p.name.clone()).collect()
    }

    pub fn query(&mut self, text: &str) -> Vec<PluginHit> {
        let mut hits = Vec::new();
        if text.is_empty() {
            return hits;
        }
        let custom = self.custom.clone();
        self.load(&custom);

        for (index, plugin) in self.plugins.iter_mut().enumerate() {
            let needle = match keyword_query(&plugin.keyword, text) {
                Some(value) => value,
                None => continue,
            };

            let id = plugin.next_id;
            plugin.next_id += 1;
            let request = serde_json::json!({ "method": "query", "parameters": [needle], "id": id });
            if !plugin.send(&request) {
                continue;
            }
            let response = match plugin.receive(id, Duration::from_millis(600)) {
                Some(value) => value,
                None => continue,
            };
            let results = match response.get("result").and_then(|r| r.as_array()) {
                Some(results) => results,
                None => continue,
            };

            for result in results.iter().take(8) {
                let title = result
                    .get("Title")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                if title.is_empty() {
                    continue;
                }
                let subtitle = result
                    .get("SubTitle")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let action = result.get("JsonRPCAction");
                let method = action
                    .and_then(|a| a.get("method"))
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_string();
                let parameters = action
                    .and_then(|a| a.get("parameters"))
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                hits.push(PluginHit {
                    plugin: index,
                    title,
                    subtitle,
                    method,
                    parameters,
                });
            }
        }

        hits
    }

    pub fn execute(&mut self, index: usize, method: &str, parameters: Vec<Value>) {
        if method.is_empty() {
            return;
        }
        let plugin = match self.plugins.get_mut(index) {
            Some(plugin) => plugin,
            None => return,
        };
        let id = plugin.next_id;
        plugin.next_id += 1;
        let request = serde_json::json!({ "method": method, "parameters": parameters, "id": id });
        let _ = plugin.send(&request);
    }
}

fn plugin_dirs(custom: &str) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    let custom = custom.trim();
    if !custom.is_empty() {
        dirs.push(PathBuf::from(custom));
        return dirs;
    }
    if let Ok(appdata) = std::env::var("APPDATA") {
        dirs.push(PathBuf::from(appdata).join("FlowLauncher").join("Plugins"));
    }
    if let Ok(programdata) = std::env::var("ProgramData") {
        dirs.push(PathBuf::from(programdata).join("FlowLauncher").join("Plugins"));
    }
    dirs
}

fn keyword_query(keyword: &str, text: &str) -> Option<String> {
    let key = keyword.trim().to_lowercase();
    if key.is_empty() || key == "*" {
        return Some(text.to_string());
    }
    let lower = text.to_lowercase();
    if lower == key {
        return Some(String::new());
    }
    if lower.starts_with(&key) {
        let rest: String = text.chars().skip(key.chars().count()).collect();
        return Some(rest.trim().to_string());
    }
    None
}

fn start(dir: &Path) -> Option<Plugin> {
    let text = std::fs::read_to_string(dir.join("plugin.json")).ok()?;
    let config: Value = serde_json::from_str(&text).ok()?;

    let name = config.get("Name").and_then(|v| v.as_str()).unwrap_or("").to_string();
    if name.is_empty() {
        return None;
    }
    let language = config
        .get("Language")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_lowercase();
    let execute = config
        .get("ExecuteFileName")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    if execute.is_empty() {
        return None;
    }
    let keyword = config
        .get("ActionKeyword")
        .and_then(|v| v.as_str())
        .unwrap_or("*")
        .to_string();

    let mut command = match language.as_str() {
        "python" => {
            let mut command = Command::new("python");
            command.arg(&execute);
            command
        }
        "javascript" | "js" | "node" => {
            let mut command = Command::new("node");
            command.arg(&execute);
            command
        }
        "executable" => Command::new(dir.join(&execute)),
        _ => return None,
    };

    let mut child = command
        .current_dir(dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;

    let stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let (sender, responses): (Sender<Value>, Receiver<Value>) = channel();
    std::thread::spawn(move || {
        let reader = BufReader::new(stdout);
        for line in reader.lines() {
            let line = match line {
                Ok(line) => line,
                Err(_) => break,
            };
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(value) = serde_json::from_str::<Value>(trimmed) {
                if sender.send(value).is_err() {
                    break;
                }
            }
        }
    });

    Some(Plugin {
        name,
        keyword,
        child,
        stdin,
        responses,
        next_id: 1,
    })
}
