//! Whether the paragraphs that stand in a picture's `draw:image` read as the words that its shape had (`picture_words`): a save makes its edit in each image that holds them.

use super::{View, local_name, read_chars, tokenize};
use crate::write::markup::scan::Kid;

/// Whether the paragraphs among `kids`, whose markup is in `bytes`, read as the paragraphs of `words`, one for one: what a retext of them asks of them.
pub(crate) fn reads_as(bytes: &[u8], kids: &[Kid], words: &[View]) -> bool {
    let any = |name: &str| -> Option<&'static str> { Some(local_name(name.split_once(':')?.1)) };
    let mut paragraphs = kids.iter().filter_map(|kid| match *kid {
        Kid::Para { open, empty, close_start, .. } => Some(if empty { (open.1, open.1) } else { (open.1, close_start) }),
        _ => None,
    });
    let all_read = words.iter().all(|view| {
        let read = paragraphs.next().and_then(|(from, to)| tokenize(bytes, from, to, &any));
        read.and_then(|(tokens, _)| read_chars(&tokens, view.chars.chars().count())).is_some_and(|read| read == view.chars)
    });
    all_read && paragraphs.next().is_none()
}
