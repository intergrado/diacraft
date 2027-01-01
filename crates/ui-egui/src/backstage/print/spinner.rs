//! The two spinners of Custom Print, Pages and to: what a press of one of their buttons makes of the range.

/// Which of Custom Print's spinners is turned.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Spinner {
    From,
    To,
}

/// Custom Print's Pages and to after a press of a spinner's button (`up` or down), among `count` pages: each stays from 1 to `count` (a press
/// past an end changes nothing), Pages raised past to takes to with it, and to lowered under Pages takes Pages with it, so the range never runs
/// backwards. A range that ran backwards or past `count` before is put right by the press.
pub(crate) fn spin((from, to): (u32, u32), count: u32, which: Spinner, up: bool) -> (u32, u32) {
    let count = count.max(1);
    let (from, to) = (from.clamp(1, count), to.clamp(1, count));
    match (which, up) {
        (Spinner::From, true) => {
            let from = from.saturating_add(1).min(count);
            (from, to.max(from))
        }
        (Spinner::From, false) => {
            let from = from.saturating_sub(1).max(1);
            (from, to.max(from))
        }
        (Spinner::To, true) => {
            let to = to.saturating_add(1).min(count);
            (from.min(to), to)
        }
        (Spinner::To, false) => {
            let to = to.saturating_sub(1).max(1);
            (from.min(to), to)
        }
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/backstage/print/spinner/kani_proofs.rs"]
mod kani_proofs;
