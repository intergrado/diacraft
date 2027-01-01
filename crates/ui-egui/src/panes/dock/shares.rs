//! The heights of the spaces of the dock, worked out from their shares. A space's share is a number beside 1.0, the share of an ordinary space: the dock's height is divided by the
//! shares, and a space that would be lower than the least height gets it.

/// A share as it is counted: one that is no positive number is an ordinary space's.
fn counted(share: f32) -> f32 {
    if share.is_finite() && share > 0.0 { share } else { 1.0 }
}

/// What a space of the share `share` gets of `left` points, which spaces with `free` shares together divide between them.
fn portion(left: f32, share: f32, free: f32) -> f32 {
    left * counted(share) / free
}

/// The height of each space in `room`, from their `shares`, none lower than `least` while the room holds that; else equal.
pub(super) fn heights(shares: &[f32], room: f32, least: f32) -> Vec<f32> {
    let n = shares.len();
    if n == 0 {
        return Vec::new();
    }
    if room < least * n as f32 {
        return vec![room / n as f32; n];
    }
    let mut out = vec![0.0; n];
    let mut fixed = vec![false; n];
    // Each pass gives the least height to the spaces that would be lower; no pass runs that fixes none.
    for _ in 0..n {
        let free: f32 = shares.iter().zip(&fixed).filter(|(_, f)| !**f).map(|(s, _)| counted(*s)).sum();
        let left = room - least * fixed.iter().filter(|f| **f).count() as f32;
        let mut again = false;
        for ((height, share), at_least) in out.iter_mut().zip(shares).zip(&mut fixed) {
            *height = if *at_least { least } else { portion(left, *share, free) };
            if !*at_least && *height < least {
                (*at_least, again) = (true, true);
            }
        }
        if !again {
            break;
        }
    }
    out
}

/// The heights after the border under space `at` moved by `by` points: what one gains the next gives up, and neither is left lower than `least`. `None` for no such border.
pub(super) fn moved(heights: &[f32], at: usize, by: f32, least: f32) -> Option<Vec<f32>> {
    let below = at.checked_add(1)?;
    let (above, under) = (*heights.get(at)?, *heights.get(below)?);
    let both = above + under;
    let least = least.min(both / 2.0);
    let new = (above + if by.is_finite() { by } else { 0.0 }).clamp(least, both - least);
    let mut out = heights.to_vec();
    if let Some(slot) = out.get_mut(at) {
        *slot = new;
    }
    if let Some(slot) = out.get_mut(below) {
        *slot = both - new;
    }
    Some(out)
}

/// The shares that give `heights` again, an ordinary space's being their average.
pub(super) fn shares_from(heights: &[f32]) -> Vec<f32> {
    let all: f32 = heights.iter().sum();
    if heights.is_empty() || !(all.is_finite() && all > 0.0) {
        return vec![1.0; heights.len()];
    }
    let average = all / heights.len() as f32;
    heights.iter().map(|h| h / average).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/dock/shares/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/ui-egui/src/panes/dock/shares/kani_proofs.rs"]
mod kani_proofs;
