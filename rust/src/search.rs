use crate::history::History;
use crate::index::{Entry, Kind};
use crate::launch::Action;
use crate::ResultItem;

pub struct Engine {
    entries: Vec<Entry>,
}

impl Engine {
    pub fn new(entries: Vec<Entry>) -> Self {
        Engine { entries }
    }

    pub fn set_entries(&mut self, entries: Vec<Entry>) {
        self.entries = entries;
    }

    pub fn query(&self, text: &str, limit: usize, history: &History) -> Vec<(ResultItem, Action)> {
        if limit == 0 {
            return Vec::new();
        }
        let needle = text.trim().to_lowercase();
        let mut scored: Vec<(i64, usize)> = Vec::new();

        for (index, entry) in self.entries.iter().enumerate() {
            let base = if needle.is_empty() {
                0
            } else {
                match score(&entry.title, &needle) {
                    Some(value) => value,
                    None => continue,
                }
            };
            scored.push((base + history.boost(&entry.title) as i64, index));
        }

        scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        scored.truncate(limit);

        scored
            .into_iter()
            .map(|(_, index)| {
                let entry = &self.entries[index];
                let item = ResultItem {
                    title: entry.title.as_str().into(),
                    subtitle: entry.subtitle.as_str().into(),
                };
                (item, action_for(entry))
            })
            .collect()
    }
}

fn action_for(entry: &Entry) -> Action {
    match entry.kind {
        Kind::Command => Action::Run(entry.target.clone()),
        Kind::Url => Action::OpenUrl(entry.target.clone()),
        Kind::App | Kind::File => Action::Open(std::path::PathBuf::from(&entry.target)),
    }
}

fn score(haystack: &str, needle: &str) -> Option<i64> {
    let hay = haystack.to_lowercase();
    if hay == needle {
        return Some(10000);
    }
    if hay.starts_with(needle) {
        return Some(6000 - hay.len() as i64);
    }
    if hay
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word.starts_with(needle))
    {
        return Some(4000 - hay.len() as i64 / 4);
    }
    if let Some(position) = hay.find(needle) {
        return Some(3000 - position as i64);
    }
    subsequence(&hay, needle).map(|gaps| 1500 - gaps - hay.len() as i64 / 4)
}

fn subsequence(haystack: &str, needle: &str) -> Option<i64> {
    let mut gaps: i64 = 0;
    let mut matched: usize = 0;
    for current in haystack.chars() {
        if matched == needle.len() {
            break;
        }
        let wanted = needle.as_bytes()[matched] as char;
        if current == wanted {
            matched += 1;
        } else if matched > 0 {
            gaps += 1;
        }
    }
    if matched == needle.len() {
        Some(gaps)
    } else {
        None
    }
}
