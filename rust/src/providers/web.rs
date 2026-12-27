use super::ProviderHit;
use crate::search::Action;

const ENGINES: [(&str, &str, &str); 5] = [
    ("g", "Google", "https://www.google.com/search?q="),
    ("bing", "Bing", "https://www.bing.com/search?q="),
    ("yt", "YouTube", "https://www.youtube.com/results?search_query="),
    ("wiki", "Wikipedia", "https://en.wikipedia.org/wiki/Special:Search?search="),
    ("gh", "GitHub", "https://github.com/search?q="),
];

const TLDS: [&str; 9] = ["com", "org", "net", "io", "dev", "co", "app", "ai", "il"];

pub fn query(text: &str) -> Vec<ProviderHit> {
    let mut parts = text.splitn(2, |c: char| c.is_whitespace());
    let head = parts.next().unwrap_or("").to_lowercase();
    let rest = parts.next().unwrap_or("").trim().to_string();

    let mut hits = Vec::new();

    if rest.is_empty() {
        if text.starts_with("http://") || text.starts_with("https://") {
            hits.push(ProviderHit {
                title: format!("Open {}", text),
                subtitle: "Open in your browser".to_string(),
                action: Action::Url(text.to_string()),
                source: "Web",
            });
        } else if looks_like_domain(text) {
            hits.push(ProviderHit {
                title: format!("Open https://{}", text),
                subtitle: "Open in your browser".to_string(),
                action: Action::Url(format!("https://{}", text)),
                source: "Web",
            });
        }
        return hits;
    }

    for (keyword, name, base) in ENGINES {
        if head == keyword {
            hits.push(ProviderHit {
                title: format!("{}: {}", name, rest),
                subtitle: format!("Search {} in your browser", name),
                action: Action::Url(format!("{}{}", base, encode(&rest))),
                source: "Web",
            });
        }
    }

    hits
}

fn looks_like_domain(text: &str) -> bool {
    if text.contains(' ') || text.contains('/') || !text.contains('.') {
        return false;
    }
    let tld = text.rsplit('.').next().unwrap_or("").to_lowercase();
    TLDS.contains(&tld.as_str()) && text.len() > tld.len() + 1
}

fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(*byte as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{:02X}", byte)),
        }
    }
    out
}
