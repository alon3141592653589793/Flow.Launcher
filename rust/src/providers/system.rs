use super::ProviderHit;
use crate::search::Action;

struct Command {
    keyword: &'static str,
    title: &'static str,
    subtitle: &'static str,
    action: &'static str,
}

const COMMANDS: [Command; 7] = [
    Command { keyword: "shutdown", title: "Shut down", subtitle: "Turn off this PC", action: "shutdown" },
    Command { keyword: "restart", title: "Restart", subtitle: "Restart this PC", action: "restart" },
    Command { keyword: "logoff", title: "Sign out", subtitle: "Sign out of Windows", action: "logoff" },
    Command { keyword: "lock", title: "Lock", subtitle: "Lock this PC", action: "lock" },
    Command { keyword: "sleep", title: "Sleep", subtitle: "Put this PC to sleep", action: "sleep" },
    Command { keyword: "settings", title: "RustLauncher settings", subtitle: "Open the settings folder", action: "settings" },
    Command { keyword: "quit", title: "Quit RustLauncher", subtitle: "Close the launcher and its hotkey", action: "quit" },
];

pub fn query(text: &str) -> Vec<ProviderHit> {
    let needle = text.to_lowercase();
    if needle.len() < 2 || needle.contains(' ') {
        return Vec::new();
    }

    let mut hits = Vec::new();
    for command in COMMANDS.iter() {
        if command.keyword.starts_with(needle.as_str()) {
            hits.push(ProviderHit {
                title: command.title.to_string(),
                subtitle: command.subtitle.to_string(),
                action: Action::System(command.action),
                source: "System",
            });
        }
    }
    hits
}
