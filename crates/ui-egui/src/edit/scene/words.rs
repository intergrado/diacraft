//! How the pointer takes a shape by its own block of words.

use diacraft_engine::doc::{CellAddr, RowKey, Shape, ShapeRef, SheetRef};

use super::fill::closed;
use super::item::box_of;
use super::read::ShapeParts;
use super::{Fill, Kind, Reach, Reading, look_number};
use crate::edit::geom::{P, inside_polygon};
use crate::edit::typing::text::shape_text;

/// What the pointer takes of a shape's own block of words.
#[derive(Default)]
pub(super) struct Words {
    /// The block, met where no shape's geometry is ([`Item::hit_text`](super::Item::hit_text)).
    pub(super) block: Option<[P; 4]>,
    /// The block as a path met as the geometry is.
    pub(super) solid: Option<Reach>,
}

/// What the pointer takes of the block of words of the shape at `sheet`, whose paths `read` holds. **A block that lies inside a path the page does not fill is nothing**, and the shape behind
/// takes the click there. Three such blocks take the shape, as its geometry would: the title of a container or a list, a block with a background of its own (`TextBkgnd`), and the words of a
/// shape that paints nothing, which are all that is seen of it. **A container or a list that draws lines and no box**, a phase of a flowchart, is taken by its title too, before the outline of
/// the list behind it.
pub(super) fn words_of(reading: &Reading<'_>, sheet: &SheetRef, read: &ShapeParts) -> Words {
    let Some(block) = read.own_block else { return Words::default() };
    let middle = block.iter().fold((0.0, 0.0), |at, corner| (at.0 + corner.0 / 4.0, at.1 + corner.1 / 4.0));
    let in_an_empty_path =
        read.outline.iter().zip(&read.filled).any(|(path, fill)| *fill == Fill::Open && closed(path) && inside_polygon(path, middle));
    if !in_an_empty_path {
        let titled = read.kind != Kind::Connector && lines_alone(&read.outline) && is_titled(reading, sheet);
        return Words { block: Some(block), solid: titled.then(|| box_of(&block)) };
    }
    let unseen = !read.painted.iter().any(|painted| *painted);
    if unseen || is_titled(reading, sheet) || has_background(reading, sheet) {
        return Words { block: Some(block), solid: Some(box_of(&block)) };
    }
    Words::default()
}

/// Whether nothing of the words the shape holds, its own or else its master's, is seen: `HideText` is on, or they are all blanks and their block has no background to be seen behind them.
pub(super) fn shows_no_words(reading: &Reading<'_>, at: &ShapeRef, shape: &Shape, sheet: &SheetRef) -> bool {
    if look_number(reading.res, reading.worked, sheet, "HideText", 0.0) != 0.0 {
        return true;
    }
    let blank = |shape: &Shape| shape_text(shape).chars().all(char::is_whitespace);
    let words_are_blank = match &shape.text {
        Some(_) => blank(shape),
        None => matches!(reading.res.master_step(at), Ok(Some(step)) if reading.res.shape(&step.shape).is_some_and(|master| blank(master))),
    };
    words_are_blank && !has_background(reading, sheet)
}

/// Whether the paths are lines, and none of them comes back to where it began.
fn lines_alone(outline: &[Vec<P>]) -> bool {
    outline.iter().any(|path| path.len() >= 2) && !outline.iter().any(|path| path.len() >= 3 && closed(path))
}

/// Whether the shape is a container or a list (`User.msvStructureType`), whose words are its title.
fn is_titled(reading: &Reading<'_>, sheet: &SheetRef) -> bool {
    let addr = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    text_at(reading, sheet, &addr).is_some_and(|kind| matches!(kind.trim(), "Container" | "List"))
}

/// Whether the block of words has a background of its own (`TextBkgnd`, as the renderer reads it): a colour, or a number that is neither 0 nor 255.
fn has_background(reading: &Reading<'_>, sheet: &SheetRef) -> bool {
    let Some(value) = text_at(reading, sheet, &CellAddr::direct("TextBkgnd")) else { return false };
    let value = value.trim();
    value.starts_with('#') || value.parse::<f64>().is_ok_and(|n| n != 0.0 && n != 255.0)
}

/// What the cell `addr` of the shape reads as a text, saved or worked out.
pub(super) fn text_at(reading: &Reading<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    let found = reading.res.resolve(sheet, addr)?;
    reading.worked.text_of(sheet, addr, &found)
}
