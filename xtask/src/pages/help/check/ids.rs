//! Which topic an id names: its own, or the one that lists it in `aliases`. And that no two topics have one title.

use diacraft_help::Topic;
use std::collections::BTreeMap;

/// Which topic an id names: its own, or the one that lists it in `aliases`.
pub(super) struct Ids<'a> {
    pub(super) topics: &'a [(String, Topic)],
    pub(super) by_id: &'a BTreeMap<String, usize>,
    pub(super) aliases: BTreeMap<String, usize>,
}

impl Ids<'_> {
    pub(super) fn find(&self, id: &str) -> Option<&(String, Topic)> {
        self.by_id.get(id).or_else(|| self.aliases.get(id)).and_then(|&i| self.topics.get(i))
    }
}

/// Two topics may not have the same title: a reader cannot tell them apart.
pub(super) fn check_titles(topics: &[(String, Topic)], out: &mut Vec<String>) {
    let mut first: BTreeMap<String, &str> = BTreeMap::new();
    for (path, topic) in topics {
        let title = topic.header.title.trim().to_lowercase();
        if let Some(other) = first.get(&title) {
            out.push(format!("{path}: the title `{title}` is also the title of {other}: a reader cannot tell the two apart"));
        } else {
            first.insert(title, path.as_str());
        }
    }
}
