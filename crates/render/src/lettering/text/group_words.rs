//! The colour of words that lie on other shapes, on a theme of DiaCraft's own: those of a group, of a member of a group and of an item of a container.
//!
//! **The words of a group** lie on its members. A theme reaches few groups for their words, so they have the root style's black,
//! on whatever their members paint. A group that draws a figure of its own (a cube, a ribbon) and one that asks the theme for itself (a UML classifier, a BPMN task) have the theme's answer, which is
//! found for a fill of the group's own, and the second paints none. Where the one or the other does not read, the words are drawn in a colour that does.
//!
//! **What one sees under the words decides.** Places all over the letters are looked at, and at each the members from the topmost down, with the group's own figure in its place, until one hides
//! what lies behind it; the paper shows through the rest. A member's outline counts and not its frame, since each member of a picture may have the whole box of the group for its frame. The
//! colour is `calc`'s to choose ([`diacraft_calc::PageWords`]).
//!
//! **The words of a member and of an item** that ask the theme lie on what is painted before them, where the shape has no fill of its own under them: a keyword beside the box that has the fill, an attribute
//! in the box of its class. The outermost group is looked at, and the lists and containers that hold the shape. A shape beside those, which the words only happen to lie on, does not count.
//! Where the theme's answer is too light for paper, the paper also counts if the shape hides it at fewer than half the places.
//!
//! **One function** for the letters that are drawn and for every reader that says what is drawn (`FaceReader::words_colour`): the answer of `shape.formatting`, the window and the clipboard. It
//! works the place of the words out of the cells and the characters, with the widths of common letters and no font, so that all of them say the same on every machine. Nothing is written to the drawing.
//!
//! **Cost.** A shape is looked at once in a reading, and once for as long as the document does not change where a frame keeps its answers (`Cx::once`). One look at a group visits at most
//! [`MAX_MEMBERS`](crate::cells::figures::MAX_MEMBERS) members and builds the outlines of those near the words, of at most [`MAX_ROWS`](crate::cells::figures::MAX_ROWS) rows. What lies behind the
//! members of one group is found once for all of them (`cells/figures.rs`). The limits are a group's own and not a frame's, so that a frame is the same on any number of threads.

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

const PAPER: Rgb = Rgb { r: 255, g: 255, b: 255 };

/// The colour drawn in place of the cell at `addr` on a page with a theme of DiaCraft's, where the theme's colour or a group's root style colour fails to read on the ground.
pub(crate) fn colour(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> Option<Rgba> {
    let SheetRef::Shape(shape) = at else { return None };
    let is_group = is_a_group(cx, at);
    let found = cx.res.resolve(at, addr)?;
    let of_the_theme = names_no_property(&found);
    if !of_the_theme && !(is_group && is_the_roots(cx, at, addr, &found)) {
        return None;
    }
    // An address that no cell has: the answer is the shape's and no cell's. The runs that ask the theme have one and the runs that do not have another.
    let key: Key = (at.clone(), CellAddr::in_section("Character", None, if of_the_theme { "ThemeColor" } else { "Color" }));
    let other = || {
        let Some(page) = cx.page_words(&page_of(shape.owner)) else { return Val::Missing };
        let own = if of_the_theme { cx.colour_at(at, addr).unwrap_or(Rgba::BLACK) } else { roots_colour(cx) };
        let may_lie_on_others = is_group || shape.path.len() > 1 || !cx.holders(at).is_empty();
        let count_paper = of_the_theme && !is_group && another(own, page, &[PAPER]).is_some();
        if !may_lie_on_others && !count_paper {
            return Val::Missing;
        }
        grounds(cx, shape, is_group, of_the_theme, (may_lie_on_others, count_paper))
            .and_then(|grounds| another(own, page, &grounds))
            .map_or(Val::Missing, Val::Color)
    };
    match cx.once(key, other) {
        Val::Color(colour) => Some(colour),
        _ => None,
    }
}

/// Whether most of the places under automatic letters are painted by their shape, or their ground cannot be found.
pub(super) fn lies_on_its_own_figure(cx: &Cx<'_, '_>, sheet: &SheetRef) -> bool {
    let SheetRef::Shape(shape) = sheet else { return true };
    let places = Words::of(cx, shape).drawn_places(cx, shape);
    places.is_empty() || Look::new(cx, shape.owner, places).lies_on_its_own_figure(shape)
}

/// Whether the sheet at `at` is a group's, whose words stand on its members.
pub(super) fn is_a_group(cx: &Cx<'_, '_>, at: &SheetRef) -> bool {
    let SheetRef::Shape(shape) = at else { return false };
    cx.res.shape(shape).is_some_and(|shape| shape.kind == ShapeType::Group || !shape.children.is_empty())
}

/// The colours seen under the words of `shape`, where the theme's answer may need another ground.
fn grounds(
    cx: &Cx<'_, '_>,
    shape: &ShapeRef,
    is_group: bool,
    of_the_theme: bool,
    (may_lie_on_others, count_paper): (bool, bool),
) -> Option<Vec<Rgb>> {
    // The walk of the page draws the shapes and says what of them it leaves out.
    let _quiet = cx.quietly();
    if !is_group {
        let words = Words::of(cx, shape);
        let places = if count_paper { words.drawn_places(cx, shape) } else { words.places(cx, shape) };
        let mut look = Look::new(cx, shape.owner, places);
        if look.stands_on_its_own_figure(shape, count_paper) {
            return None;
        }
        let behind = if may_lie_on_others { look.behind(shape)? } else { false };
        return (behind || count_paper).then(|| look.grounds());
    }
    let drawing = OwnDrawing::of(cx.num_or(&sheet_of(shape), "DisplayMode", 2.0));
    if drawing == OwnDrawing::Hidden {
        return None;
    }
    let mut look = Look::new(cx, shape.owner, Words::of(cx, shape).places(cx, shape));
    look.at(shape, drawing);
    if of_the_theme {
        // The group's own grounds still count where the earlier shapes could not be found.
        let _behind = look.behind(shape);
    }
    Some(look.grounds())
}

/// The colour that reads on `grounds`, where `own` does not.
fn another(own: Rgba, page: PageWords, grounds: &[Rgb]) -> Option<Rgba> {
    let own = Rgb { r: own.r, g: own.g, b: own.b };
    let words = page.on(own, grounds);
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
