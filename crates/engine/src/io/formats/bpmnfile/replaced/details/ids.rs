//! Which ids that the new file lacks are missing there. The id of a resource, an event definition, a loop or a lane set is a detail only while something in the file names it.
//! So once the person took out all that did, the reading of the new file says nothing of the id, whether the file has it or not, and nothing is lost with it.

use std::collections::HashSet;

use diacraft_bpmn::model::Drawing;
use diacraft_container::xml::{El, Node};

use super::super::count;
use super::super::places::every_part;

/// The ids that are looked for, and those of them that something names.
struct Found<'i> {
    wanted: HashSet<&'i str>,
    named: HashSet<&'i str>,
    work: u64,
}

impl Found<'_> {
    fn word(&mut self, word: &str) {
        count(&mut self.work, word);
        if let Some(id) = self.wanted.get(word.trim()) {
            self.named.insert(*id);
        }
    }

    fn nodes(&mut self, nodes: &[Node]) {
        for node in nodes {
            match node {
                Node::El(element) => self.element(element),
                Node::Text(text) | Node::CData(text) => self.word(text),
                Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
    }

    /// Looks at `element` and all in it.
    fn element(&mut self, element: &El) {
        let mut open = vec![element];
        while let Some(element) = open.pop() {
            element.attrs.iter().for_each(|(_, value)| self.word(value));
            self.word(&element.text());
            open.extend(element.elements());
        }
    }
}

/// How many of `ids`, which the new file lacks, a whole value or a whole text in it still names, and how much work that took.
pub(super) fn named(ids: &[&str], new: &Drawing) -> (u64, u64) {
    if ids.is_empty() {
        return (0, 0);
    }
    let wanted: HashSet<&str> = ids.iter().copied().collect();
    let mut found = Found { wanted, named: HashSet::new(), work: 0 };
    for (_, part) in every_part(new) {
        part.attributes.iter().for_each(|(_, value)| found.word(value));
        found.nodes(&part.content);
        if let Some(details) = &part.details {
            found.element(details);
        }
    }
    let missing = ids.iter().filter(|id| found.named.contains(*id)).count();
    (u64::try_from(missing).unwrap_or(u64::MAX), found.work)
}
