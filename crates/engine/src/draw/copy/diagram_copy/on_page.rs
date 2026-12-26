//! Where a shape and its parts stand on the page, and what they draw there: its turn, its path, its text block and the colours it draws, for a writer of a file that shows the
//! places of a drawing. Every point is in the page's drawing units, y up.

use diacraft_doc::{CellAddr, ShapeRef, SheetRef, TextPart};
use diacraft_geom::kurbo::{Affine, PathEl, Point, Size};

use super::outline::{self, RowBudget};
use super::shape::{Node, gradient_stops_of, paint_at};
use super::{line_path, text, unseen};
use crate::draw::read::{Pose, Reader};
use crate::draw::route::P;
use crate::draw::{line_glue, shown_parts_with, text_block_in_frame};

/// The most points one section of a connector's path is built of.
const MAX_POINTS: usize = 4_096;

/// The most `Geometry` rows read of one shape.
const MAX_ROWS: usize = 100_000;

/// The turn of the shape on the page, in radians counterclockwise from 0 to less than a whole turn, with its flips taken away: the turn a shape of a draw.io cell is written with.
pub(crate) fn turn_on_page(reader: &Reader<'_>, at: &ShapeRef) -> f64 {
    Node::of(at.clone()).turn(reader)
}

/// The corners of the shape's text block on the page, in the order of its own frame.
pub(crate) fn block_on_page(reader: &Reader<'_>, at: &ShapeRef) -> [P; 4] {
    let node = Node::of(at.clone());
    let sheet = node.sheet();
    corners_of_block(reader, &node, &sheet)
}

/// The corners of the text block of the shape of `node` on the page: the block's frame takes the flips of the shape and its groups together, as the picture's text does.
pub(super) fn corners_of_block(reader: &Reader<'_>, node: &Node, sheet: &SheetRef) -> [P; 4] {
    let (flip_x, flip_y) = node.frame_flips(reader);
    let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
    text_block_in_frame(reader.resolver(), reader.worked(), sheet, &frame, (false, false)).map(|p| node.to_page(reader, p))
}

/// The steps, on the page, of the path the one-dimensional shape at `at` draws from its begin to its end: without line jumps, rounded corners and marks of its ends. Empty for a shape
/// that draws none.
pub(crate) fn path_on_page(reader: &Reader<'_>, at: &ShapeRef) -> Vec<PathEl> {
    let node = Node::of(at.clone());
    let sheet = node.sheet();
    let rows = RowBudget::new(MAX_ROWS);
    let (sections, _) = outline::shown_for(reader, &sheet, &rows, false);
    let first = line_path::first_lined(&sections);
    let Some(section) = sections.get(first) else { return Vec::new() };
    if line_path::is_straight(&sections, reader.is_routed(&sheet))
        && let Some(route) = line_path::jumpless(reader, &node, &sheet, section)
    {
        return route.into_iter().enumerate().map(|(k, (x, y))| step_to(k, Point::new(x, y))).collect();
    }
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let (steps, _) = line_path::joined_run(&sections, first, size, MAX_POINTS);
    let to_page = frame_of(reader, &node);
    steps.into_iter().map(|step| to_page * step).collect()
}

/// A route's point `p` as the step at place `k`.
fn step_to(k: usize, p: Point) -> PathEl {
    if k == 0 { PathEl::MoveTo(p) } else { PathEl::LineTo(p) }
}

/// The map from the frame of the shape of `node` to the page.
fn frame_of(reader: &Reader<'_>, node: &Node) -> Affine {
    let at = |p: P| {
        let q = node.to_page(reader, p);
        Point::new(q.0, q.1)
    };
    let (o, x, y) = (at((0.0, 0.0)), at((1.0, 0.0)), at((0.0, 1.0)));
    Affine::new([x.x - o.x, x.y - o.y, y.x - o.x, y.y - o.y, o.x, o.y])
}

/// Whether the shape at `at` shows words: a character that is no blank, or a field, that the page draws.
pub(crate) fn words_shown(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let words = shown_parts_with(reader.worked(), at).iter().any(|part| match part {
        TextPart::Chars(chars) => !chars.trim().is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    });
    words && !unseen::words_unseen(reader, &Node::of(at.clone()))
}

/// The `Character` row of the first shown character of the shape at `at`, 0 where it names none.
pub(crate) fn first_char_row(reader: &Reader<'_>, at: &ShapeRef) -> u32 {
    let mut row = 0;
    for part in shown_parts_with(reader.worked(), at).iter() {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(chars) if chars.is_empty() => {}
            TextPart::Chars(_) | TextPart::Fld { .. } => break,
            _ => {}
        }
    }
    row
}

/// What names the shape at `at` in a summary: its name, or `Sheet.<ID>`.
pub(crate) fn name_in_summary(reader: &Reader<'_>, at: &ShapeRef) -> String {
    text::case_of(reader, at)
}

/// The shapes the two ends of the one-dimensional shape at `at` are glued to, the begin's first: what `said`, the `Connect` rows of its ends, names, and where they name nothing, the line
/// that its formulas hold an end on.
pub(crate) fn drawn_ends(reader: &Reader<'_>, at: &ShapeRef, [begin, end]: [Option<u32>; 2]) -> [Option<u32>; 2] {
    let sheet = SheetRef::Shape(at.clone());
    let held = |x: &str, y: &str| {
        let formula = |name: &str| reader.resolver().resolve(&sheet, &CellAddr::direct(name))?.formula.cell?.formula.text().map(str::to_owned);
        line_glue::held_on(&formula(x)?, &formula(y)?)
    };
    [begin.or_else(|| held("BeginX", "BeginY")), end.or_else(|| held("EndX", "EndY"))]
}

/// Whether the first shown `Geometry` section of the shape at `at` has a fill and whether it has a line; `None` for a shape that draws no section.
pub(crate) fn first_section_paints(reader: &Reader<'_>, at: &ShapeRef) -> Option<(bool, bool)> {
    let rows = RowBudget::new(MAX_ROWS);
    let (sections, _) = outline::shown_for(reader, &SheetRef::Shape(at.clone()), &rows, false);
    sections.first().map(|section| (!section.no_fill, !section.no_line))
}

/// The colour that the cell at `addr` of `sheet` draws, a theme's colour too.
pub(crate) fn rgb_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<[u8; 3]> {
    rgb(&paint_at(reader, sheet, addr)?)
}

/// The colour of the first stop of the gradient in the section `section` of `sheet`.
pub(crate) fn gradient_first(reader: &Reader<'_>, sheet: &SheetRef, section: &str) -> Option<[u8; 3]> {
    rgb(&gradient_stops_of(reader, sheet, section).into_iter().next()?.0)
}

/// `#RRGGBB` as its three parts.
fn rgb(text: &str) -> Option<[u8; 3]> {
    let hex = text.strip_prefix('#').filter(|hex| hex.len() == 6 && hex.is_ascii())?;
    let part = |from: usize| u8::from_str_radix(hex.get(from..from + 2)?, 16).ok();
    Some([part(0)?, part(2)?, part(4)?])
}
