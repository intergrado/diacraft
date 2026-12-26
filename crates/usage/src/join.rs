//! A paragraph that goes on into the next pieces: the words of all of them, joined into one.

use crate::wide::is_wide;
use crate::{Entry, Joint, Lookup};

/// The words of the paragraph that begins `page`, with those of the pieces it goes on into, and how many pieces that is. Nothing and 0 when `page` begins with no paragraph.
pub(crate) fn paragraph(page: &[Entry], lookup: Lookup) -> (String, usize) {
    let mut words = String::new();
    let mut joint = None;
    let mut taken = 0;
    for entry in page {
        let Entry::Para { key, text, goes_on, .. } = *entry else { break };
        let part = lookup(key, text);
        match joint {
            Some(joint) => join(&mut words, joint, &part),
            None => words.push_str(&part),
        }
        taken += 1;
        joint = goes_on;
        if joint.is_none() {
            break;
        }
    }
    (words, taken)
}

/// `next` after `words`, with the blank or the line break of `joint` between them, but for two wide characters, which stand with nothing between.
fn join(words: &mut String, joint: Joint, next: &str) {
    let tight = words.chars().next_back().is_some_and(is_wide) && next.chars().next().is_some_and(is_wide);
    if !tight {
        words.push(match joint {
            Joint::Space => ' ',
            Joint::Line => '\n',
        });
    }
    words.push_str(next);
}
