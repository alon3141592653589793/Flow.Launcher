use crate::search::Action;

pub struct ProviderHit {
    pub title: String,
    pub subtitle: String,
    pub action: Action,
    /// Shown on the right of the row, like Flow Launcher's plugin name.
    pub source: &'static str,
}

mod calc;
mod system;
mod web;

pub fn query(text: &str) -> Vec<ProviderHit> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return Vec::new();
    }

    if let Some(command) = trimmed.strip_prefix('>') {
        let command = command.trim();
        if !command.is_empty() {
            return vec![ProviderHit {
                title: format!("Run: {}", command),
                subtitle: "Execute with cmd".to_string(),
                action: Action::Run(command.to_string()),
                source: "Command",
            }];
        }
    }

    let mut hits = Vec::new();
    hits.extend(calc::query(trimmed));
    hits.extend(web::query(trimmed));
    hits.extend(system::query(trimmed));
    hits
}
