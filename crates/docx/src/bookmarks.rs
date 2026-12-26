//! The bookmark of each heading that a link may go to: a name a Word document takes, one for each anchor.

use std::collections::{HashMap, HashSet};

use diacraft_report::{Anchor, Block, Outline, Report, TextKind};

/// The most characters of a bookmark's name.
const MAX_NAME: usize = 40;

/// The names of the bookmarks, by the anchor of their heading.
pub(crate) struct Bookmarks {
    names: HashMap<Anchor, String>,
    taken: HashSet<String>,
    /// The next number to try after a name that is taken, so that many alike names stay cheap.
    next: HashMap<String, u32>,
}

impl Bookmarks {
    /// The bookmarks of the headings of `report`: the listed ones as `outline` names them, and the others that have an anchor of their own.
    pub(crate) fn of(report: &Report, outline: &Outline) -> Bookmarks {
        let mut bookmarks = Bookmarks { names: HashMap::new(), taken: HashSet::new(), next: HashMap::new() };
        let mut listed = outline.entries().iter().peekable();
        for (at, block) in report.blocks().iter().enumerate() {
            let entry = listed.next_if(|entry| entry.block == at);
            let anchor = match (entry, block) {
                (Some(entry), _) => Some(&entry.anchor),
                (None, Block::Text { kind: TextKind::Heading { anchor, .. }, .. }) => anchor.as_ref(),
                (None, _) => None,
            };
            if let Some(anchor) = anchor {
                bookmarks.add(anchor);
            }
        }
        bookmarks
    }

    /// The name of the bookmark of `anchor`; none for an anchor no heading has.
    pub(crate) fn name(&self, anchor: &Anchor) -> Option<&str> {
        self.names.get(anchor).map(String::as_str)
    }

    fn add(&mut self, anchor: &Anchor) {
        if self.names.contains_key(anchor) {
            return;
        }
        let base = word_name(anchor.as_str());
        let name = if self.taken.contains(&base) { self.numbered(&base) } else { base };
        self.taken.insert(name.clone());
        self.names.insert(anchor.clone(), name);
    }

    /// `base` with a number behind it that no name has, within the length of a name.
    fn numbered(&mut self, base: &str) -> String {
        let number = self.next.entry(base.to_owned()).or_insert(2);
        loop {
            let tail = format!("_{number}");
            *number = number.saturating_add(1);
            let kept: String = base.chars().take(MAX_NAME.saturating_sub(tail.len())).collect();
            let name = format!("{kept}{tail}");
            if !self.taken.contains(&name) || *number == u32::MAX {
                return name;
            }
        }
    }
}

/// An anchor (letters, digits and hyphens) as a bookmark's name: letters, digits and underscores, a letter first, at most [`MAX_NAME`].
fn word_name(anchor: &str) -> String {
    let mut name: String = anchor.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    if !name.starts_with(|c: char| c.is_ascii_alphabetic()) {
        name.insert(0, 'a');
    }
    name.truncate(MAX_NAME);
    name
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/docx/src/bookmarks/tests.rs"]
mod tests;
