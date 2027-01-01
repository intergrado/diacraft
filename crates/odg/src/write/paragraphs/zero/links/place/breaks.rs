//! Where each link stands when an edit of a text put in or took out line breaks alone.

use super::super::super::MEMORY_WORDS;
use super::{Found, Texts};

/// Puts in `found` each link of `changed`, which stand in the stretch `(lo, hi)` of the old text, when that stretch and the matching one of the new text differ by paragraph breaks alone: says
/// whether it did. `steps` counts the characters looked at.
pub(super) fn placed_by_breaks(
    texts: &Texts,
    old: &str,
    new: &str,
    (lo, hi): (usize, usize),
    changed: &[Found],
    found: &mut Vec<Found>,
    steps: &mut u64,
) -> Result<bool, &'static str> {
    let new_hi = texts.counted_from_end(hi);
    let (old_span, new_span) = (hi.saturating_sub(lo), new_hi.saturating_sub(lo));
    if changed.iter().any(|link| link.from < lo || link.to > hi) {
        return Ok(false);
    }
    let mut placed: Vec<Found> = Vec::new();
    placed.try_reserve_exact(changed.len()).map_err(|_| MEMORY_WORDS)?;
    let mut old_chars = old.chars().skip(lo).take(old_span).peekable();
    let mut new_chars = new.chars().skip(lo).take(new_span).peekable();
    let (mut old_at, mut new_at, mut looked) = (lo, lo, 0u64);
    let (mut next, mut open) = (0usize, None);
    loop {
        let (old_c, new_c) = (old_chars.peek().copied(), new_chars.peek().copied());
        let (took_old, took_new) = match (old_c, new_c) {
            (None, None) => break,
            (Some(a), Some(b)) if a == b => {
                old_chars.next();
                new_chars.next();
                looked = looked.saturating_add(2);
                (true, true)
            }
            (Some('\n'), _) => {
                old_chars.next();
                looked = looked.saturating_add(1);
                (true, false)
            }
            (_, Some('\n')) => {
                new_chars.next();
                looked = looked.saturating_add(1);
                (false, true)
            }
            _ => {
                let peeked = if old_c.is_some() { 1u64 } else { 0 };
                let peeked = peeked.saturating_add(if new_c.is_some() { 1 } else { 0 });
                *steps = steps.saturating_add(looked.saturating_add(peeked));
                return Ok(false);
            }
        };
        if took_old && open.is_none() && changed.get(next).is_some_and(|link| link.from == old_at) {
            open = Some((next, new_at));
        }
        if took_old {
            old_at = old_at.saturating_add(1);
        }
        if took_new {
            new_at = new_at.saturating_add(1);
        }
        if took_old
            && let Some((at, start)) = open
            && let Some(link) = changed.get(at).filter(|link| link.to == old_at)
        {
            placed.push(Found { from: start, to: new_at, ..*link });
            next = at.saturating_add(1);
            open = None;
        }
    }
    *steps = steps.saturating_add(looked);
    if open.is_some() || placed.len() != changed.len() {
        return Ok(false);
    }
    found.try_reserve(placed.len()).map_err(|_| MEMORY_WORDS)?;
    found.extend(placed);
    Ok(true)
}
