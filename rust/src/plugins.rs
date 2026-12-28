use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::Duration;

use serde_json::{json, Value};

const REPLY_TIMEOUT_MS: u64 = 1500;

pub struct Hit {
    pub title: String,
    pub subtitle: String,
    pub plugin: usize,
    pub params: Value,
}

pub struct Reply {
    pub generation: u64,
    pub hits: Vec<Hit>,
}

enum Msg {
    Query { generation: u64, text: String },
    Action { plugin: usize, params: Value },
}

pub struct Host {
    tx: Option<Sender<Msg>>,
    rx: Receiver<Reply>,
}

impl Host {
    pub fn start(dir: Option<PathBuf>) -> Host {
        let (reply_tx, reply_rx) = channel::<Reply>();
        match dir {
            Some(dir) => {
                let (tx, rx) = channel::<Msg>();
                thread::spawn(move || worker(dir, rx, reply_tx));
                Host {
                    tx: Some(tx),
                    rx: reply_rx,
                }
            }
            None => Host {
                tx: None,
                rx: reply_rx,
            },
        }
    }

    pub fn query(&self, generation: u64, text: &str) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Msg::Query {
                generation,
                text: text.to_string(),
            });
        }
    }

    pub fn action(&self, plugin: usize, params: Value) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(Msg::Action { plugin, params });
        }
    }

    pub fn poll(&self) -> Option<Reply> {
        self.rx.try_recv().ok()
    }
}

struct Plugin {
    name: String,
    keywords: Vec<String>,
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
}

impl Plugin {
    fn query(&mut self, text: &str) -> Option<Vec<Value>> {
        self.next_id += 1;
        let id = self.next_id;
        let request = json!({ "method": "query", "parameters": [text], "id": id });
        let line = format!("{}\n", request);
        if self.stdin.write_all(line.as_bytes()).is_err() {
            return None;
        }
        let _ = self.stdin.flush();

        loop {
            match self.lines.recv_timeout(Duration::from_millis(REPLY_TIMEOUT_MS)) {
                Ok(reply) => {
                    let value: Value = match serde_json::from_str(&reply) {
                        Ok(value) => value,
                        Err(_) => continue,
                    };
                    if value.get("id").and_then(Value::as_u64) != Some(id) {
                        continue;
                    }
                    return match value.get("result").and_then(Value::as_array) {
                        Some(results) => Some(results.clone()),
                        None => Some(Vec::new()),
                    };
                }
                Err(RecvTimeoutError::Timeout) => return None,
                Err(RecvTimeoutError::Disconnected) => return None,
            }
        }
    }

    fn action(&mut self, params: Value) {
        self.next_id += 1;
        let id = self.next_id;
        let request = json!({ "method": "action", "parameters": [params], "id": id });
        let line = format!("{}\n", request);
        let _ = self.stdin.write_all(line.as_bytes());
        let _ = self.stdin.flush();
    }
}

fn worker(dir: PathBuf, messages: Receiver<Msg>, replies: Sender<Reply>) {
    let mut plugins = load(&dir);

    while let Ok(message) = messages.recv() {
        match message {
            Msg::Query { generation, text } => {
                let mut hits: Vec<Hit> = Vec::new();
                for (index, plugin) in plugins.iter_mut().enumerate() {
                    let needle = match matched(&plugin.keywords, &text) {
                        Some(needle) => needle,
                        None => continue,
                    };
                    if let Some(results) = plugin.query(&needle) {
                        for value in results {
                            let title = value
                                .get("Title")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            if title.is_empty() {
                                continue;
                            }
                            let sub = value
                                .get("SubTitle")
                                .and_then(Value::as_str)
                                .unwrap_or_default()
                                .to_string();
                            let subtitle = if sub.is_empty() {
                                plugin.name.clone()
                            } else {
                                format!("{}  \u{00b7}  {}", plugin.name, sub)
                            };
                            let params = value
                                .get("JsonRPCAction")
                                .cloned()
                                .unwrap_or(Value::Null);
                            hits.push(Hit {
                                title,
                                subtitle,
                                plugin: index,
                                params,
                            });
                        }
                    }
                }
                let _ = replies.send(Reply { generation, hits });
            }
            Msg::Action { plugin, params } => {
                if let Some(target) = plugins.get_mut(plugin) {
                    target.action(params);
                }
            }
        }
    }

    for plugin in plugins.iter_mut() {
        let _ = plugin.child.kill();
    }
}

fn matched(keywords: &[String], text: &str) -> Option<String> {
    let trimmed = text.trim();
    let lower = trimmed.to_lowercase();
    for keyword in keywords {
        if keyword == "*" {
            return Some(trimmed.to_string());
        }
        let key = keyword.to_lowercase();
        if lower == key {
            return Some(String::new());
        }
        let prefix = format!("{} ", key);
        if lower.starts_with(&prefix) {
            return Some(trimmed[key.len()..].trim().to_string());
        }
    }
    None
}

fn load(dir: &Path) -> Vec<Plugin> {
    let mut out: Vec<Plugin> = Vec::new();
    let listing = match std::fs::read_dir(dir) {
        Ok(listing) => listing,
        Err(_) => return out,
    };

    for item in listing.filter_map(|entry| entry.ok()) {
        let path = item.path();
        if !path.is_dir() {
            continue;
        }
        let manifest = match std::fs::read_to_string(path.join("plugin.json")) {
            Ok(text) => text,
            Err(_) => continue,
        };
        let value: Value = match serde_json::from_str(&manifest) {
            Ok(value) => value,
            Err(_) => continue,
        };

        let language = value
            .get("Language")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_lowercase();
        let execute = value
            .get("ExecuteFileName")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if execute.is_empty() {
            continue;
        }

        let name = value
            .get("Name")
            .and_then(Value::as_str)
            .unwrap_or("Plugin")
            .to_string();

        let mut keywords: Vec<String> = Vec::new();
        if let Some(list) = value.get("ActionKeywords").and_then(Value::as_array) {
            for item in list {
                if let Some(keyword) = item.as_str() {
                    keywords.push(keyword.to_string());
                }
            }
        }
        if keywords.is_empty() {
            if let Some(keyword) = value.get("ActionKeyword").and_then(Value::as_str) {
                keywords.push(keyword.to_string());
            }
        }
        if keywords.is_empty() {
            continue;
        }

        let program = match language.as_str() {
            "python" => "python".to_string(),
            "executable" => path.join(&execute).to_string_lossy().to_string(),
            _ => continue,
        };

        let mut command = Command::new(&program);
        if language == "python" {
            command.arg(&execute);
        }
        command
            .current_dir(&path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        crate::launch::hide(&mut command);

        let mut child = match command.spawn() {
            Ok(child) => child,
            Err(_) => continue,
        };
        let stdin = match child.stdin.take() {
            Some(stdin) => stdin,
            None => {
                let _ = child.kill();
                continue;
            }
        };
        let stdout = match child.stdout.take() {
            Some(stdout) => stdout,
            None => {
                let _ = child.kill();
                continue;
            }
        };

        let (tx, rx) = channel::<String>();
        thread::spawn(move || {
            let reader = BufReader::new(stdout);
            for line in reader.lines() {
                match line {
                    Ok(line) => {
                        if line.trim().is_empty() {
                            continue;
                        }
                        if tx.send(line).is_err() {
                            break;
                        }
                    }
                    Err(_) => break,
                }
            }
        });

        out.push(Plugin {
            name,
            keywords,
            child,
            stdin,
            lines: rx,
            next_id: 0,
        });
    }

    out
}
