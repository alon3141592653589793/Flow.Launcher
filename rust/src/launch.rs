use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

#[derive(Clone)]
pub enum Action {
    Open(PathBuf),
    Run(String),
    OpenUrl(String),
    Plugin { plugin: usize, params: serde_json::Value },
}

pub fn run(action: &Action, plugins: Option<&crate::plugins::Host>) {
    match action {
        Action::Open(path) => {
            let _ = open::that(path);
        }
        Action::OpenUrl(url) => {
            let _ = open::that(url);
        }
        Action::Run(command) => {
            let _ = shell(command);
        }
        Action::Plugin { plugin, params } => {
            if let Some(host) = plugins {
                host.action(*plugin, params.clone());
            }
        }
    }
}

fn shell(command: &str) -> std::io::Result<()> {
    let mut process = Command::new("cmd");
    process.arg("/C").arg(command);
    process
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide(&mut process);
    process.spawn().map(|_| ())
}

#[cfg(windows)]
pub fn hide(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    command.creation_flags(0x08000000);
}

#[cfg(not(windows))]
pub fn hide(_command: &mut Command) {}

#[allow(dead_code)]
pub fn copy_to_clipboard(text: &str) {
    if let Ok(mut child) = Command::new("clip").stdin(Stdio::piped()).spawn() {
        if let Some(stdin) = child.stdin.as_mut() {
            let _ = stdin.write_all(text.as_bytes());
        }
        let _ = child.wait();
    }
}
