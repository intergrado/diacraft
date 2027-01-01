//! The colors that a shape or a flow draws, through theme, style and master. A color is written when it is not the plain one (a white fill, a black line, black words) or
//! when the shape sets it itself, which one that states its whole look does not say. A gradient or a pattern gives its first color, and no fill and no line give nothing.

use diacraft_bpmn::write::model::Look;
use diacraft_doc::{Cell, CellAddr, Lookup, RowKey, ShapeRef, SheetRef};
use diacraft_render::with_face_reader;

use crate::bpmnfile::look::{body, holder};
use crate::draw::{Reader, first_char_row, first_section_paints, gradient_first, rgb_at, words_shown};

const WHITE: [u8; 3] = [255, 255, 255];
const BLACK: [u8; 3] = [0, 0, 0];

/// The cells of its look that every shape read from an `.odg` file holds. Other programs know no masters, so the file states the look of each shape whole, and what a shape holds is no sign that somebody
/// set it. A shape that holds only some of them has them from a person, so the list has the margins of the words too, which nobody sets to choose a color.
const WHOLE_LOOK: [&str; 10] = [
    "FillPattern",
    "FillForegnd",
    "LinePattern",
    "LineColor",
    "LineWeight",
    "VerticalAlign",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
];

/// The colors of the shape at `at`: the fill and the line of its body, and the color of its words. A connector (`is_line`) has no fill.
pub(super) fn of_shape(reader: &Reader<'_>, at: &ShapeRef, is_line: bool) -> Look {
    let body = body(reader, at);
    let sheet = SheetRef::Shape(body.clone());
    let paints = first_section_paints(reader, &body);
    let on = |pattern: &str, shown: bool| shown && reader.number(&sheet, pattern) != 0.0;
    let fill = (!is_line && on("FillPattern", paints.is_some_and(|(fill, _)| fill)))
        .then(|| painted(reader, &sheet, ("FillGradientEnabled", "FillGradient"), "FillForegnd"))
        .flatten();
    let line = on("LinePattern", paints.is_some_and(|(_, line)| line))
        .then(|| painted(reader, &sheet, ("LineGradientEnabled", "LineGradient"), "LineColor"))
        .flatten();
    let chosen = |cell: &str| sets(reader, &body, &CellAddr::direct(cell)) && !states_whole_look(reader, &body);
    Look {
        fill: fill.filter(|color| *color != WHITE || chosen("FillForegnd")),
        line: line.filter(|color| *color != BLACK || chosen("LineColor")),
        text: text(reader, &holder(reader, at)),
    }
}

/// The first color of the gradient in `section` when `enabled` says it shows, else the color of the cell `cell`.
fn painted(reader: &Reader<'_>, sheet: &SheetRef, (enabled, section): (&str, &str), cell: &str) -> Option<[u8; 3]> {
    let gradient = (reader.number(sheet, enabled) != 0.0).then(|| gradient_first(reader, sheet, section)).flatten();
    gradient.or_else(|| rgb_at(reader, sheet, &CellAddr::direct(cell)))
}

/// The color of the words of the shape at `at`, when it shows some.
fn text(reader: &Reader<'_>, at: &ShapeRef) -> Option<[u8; 3]> {
    if !words_shown(reader, at) {
        return None;
    }
    let row = first_char_row(reader, at);
    let addr = CellAddr::in_row("Character", None, RowKey::Ix(row), "Color");
    let sheet = SheetRef::Shape(at.clone());
    let found = reader.resolver().resolve_or_root(&sheet, &addr);
    // An automatic color is the one the words are drawn in, and the plain one is no choice of anybody's.
    if found.and_then(|found| found.value.cell).is_some_and(Cell::is_automatic_colour) {
        let drawn = with_face_reader(reader.doc(), |names| names.words_colour(at, row))?;
        return Some([drawn.r, drawn.g, drawn.b]).filter(|color| *color != BLACK);
    }
    let color = rgb_at(reader, &sheet, &addr)?;
    (color != BLACK || sets(reader, at, &addr)).then_some(color)
}

/// Whether the shape at `at` holds the cell at `addr` itself, not by its master.
fn sets(reader: &Reader<'_>, at: &ShapeRef, addr: &CellAddr) -> bool {
    let shape = reader.resolver().shape(at);
    shape.is_some_and(|shape| matches!(shape.sheet.lookup(addr), Lookup::Found(_)))
}

/// Whether the shape at `at` holds every cell of [`WHOLE_LOOK`] itself.
fn states_whole_look(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    WHOLE_LOOK.iter().all(|name| sets(reader, at, &CellAddr::direct(name)))
}
