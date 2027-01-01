//! A topic's length: the words a reader sees, and the list of the topics that were longer than a topic may be.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_help::Topic;

use super::Tree;
use crate::pages::help::site_html;

/// The most words a topic may have, the words a reader sees.
pub(super) const MOST_WORDS: usize = 800;

/// The list of long topics, from the repository's root.
pub(super) const LONG_TOPICS: &str = "xtask/src/pages/help/check/long-topics.txt";

/// The topics a program writes: they are not held to a length.
const GENERATED_DIR: &str = "help/topics/generated/";

/// The number of words a reader sees in `topic`: the plain text of its blocks, not link targets, anchors, markup, code blocks or the words of pictures.
fn words(topic: &Topic) -> usize {
    let mut count = 0usize;
    for block in &topic.doc.blocks {
        for text in block.texts() {
            let plain = site_html::words(&text.spans);
            count = count.saturating_add(plain.split_whitespace().filter(|word| word.chars().any(char::is_alphanumeric)).count());
        }
    }
    count
}

/// The ids of the list of long topics, each with its line.
fn listed_ids(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.lines().enumerate().map(|(n, line)| (n + 1, line.trim())).filter(|(_, id)| !id.is_empty() && !id.starts_with('#'))
}

/// A topic has at most [`MOST_WORDS`] words. The topics that were longer when the check began to count stand on the list, which only gets shorter: a topic that
/// is short enough now is taken off, and a new topic is never added.
pub(super) fn check(tree: &Tree, topics: &[(String, Topic)], out: &mut Vec<String>) {
    let listed: Vec<(usize, &str)> = listed_ids(tree.long.as_deref().unwrap_or_default()).collect();
    let on_list: BTreeSet<&str> = listed.iter().map(|&(_, id)| id).collect();
    let mut counted: BTreeMap<&str, (&str, usize)> = BTreeMap::new();
    for (path, topic) in topics {
        if path.starts_with(GENERATED_DIR) {
            continue;
        }
        let n = words(topic);
        let id = topic.header.id.as_str();
        if n > MOST_WORDS && !on_list.contains(id) {
            out.push(format!("{path}: {n} words, and a topic has at most {MOST_WORDS}: shorten it, or split it"));
        }
        counted.insert(id, (path.as_str(), n));
    }
    for &(line, id) in &listed {
        match counted.get(id) {
            Some(&(_, n)) if n > MOST_WORDS => {}
            Some(&(_, n)) => out.push(format!("{LONG_TOPICS}:{line}: `{id}` has {n} words now: take it off the list")),
            None => out.push(format!("{LONG_TOPICS}:{line}: there is no topic `{id}` to count: take it off the list")),
        }
    }
}
