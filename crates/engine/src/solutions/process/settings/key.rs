//! The key of an entry: a name made of its content, so that equal content has one key in every drawing. Nobody works a key out again to check it.

use diacraft_doc::stamp::{Digest, Stamp};
use diacraft_doc::{RawElement, RawNode};

use super::entry::KEY;

/// The first field of the stamp of an entry.
const DOMAIN: &str = "bpmn_settings";

/// The stamp of all that `entry` holds but its key, what this build does not know too, fed as `docs/diacraft-format.md` 3.17 says a tree is. The walk keeps its own stack.
pub(super) fn stamp(entry: &RawElement) -> Stamp {
    let mut digest = Digest::new(DOMAIN);
    open(&mut digest, entry, KEY);
    let mut stack = vec![entry.children.iter()];
    while let Some(nodes) = stack.last_mut() {
        match nodes.next() {
            Some(RawNode::Element(el)) => {
                open(&mut digest, el, "");
                stack.push(el.children.iter());
            }
            Some(RawNode::Text(text)) => {
                digest.text("t").text(text);
            }
            Some(RawNode::Comment(text)) => {
                digest.text("c").text(text);
            }
            Some(RawNode::Pi { target, data }) => {
                digest.text("p").text(target).text(data);
            }
            None => {
                digest.text("/");
                stack.pop();
            }
        }
    }
    digest.finish()
}

/// Feeds the name of `el`, the number of its attributes and each of them, but for the one called `left_out`.
fn open(digest: &mut Digest, el: &RawElement, left_out: &str) {
    let attrs = || el.attrs.iter().filter(|(name, _)| *name != left_out);
    let count = u64::try_from(attrs().count()).unwrap_or(u64::MAX);
    digest.text("<").text(&el.name).bytes(&count.to_le_bytes());
    for (name, value) in attrs() {
        digest.text(name).text(value);
    }
}

/// The key of the entry `nth` of those whose content has the stamp `text`, from 1: the stamp itself, and `-2`, `-3` and so on after it.
pub(super) fn nth(text: &str, nth: usize) -> String {
    if nth <= 1 { text.to_owned() } else { format!("{text}-{nth}") }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/solutions/process/settings/key/tests.rs"]
mod tests;
