//! Where the letters of a text stand: at the places the action lists, spread over a width, or as their face has them.

use crate::model::{HAlign, Placement};

/// What an action says about the distances of its letters.
pub(super) enum Spacing {
    Natural,
    /// For each UTF-16 unit drawn, the distance from the start of the text to its end.
    Places(Vec<f64>),
    /// The width of the whole text; 0 for natural.
    Width(f64),
}

/// A character and where it lies among the UTF-16 units drawn.
#[derive(Clone, Copy)]
pub(super) struct Letter {
    pub c: char,
    pub from: usize,
    pub to: usize,
}

/// The characters of `units`; a half of a pair alone is U+FFFD.
pub(super) fn letters(units: &[u16]) -> Vec<Letter> {
    let mut from = 0;
    char::decode_utf16(units.iter().copied())
        .map(|c| {
            let to = from + c.as_ref().map_or(1, |c| c.len_utf16());
            let letter = Letter { c: c.unwrap_or('\u{FFFD}'), from, to };
            from = to;
            letter
        })
        .collect()
}

/// The runs to draw, each with its placement: `origin` is the point of the text in the frame and `along` the frame vector of one unit
/// of the baseline. A list of places that is too short makes a second run, which follows naturally.
pub(super) fn place(mut letters: Vec<Letter>, spacing: &Spacing, origin: [f64; 2], along: [f64; 2]) -> Vec<(Vec<Letter>, Placement)> {
    let at = |distance: f64| [origin[0] + along[0] * distance, origin[1] + along[1] * distance];
    let backwards = right_to_left(&letters);
    if let Spacing::Places(ends) = spacing {
        let covered = letters.iter().take_while(|l| l.to <= ends.len()).count();
        let end_of = |units: usize| units.checked_sub(1).and_then(|i| ends.get(i)).copied().unwrap_or(0.0);
        if backwards && covered == letters.len() && covered > 0 {
            // Each letter ends, on the right, where the ones read before it leave off.
            let whole = end_of(letters.last().map_or(0, |l| l.to));
            let origins = letters.iter().map(|l| at(whole - end_of(l.to))).collect();
            return vec![(letters, Placement::Origins(origins))];
        }
        if !backwards && covered > 0 {
            let rest = letters.split_off(covered);
            let origins = letters.iter().map(|l| at(end_of(l.from))).collect();
            let next = at(end_of(letters.last().map_or(0, |l| l.to)));
            let mut runs = vec![(letters, Placement::Origins(origins))];
            if !rest.is_empty() {
                runs.push((rest, Placement::Flow { origin: next, h_align: HAlign::Left }));
            }
            return runs;
        }
    }
    // A run that reads from right to left is set in the order it is seen.
    if backwards {
        letters.reverse();
    }
    let placement = match spacing {
        Spacing::Width(width) if *width > 0.0 && letters.len() > 1 => Placement::Fitted { origin, end: at(*width) },
        _ => Placement::Flow { origin, h_align: HAlign::Left },
    };
    vec![(letters, placement)]
}

/// Whether the first letter that has a direction is of a script written from right to left.
fn right_to_left(letters: &[Letter]) -> bool {
    letters
        .iter()
        .find(|l| l.c.is_alphabetic())
        .is_some_and(|l| matches!(u32::from(l.c), 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x1_0800..=0x1_0FFF | 0x1_E800..=0x1_EFFF))
}
