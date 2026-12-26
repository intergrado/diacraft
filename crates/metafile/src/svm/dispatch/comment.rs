//! The comments of a metafile: the only two that matter mark the older way a gradient was painted.

use super::next_action;
use crate::svm::cursor::Cursor;
use crate::svm::strings;

const BEGIN: &str = "XGRAD_SEQ_BEGIN";
const END: &str = "XGRAD_SEQ_END";

/// Whether the comment's name is the start of a gradient.
pub(super) fn begins_gradient(body: Cursor) -> bool {
    is_named(body, BEGIN)
}

/// Whether the comment's name is the end of a gradient.
pub(super) fn ends_gradient(body: Cursor) -> bool {
    is_named(body, END)
}

/// The index of the last action of the `count` at `rest` that ends a gradient.
pub(super) fn last_gradient_end(count: u32, mut rest: Cursor) -> Option<u32> {
    let mut last = None;
    for index in 0..count {
        let Some((kind, _, body)) = next_action(&mut rest) else { break };
        if kind == 512 && ends_gradient(body) {
            last = Some(index);
        }
    }
    last
}

fn is_named(mut body: Cursor, name: &str) -> bool {
    strings::name(&mut body).is_some_and(|found| found.eq_ignore_ascii_case(name))
}
