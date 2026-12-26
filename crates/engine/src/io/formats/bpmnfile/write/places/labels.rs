//! The label of a shape or an edge: the upright box round its text block, on the elements whose text stands beside the figure and on any other whose block is not where the
//! master puts it, or, for a shape with no master, is not the whole of its box. The block of a flow is as large as the flow is, with no height on a level one: the box is that of the words.

use diacraft_bpmn::write::model::Bounds;
use diacraft_doc::{Cell, FormulaSlot, ShapeRef, SheetRef};

use super::units::{Units, finite};
use crate::bpmnfile::look::holder;
use crate::draw::{Reader, block_on_page, words_shown, words_size};
use crate::stencil::container::SUB_PROCESS_NAME_STRIP;

/// The cells that move a text block from where the master puts it.
const BLOCK_CELLS: [&str; 7] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// How far apart two places or two sizes may be that are one, in units.
const SAME_PLACE: f64 = 1e-6;

/// How far a text block may be from its usual place and be there: a unit has a thousand parts in a file, and another format rounds the numbers of a drawing too.
const AT_ITS_PLACE: f64 = 1.0 / PARTS;

/// How many parts of a unit a file says.
const PARTS: f64 = 1000.0;

/// What is added before a number is rounded that is worked out from the numbers of a file: a half of a part goes up each time, whatever its last digits are.
const A_HAIR: f64 = 1e-8;

/// Where the words of a shape stand when nobody moved them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Usual {
    /// Beside the figure, where no reader looks for them unless the file says the place.
    Beside,
    /// In the whole of the box.
    Inside,
    /// At the top of the box, as the name of a group and that of a sub-process that is drawn open.
    AtTheTop,
}

/// The label of the shape at `at`, whose box is `shape`: none for one that shows no words, else one with the box of its block when the words stand beside the figure or the block is moved from
/// its `usual` place.
pub(super) fn of_shape(reader: &Reader<'_>, units: &Units, at: &ShapeRef, shape: &Bounds, usual: Usual) -> Option<Option<Bounds>> {
    let holder = holder(reader, at);
    if !words_shown(reader, &holder) {
        return None;
    }
    let has_box = usual == Usual::Beside || is_moved(reader, units, &holder, usual);
    Some(has_box.then(|| beside(shape, boxed(units, block_on_page(reader, &holder)))))
}

/// The label of the connector at `at`: none for one that shows no words, else one with the box of its words, upright and unbroken as an opened flow has them, round the middle of its text
/// block. A block with a size that a person or a file gave it is the box itself.
pub(super) fn of_line(reader: &Reader<'_>, units: &Units, at: &ShapeRef) -> Option<Option<Bounds>> {
    let holder = holder(reader, at);
    if !words_shown(reader, &holder) {
        return None;
    }
    let block = boxed(units, block_on_page(reader, &holder));
    let words = words_size(reader.doc(), &SheetRef::Shape(holder.clone()));
    let size = words.filter(|size| follows_the_line(reader, &holder, *size)).map(|(width, height)| (units.length(width), units.length(height)));
    Some(Some(size.map_or(block, |size| round_the_middle(&block, size))))
}

/// Whether the text block of the connector at `at` has no size of its own: it is as large as the connector, or as wide as the words, which take `words`.
fn follows_the_line(reader: &Reader<'_>, at: &ShapeRef, words: (f64, f64)) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let is_one = |block: &str, line: &str, words: f64| {
        let [block, line] = [block, line].map(|cell| reader.number(&sheet, cell));
        [line, words].iter().any(|size| (block - size).abs() <= SAME_PLACE)
    };
    is_one("TxtWidth", "Width", words.0) && is_one("TxtHeight", "Height", words.1)
}

/// The box of `size` round the middle of `block`, with its corner and its size in thousandths of a unit each: a block put at the middle of the written box gives that box again.
fn round_the_middle(block: &Bounds, (width, height): (f64, f64)) -> Bounds {
    let (width, height) = (in_parts(width), in_parts(height));
    let start = |start: f64, length: f64, wanted: f64| in_parts(start + (length - wanted) / 2.0);
    Bounds { x: start(block.x, block.width, width), y: start(block.y, block.height, height), width, height }
}

/// `label` where it stands beside `shape` once a file has the shape's numbers, which are rounded: the words of an opened shape are placed by those, and the label is to be the same when the
/// file is saved again. The place and the size of the words are shares of the shape's sides, so the label moves and grows with them.
fn beside(shape: &Bounds, label: Bounds) -> Bounds {
    let (x, width) = along_a_side((shape.x, shape.width), (label.x, label.width));
    let (y, height) = along_a_side((shape.y, shape.height), (label.y, label.height));
    Bounds { x, y, width, height }
}

/// Where a label that runs `size` from `start` on one axis begins, and how far it runs, when the shape that runs `length` from `from` has the numbers of a file. A box is a unit long at least.
fn along_a_side((from, length): (f64, f64), (start, size): (f64, f64)) -> (f64, f64) {
    let share = in_parts(length) / length;
    let place = in_parts(from) + (start - from) * share;
    (in_parts(place + A_HAIR), in_parts(size * share + A_HAIR))
}

/// The number that a file has for `number`.
fn in_parts(number: f64) -> f64 {
    (number * PARTS).round() / PARTS
}

/// The upright box round `corners` on the plane.
fn boxed(units: &Units, corners: [(f64, f64); 4]) -> Bounds {
    let points = corners.map(|corner| units.point(corner));
    let [x0, y0, x1, y1] = points.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[x0, y0, x1, y1], p| {
        [x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1)]
    });
    Bounds { x: finite(x0), y: finite(y0), width: finite(x1 - x0), height: finite(y1 - y0) }
}

/// Whether the text block of the shape at `at` is moved: the shape holds a cell of the block itself, and not only what its master's formula comes to at the size of the shape. The block of a
/// shape with no master, which holds every cell of its own, is moved when it is not at its `usual` place, and so is a name that a reader puts at the top.
fn is_moved(reader: &Reader<'_>, units: &Units, at: &ShapeRef, usual: Usual) -> bool {
    let res = reader.resolver();
    let is_own = |cell: &Cell| !matches!(cell.formula, FormulaSlot::Inherit);
    let holds = res.shape(at).is_some_and(|shape| BLOCK_CELLS.iter().any(|name| shape.sheet.cell(name).is_some_and(is_own)));
    let has_master = matches!(res.master_step(at), Ok(Some(_)));
    let whole = boxed(units, reader.corners(at));
    let share = if usual == Usual::AtTheTop { SUB_PROCESS_NAME_STRIP } else { 1.0 };
    let place = Bounds { height: whole.height * share, ..whole };
    holds && (has_master && usual != Usual::AtTheTop || !is_one_box(&boxed(units, block_on_page(reader, at)), &place))
}

/// Whether two boxes have each side at one place.
fn is_one_box(a: &Bounds, b: &Bounds) -> bool {
    [(a.x, b.x), (a.y, b.y), (a.width, b.width), (a.height, b.height)].iter().all(|(a, b)| (a - b).abs() <= AT_ITS_PLACE)
}
