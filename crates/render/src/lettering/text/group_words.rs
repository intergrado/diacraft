//! The colour of a group's words on a theme of DiaCraft's own (for a group). A theme reaches few groups for their words, so they have the root style's black,
//! on whatever their members paint. A group that draws a figure of its own (a cube, a ribbon) and one that asks the theme for itself (a UML classifier, a BPMN task) have the theme's answer, which is
//! found for a fill of the group's own, and the second paints none. Where the one or the other does not read, the words are drawn in a colour that does.
//!
//! **What one sees under the words decides.** Places all over the letters are looked at, and at each the members from the topmost down, with the group's own figure in its place, until one hides
//! what lies behind it; the paper shows through the rest. A member's outline counts and not its frame, since each member of a picture may have the whole box of the group for its frame. The
//! colour is `calc`'s to choose ([`diacraft_calc::PageWords`]).
//!
//! **One function** for the letters that are drawn and for every reader that says what is drawn (`FaceReader::words_colour`): the answer of `shape.formatting`, the window and the clipboard. It
//! works the place of the words out of the cells and the characters, with the widths of common letters and no font, so that all of them say the same on every machine. Nothing is written to the drawing.
//!
//! **Cost.** A group is looked at once in a reading, and once for as long as the document does not change where a frame keeps its answers (`Cx::once`). One look visits at most [`look::MAX_MEMBERS`]
//! members and builds the outlines of those near the words, of at most [`look::MAX_ROWS`] rows. The limits are a group's own and not a frame's, so that a frame is the same on any number of threads.

mod lines;
mod look;
mod place;
mod words;

use diacraft_calc::{PageWords, Rgb, names_no_property};
use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, Owner, Resolved, RowKey, ShapeRef, ShapeType, SheetRef, Source};

use crate::cells::own_drawing::OwnDrawing;
use crate::cells::read::{Cx, Val, sheet_of};
use crate::cells::worked::Key;
use lines::Lines;
use look::Look;
use place::Place;
use words::Words;

/// The colour that the words of the shape at `at` whose `Color` cell is `addr` are drawn in **in place of the cell's**: `None` for all words but those of a group that nobody gave a colour, on a
/// page with a theme of DiaCraft's, where the root style's colour, or the theme's for a group that asks it, does not read.
pub(crate) fn colour(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> Option<Rgba> {
    let SheetRef::Shape(group) = at else { return None };
    let is_group = cx.res.shape(group).is_some_and(|shape| shape.kind == ShapeType::Group || !shape.children.is_empty());
    if !is_group {
        return None;
    }
    let found = cx.res.resolve(at, addr)?;
    let of_the_theme = names_no_property(&found);
    if !of_the_theme && !is_the_roots(cx, at, addr, &found) {
        return None;
    }
    let page = cx.page_words(&page_of(group.owner))?;
    // An address that no cell has: the answer is the group's and no cell's. The runs that ask the theme have one and the runs that do not have another.
    let key: Key = (at.clone(), CellAddr::in_section("Character", None, if of_the_theme { "ThemeColor" } else { "Color" }));
    let other = || {
        let own = if of_the_theme { cx.colour_at(at, addr).unwrap_or(Rgba::BLACK) } else { roots_colour(cx) };
        other_colour(cx, group, own, page).map_or(Val::Missing, Val::Color)
    };
    match cx.once(key, other) {
        Val::Color(colour) => Some(colour),
        _ => None,
    }
}

/// The colour that reads on what lies under the words of `group`, where `own` does not.
fn other_colour(cx: &Cx<'_, '_>, group: &ShapeRef, own: Rgba, page: PageWords) -> Option<Rgba> {
    let drawing = OwnDrawing::of(cx.num_or(&sheet_of(group), "DisplayMode", 2.0));
    if drawing == OwnDrawing::Hidden {
        return None;
    }
    // The walk of the page draws the members and says what of them it leaves out.
    let _quiet = cx.quietly();
    let own = Rgb { r: own.r, g: own.g, b: own.b };
    let mut look = Look::new(cx, group.owner, Words::of(cx, group).places(cx, group));
    look.at(group, drawing);
    let words = page.on(own, &look.grounds());
    (words != own).then(|| Rgba::rgb(words.r, words.g, words.b))
}

/// Whether nobody and no theme chose the colour in the cell: it is the root style's, found there or nowhere, or held as inherited with the root style's colour beside it, as a row of a formatted text
/// holds it.
fn is_the_roots(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr, found: &Resolved<'_>) -> bool {
    let of_the_root = |source: &Source| matches!(source, Source::Style { id: 0, .. } | Source::Default);
    of_the_root(&found.formula.source) && !found.reads_theme() && cx.colour_at(at, addr).unwrap_or(Rgba::BLACK) == roots_colour(cx)
}

/// The colour that the root style gives words.
fn roots_colour(cx: &Cx<'_, '_>) -> Rgba {
    cx.colour_at(&SheetRef::Style(0), &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")).unwrap_or(Rgba::BLACK)
}

/// The sheet of the page, or of the master, that holds a shape.
fn page_of(owner: Owner) -> SheetRef {
    match owner {
        Owner::Page(id) => SheetRef::Page(id),
        Owner::Master(id) => SheetRef::Master(id),
    }
}
