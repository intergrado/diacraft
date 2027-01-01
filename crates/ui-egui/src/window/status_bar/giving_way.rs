//! Who gives way on the left of the status bar while a notice is on it, and in what order: the notice comes first.

/// The order in which the parts give way, the first one first.
const ORDER: [Part; 2] = [Part::Size, Part::Cell];

/// A part of the bar's left that gives its room to a notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    /// The size of the selection.
    Size,
    /// The place of the table cell whose words are typed.
    Cell,
}

/// The parts to leave out so that a notice `notice` points wide fits into `room` points beside `parts` (each part's width with the gap after it). When every part has given way and the
/// notice still does not fit, it is cut.
pub(crate) fn given_way(room: f32, notice: f32, parts: &[(Part, f32)]) -> Vec<Part> {
    let mut used = notice + parts.iter().map(|(_, width)| width).sum::<f32>();
    let mut left_out = Vec::new();
    for next in ORDER {
        if used <= room {
            break;
        }
        if let Some((part, width)) = parts.iter().find(|(part, _)| *part == next) {
            used -= width;
            left_out.push(*part);
        }
    }
    left_out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/status_bar/giving_way/tests.rs"]
mod tests;
