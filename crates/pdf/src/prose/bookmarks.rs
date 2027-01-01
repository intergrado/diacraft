//! The bookmarks of a report's file: its listed headings with their numbers, as a tree.

use std::collections::BTreeMap;

use craft_pdf::write::backend as krilla;
use diacraft_report::{Anchor, Outline as Headings, Report};
use krilla::destination::XyzDestination;
use krilla::geom::Point;
use krilla::outline::{Outline, OutlineNode};

use super::lay::Place;
use crate::POINTS_PER_INCH;

/// The most characters of a bookmark.
const MOST_IN_BOOKMARK: usize = 1_000;

/// The bookmarks of `report`, whose headings stand where `places` says. A reader shows them open to the second level. A heading with no place gives none.
#[expect(clippy::cast_possible_truncation, reason = "a heading's place is on a sheet of A4 or Letter, at most 842 points down")]
pub(super) fn bookmarks(report: &Report, places: &BTreeMap<Anchor, Place>) -> Outline {
    let mut roots = Vec::new();
    // The headings that may still take a child, the outermost first, each with its level.
    let mut open: Vec<(u8, OutlineNode)> = Vec::new();
    for entry in Headings::of(report).entries() {
        let Some(place) = places.get(&entry.anchor) else { continue };
        while open.last().is_some_and(|(level, _)| *level >= entry.level) {
            close(&mut open, &mut roots);
        }
        let words: String =
            format!("{} {}", entry.number, entry.text).chars().take(MOST_IN_BOOKMARK).map(|c| if c.is_control() { ' ' } else { c }).collect();
        let at = Point::from_xy(0.0, (place.y * POINTS_PER_INCH) as f32);
        let node = OutlineNode::new(words, XyzDestination::new(place.sheet.saturating_sub(1), at)).with_open(open.is_empty());
        open.push((entry.level, node));
    }
    while !open.is_empty() {
        close(&mut open, &mut roots);
    }
    let mut outline = Outline::new();
    roots.into_iter().for_each(|node| outline.push_child(node));
    outline
}

/// Takes the innermost open heading and gives it to the one around it, or to the roots.
fn close(open: &mut Vec<(u8, OutlineNode)>, roots: &mut Vec<OutlineNode>) {
    let Some((_, node)) = open.pop() else { return };
    match open.last_mut() {
        Some((_, parent)) => parent.push_child(node),
        None => roots.push(node),
    }
}
