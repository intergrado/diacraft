//! What the face of a group of a flat drawing says of the group's words beside their rows: their margins and where they stand up and down in their block. They are on the style of the
//! face, so they are no data of the group's that a flat drawing cannot keep.

use std::borrow::Cow;
use std::collections::HashSet;

use diacraft_container::xml::{El, Node};

use super::usual_block::UsualBlock;
use super::{Gate, Steps};

/// The cells the style of a face says for the words on it.
pub(super) const SAID: [&str; 5] = ["TopMargin", "BottomMargin", "LeftMargin", "RightMargin", "VerticalAlign"];

/// Takes what their faces say out of the entries `made` of the groups with words on their faces, which `gate` found as it made them, and gives those groups.
pub(in crate::ext::docfile) fn left_out(made: &mut [(u32, El)], gate: &mut Gate<'_>) -> HashSet<u32> {
    let worded = std::mem::take(&mut gate.worded);
    for (_, entry) in made.iter_mut().filter(|(id, _)| worded.contains(id)) {
        without_said(entry, &[]);
    }
    worded
}

/// The entry `read` of a group of the file as `entry`, that of the same group of the model, is compared with it, and `None` when their attributes say another thing. A group with words on its face now
/// (`worded`) is compared without what the face says. One with none is compared with all of it, and for one whose face goes with this save that is what [`without_a_lost_face`] leaves.
pub(in crate::ext::docfile) fn read_beside<'e>(read: &'e El, entry: &El, worded: bool) -> Option<Cow<'e, El>> {
    if !super::same_data(read, entry) {
        return None;
    }
    if !worded {
        return Some(Cow::Borrowed(read));
    }
    let mut read = read.clone();
    without_said(&mut read, &[]);
    Some(Cow::Owned(read))
}

/// The entry `read` of a group of a package as `entry`, that of the same group of the model, is compared with it: where the group has words on a face, or had some (`worded`), without the cells that the
/// face says and the model has none of. A drawing that was only saved holds none of them, and one that was opened again has them as the file does: a margin of the model's own is data.
pub(in crate::ext::docfile) fn beside_the_model<'e>(read: &'e El, entry: &El, worded: bool) -> Cow<'e, El> {
    if !worded {
        return Cow::Borrowed(read);
    }
    let mut read = read.clone();
    without_said(&mut read, &said_by(entry));
    Cow::Owned(read)
}

/// The entry `read` of a group of the file as it is compared when its face goes with this save (`lost`): without what the face says, which goes with it. A margin that the model still has is
/// compared as any other data then, and refused at this save where nothing holds it, and not at the one after it.
pub(in crate::ext::docfile) fn without_a_lost_face(read: &El, lost: bool) -> Cow<'_, El> {
    if !lost {
        return Cow::Borrowed(read);
    }
    let mut read = read.clone();
    without_said(&mut read, &[]);
    Cow::Owned(read)
}

/// The entry of the group `id` of the model as it is compared with `read`, that of the same group of the file: without the margins, and the place up and down, that `read` has none of and that are what the
/// group has with no cell of its own (`usual`). A group that was read with words holds them as the face said them, and they stay on it when the words and the face are gone. They are no data then,
/// since the group looks the same without them. Any other margin is data.
pub(in crate::ext::docfile) fn without_the_usual<'e>(
    entry: &'e El,
    read: &El,
    (id, usual): (u32, &UsualBlock<'_>),
    steps: &mut Steps,
) -> Cow<'e, El> {
    let of_the_file = said_by(read);
    let mut is_usual = |name: &str| {
        let value = cells_of(entry)
            .find(|cell| cell.attr("N") == Some(name))
            .filter(|cell| is_said(cell))
            .and_then(|cell| cell.attr("V")?.parse::<f64>().ok());
        !of_the_file.contains(&name) && value.is_some_and(|value| usual.is(id, name, value, steps))
    };
    let stay: Vec<&str> = SAID.into_iter().filter(|name| !is_usual(name)).collect();
    if stay.len() == SAID.len() {
        return Cow::Borrowed(entry);
    }
    let mut entry = entry.clone();
    without_said(&mut entry, &stay);
    Cow::Owned(entry)
}

/// The cells directly under the sheets of `entry`.
fn cells_of(entry: &El) -> impl Iterator<Item = &El> {
    entry.elements().flat_map(El::elements)
}

/// The names of the [`SAID`] cells that `entry` holds.
fn said_by(entry: &El) -> Vec<&str> {
    cells_of(entry).filter_map(|cell| cell.attr("N")).filter(|name| SAID.contains(name)).collect()
}

/// Takes the cells a face says out of the sheet of `entry`, but for those named in `stay`, and the sheet when it holds nothing then.
fn without_said(entry: &mut El, stay: &[&str]) {
    entry.children.retain_mut(|node| {
        let Node::El(sheet) = node else { return true };
        if !sheet.name.ends_with(":sheet") {
            return true;
        }
        sheet.children.retain(|node| !matches!(node, Node::El(cell) if is_said(cell) && cell.attr("N").is_none_or(|name| !stay.contains(&name))));
        !sheet.children.is_empty()
    });
}

/// Whether `cell` is one of [`SAID`] with a value the style of a face says and a read gives back: a number with no formula and no error, and one of the three places for the place up and down.
fn is_said(cell: &El) -> bool {
    let Some(name) = cell.attr("N").filter(|name| SAID.contains(name)) else { return false };
    let plain = cell.name.ends_with(":Cell") && cell.children.is_empty() && cell.attr("F").is_none() && cell.attr("E").is_none();
    let value = cell.attr("V").and_then(|text| text.parse::<f64>().ok()).filter(|value| value.is_finite());
    plain && value.is_some_and(|value| name != "VerticalAlign" || [0.0, 1.0, 2.0].contains(&value))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/ext/docfile/groups_write/face_says/tests.rs"]
mod tests;
