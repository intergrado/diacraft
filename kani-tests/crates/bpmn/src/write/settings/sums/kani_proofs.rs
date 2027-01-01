//! What is written of settings is never past a limit, and no sum of it wraps.

use super::{Added, MAX_DECLARATIONS, MAX_FILE_BYTES, Measure, Sums};
use crate::limits::KEEP_LIMITS;

fn any_measure() -> Measure {
    Measure { bytes: kani::any(), items: kani::any(), depth: kani::any() }
}

/// The sum of `parts`, when it is at most `limit`.
fn within(parts: [usize; 4], limit: usize) -> Option<usize> {
    let [one, two, three, four] = parts;
    let sum = one.checked_add(two)?.checked_add(three)?.checked_add(four)?;
    (sum <= limit).then_some(sum)
}

/// Any setting after any others: it is taken when each sum is inside its limit, and then the sums are exact.
#[kani::proof]
fn a_setting_is_taken_when_every_sum_is_inside_its_limit() {
    let before = Sums { size: any_measure(), bytes: kani::any(), file: kani::any(), declarations: kani::any() };
    let added = Added { size: any_measure(), bytes: kani::any(), around: kani::any(), declarations: kani::any() };
    let at_root = kani::any();
    let after = before.with(&added, at_root, &KEEP_LIMITS);
    let bytes = within([before.bytes, added.bytes, at_root, 0], KEEP_LIMITS.written);
    let file = within([before.file, added.bytes, at_root, added.around], MAX_FILE_BYTES);
    let declarations = within([before.declarations, added.declarations, 0, 0], MAX_DECLARATIONS);
    let size = before.size.with(added.size, &KEEP_LIMITS);
    let exact = size.zip(bytes).zip(file.zip(declarations));
    assert!(after == exact.map(|((size, bytes), (file, declarations))| Sums { size, bytes, file, declarations }));
    kani::cover!(after.is_some_and(|after| after.bytes == KEEP_LIMITS.written && after.file == MAX_FILE_BYTES), "a file filled to its last byte");
    kani::cover!(after.is_none() && size.is_some(), "a setting that the drawing has room for and the file has not");
}
