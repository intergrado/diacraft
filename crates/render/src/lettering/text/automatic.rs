//! The colour that letters are drawn in where no cell chose one: an automatic colour ([`diacraft_doc::Cell::is_automatic_colour`]) is black or white by what the words stand on,
//! and the words of a group on a theme of DiaCraft's own take a colour that reads (`group_words.rs`).
//!
//! **The ground is what is drawn under the words**: the background of the text block, else the fill of the shape, else the white page. A fill counts by its cells: one colour, the middle of the first
//! and the last colour of a gradient, the middle of the two colours of a pattern, and what is see-through of it as white. A fill that nothing of the shape paints (a line's, an open path's) does not
//! count, nor does a hatch or a picture that an OpenDocument file has and DiaCraft keeps without drawing it, nor another shape below: so no words are white on white paper.
//!
//! Nothing is written to the drawing, so the letters follow the fill whatever changes it. **One function** for the letters that are drawn and for every reader that says what is drawn
//! (`FaceReader::words_colour`). A shape is looked at once for as long as the document does not change (`Cx::once`).

use diacraft_color::{Rgba, letters_on, middle_of, over_white};
use diacraft_doc::{CellAddr, SheetRef};
use diacraft_geom::combined_fill;
use kurbo::{Shape as _, Size};

use super::group_words;
use crate::cells::geometry;
use crate::cells::read::{Cx, Val};
use crate::cells::style::{FillLook, Looks};

/// The most rows of outlines that are built to see whether a line paints a fill.
const MAX_ROWS: usize = 4_096;

/// The colour that the letters of the sheet at `at` whose `Color` cell is `addr` are drawn in **in place of the cell's**: `None` where the cell says it.
pub(crate) fn drawn_colour(cx: &Cx<'_, '_>, at: &SheetRef, addr: &CellAddr) -> Option<Rgba> {
    if let Some(colour) = group_words::colour(cx, at, addr) {
        return Some(colour);
    }
    let found = cx.res.resolve_or_root(at, addr)?;
    if !found.value.cell?.is_automatic_colour() || cx.needs_working_out(at, addr, &found) {
        return None;
    }
    // An address that no cell has: the answer is the shape's, for all its runs.
    let key = (at.clone(), CellAddr::in_section("Character", None, "AutomaticColor"));
    match cx.once(key, || Val::Color(on_the_ground(cx, at))) {
        Val::Color(colour) => Some(colour),
        _ => None,
    }
}

/// The background of the text block of the sheet at `at` and how see-through it is, where it has one.
pub(super) fn block_ground(cx: &Cx<'_, '_>, at: &SheetRef) -> Option<(Rgba, f64)> {
    match cx.val(at, &CellAddr::direct("TextBkgnd")) {
        // A colour as `#RRGGBB` is itself: the "plus one" of Learn's formula is not in the value.
        Val::Color(c) => Some((c, cx.num(at, "TextBkgndTrans"))),
        // 0 and 255 say none. Any other number is a colour of the table, **one less than the number** (our rule):
        // Learn's "plus one" makes 1 the table's first colour, so 2, the number files hold, is white and not the red of `vColor`'s index 2.
        // **The one number to change, if a render disagrees:** read `n` for `n - 1.0`.
        Val::Num(n) if n != 0.0 && n != 255.0 => Some((cx.indexed_colour(n - 1.0), cx.num(at, "TextBkgndTrans"))),
        _ => None,
    }
}

/// Black or white, by what the words of the shape at `at` stand on.
fn on_the_ground(cx: &Cx<'_, '_>, at: &SheetRef) -> Rgba {
    // The walk of the page draws the shape and says what of it it leaves out.
    let _quiet = cx.quietly();
    if let Some((colour, trans)) = block_ground(cx, at).filter(|(_, trans)| *trans < 1.0) {
        return letters_on(over_white(colour, 1.0 - trans));
    }
    let fill = Looks::fill(cx, at, None, &|| String::from("the ground of automatic letters"));
    let letters = one_colour(cx, at, &fill).map_or(Rgba::BLACK, letters_on);
    // On a fill that is not drawn the words stand on the page, which has black letters as a light fill has.
    if letters == Rgba::BLACK || paints(cx, at) { letters } else { Rgba::BLACK }
}

/// The one colour that a fill counts as, `None` for no fill.
fn one_colour(cx: &Cx<'_, '_>, at: &SheetRef, fill: &FillLook) -> Option<Rgba> {
    let opacity = |name: &str| 1.0 - cx.num(at, name);
    let (colour, opacity) = match fill {
        FillLook::None => return None,
        FillLook::Solid(colour) | FillLook::Custom { fore: colour, .. } => (*colour, opacity("FillForegndTrans")),
        FillLook::Pattern { fore, back, .. } => (middle_of(*fore, *back), f64::midpoint(opacity("FillForegndTrans"), opacity("FillBkgndTrans"))),
        FillLook::Gradient(spec) => {
            let (first, last) = (spec.stops.first()?.color, spec.stops.last()?.color);
            (middle_of(first, last), 1.0 - f64::midpoint(first.transparency(), last.transparency()))
        }
    };
    Some(over_white(colour, opacity))
}

/// Whether the shape at `at` paints its fill: a path of it that shows is filled. The path of a line is looked at too, since a straight one encloses nothing and paints none.
fn paints(cx: &Cx<'_, '_>, at: &SheetRef) -> bool {
    let Some(sections) = cx.res.effective_sections(at, "Geometry") else { return false };
    let off = |ix: Option<u32>, name: &str| !cx.flag_at(at, &CellAddr::in_section("Geometry", ix, name), false);
    if !sections.iter().any(|section| off(section.ix, "NoFill") && off(section.ix, "NoShow")) {
        return false;
    }
    if !cx.num_or(at, "BeginX", f64::NAN).is_finite() {
        return true;
    }
    let size = Size::new(cx.num(at, "Width"), cx.num(at, "Height"));
    let Some(built) = geometry::build(cx, at, size, MAX_ROWS, &|| String::from("the outline of a line")) else { return false };
    let outline = combined_fill(built.sections.iter().map(|section| (&section.fill, section.flags)));
    outline.area().abs() > f64::EPSILON
}
