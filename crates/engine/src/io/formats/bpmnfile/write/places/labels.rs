//! The label of a shape or an edge: the upright box round the words of its text block, on the elements whose text stands beside the figure and on any other whose block is not where
//! the master puts it, or, for a shape with no master, is not the whole of its box. The block of a flow is as large as the flow is, with no height on a level one: the box is that of the words.
//!
//! The bounds that a drawing keeps of a name (`User.bpmn_label_box`) are written where the block stands as the reader's rule puts it for them.

use diacraft_bpmn::model::Frame;
use diacraft_bpmn::write::model::Bounds;
use diacraft_doc::{Cell, FormulaSlot, ShapeRef, SheetRef};

use super::units::{Units, finite};
use crate::bpmnfile::look::holder;
use crate::bpmnfile::name_box::{self, NameBox, is_near};
use crate::bpmnfile::user_rows;
use crate::draw::{Reader, block_on_page, words_shown, words_size};
use crate::stencil::container::SUB_PROCESS_NAME_STRIP;

/// The cells that move a text block from where the master puts it.
const BLOCK_CELLS: [&str; 7] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// [`BLOCK_CELLS`] but the width, which the reader writes on a name that it wraps, one whose bounds it left unfollowed too.
const MOVING_CELLS: [&str; 6] = ["TxtPinX", "TxtPinY", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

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
    /// In the heading of a pool or a lane, along the side or the top of the box.
    Heading { at_the_side: bool },
}

/// The label of the shape at `at`, whose box is `shape`: none for one that shows no words, else one with the box of its words when they stand beside the figure, the block is moved from its
/// `usual` place or the drawing keeps the bounds of the name.
pub(super) fn of_shape(reader: &Reader<'_>, units: &Units, at: &ShapeRef, shape: &Bounds, usual: Usual) -> Option<Option<Bounds>> {
    let holder = holder(reader, at);
    if !words_shown(reader, &holder) {
        return None;
    }
    let names = NameBox::of(reader.doc(), &holder);
    let kept = names.as_ref().and_then(|names| kept(reader, units, (at, &holder), names, Some(usual)));
    let has_box = usual == Usual::Beside || kept.is_some() || is_moved(reader, units, &holder, usual, &BLOCK_CELLS);
    let measured = || {
        let words = boxed(units, words_of(names.as_ref(), block_on_page(reader, &holder)));
        match usual {
            Usual::Heading { at_the_side } => headed(shape, words, at_the_side),
            _ => beside(shape, words),
        }
    };
    Some(has_box.then(|| kept.unwrap_or_else(measured)))
}

/// The label of the connector at `at`: none for one that shows no words, else one with the box of its words, upright and unbroken as an opened flow has them, round the middle of its text
/// block. A block with a size that a person or a file gave it is the box itself, without its margins.
pub(super) fn of_line(reader: &Reader<'_>, units: &Units, at: &ShapeRef) -> Option<Option<Bounds>> {
    let holder = holder(reader, at);
    if !words_shown(reader, &holder) {
        return None;
    }
    let names = NameBox::of(reader.doc(), &holder);
    if let Some(kept) = names.as_ref().and_then(|names| kept(reader, units, (at, &holder), names, None)) {
        return Some(Some(kept));
    }
    let block = block_on_page(reader, &holder);
    let unbroken = names.as_ref().and_then(|names| names.unbroken(reader, &holder));
    let size = unbroken.filter(|_| follows_the_line(reader, &holder));
    let size = size.map(|(width, height)| (units.length(width), units.length(height)));
    Some(Some(size.map_or_else(|| boxed(units, words_of(names.as_ref(), block)), |size| round_the_middle(&boxed(units, block), size))))
}

/// The box of the words of the block with the corners `block`: the block itself for words that cannot be measured.
fn words_of(names: Option<&NameBox>, block: [(f64, f64); 4]) -> [(f64, f64); 4] {
    names.map_or(block, |names| names.words_in(block))
}

/// The bounds that the drawing keeps of the name of the figure or the connector at `at`, whose words `holder` has, when its block stands where the reader's rule puts it for them. A block that a
/// person moved or made another size counts instead. `usual` is where the figure's words stand when nobody moved them, `None` for a connector.
fn kept(reader: &Reader<'_>, units: &Units, (at, holder): (&ShapeRef, &ShapeRef), names: &NameBox, usual: Option<Usual>) -> Option<Bounds> {
    let ([x, y, width, height], is_left) = user_rows::label_box(reader, &SheetRef::Shape(at.clone()))?;
    let (corner_x, corner_y) = name_box::corner_of(reader, at);
    let drawn = |length: f64| units.in_drawing(length);
    let stands = if is_left {
        // The reader put the name where the master has it.
        usual.is_some_and(|usual| !is_moved(reader, units, holder, usual, &MOVING_CELLS))
    } else {
        let words = Frame { centre: (corner_x + drawn(x + width / 2.0), corner_y - drawn(y + height / 2.0)), size: (drawn(width), drawn(height)) };
        let under = usual.is_some() && name_box::stands_under(reader, at, &words);
        is_near(block_on_page(reader, holder), &names.block(&words, under), drawn(1.0))
    };
    if !stands {
        return None;
    }
    let (left, top) = units.point((corner_x, corner_y));
    let number = |number: f64| in_parts(finite(number) + A_HAIR);
    Some(Bounds { x: number(left + x), y: number(top + y), width: number(width), height: number(height) })
}

/// Whether the text block of the connector at `at` has no size of its own: it is as large as the connector, or as wide as the words are.
fn follows_the_line(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let Some(words) = words_size(reader.doc(), &sheet) else { return false };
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

/// `label` where it stands beside `shape` once a file has the shape's numbers, which are rounded: the words of an opened shape are placed under its figure by those, and the label is to be the same
/// when the file is saved again. It moves with the middle of the figure and with its lower edge.
fn beside(shape: &Bounds, label: Bounds) -> Bounds {
    let across = in_parts(shape.x) + in_parts(shape.width) / 2.0 - (shape.x + shape.width / 2.0);
    let down = in_parts(shape.y) + in_parts(shape.height) - (shape.y + shape.height);
    let number = |number: f64| in_parts(number + A_HAIR);
    Bounds { x: number(label.x + across), y: number(label.y + down), width: number(label.width), height: number(label.height) }
}

/// `label` where it stands in the heading of `shape` once a file has the shape's numbers: it keeps its margins from the left and upper edges, and along the heading it is as long as the box less
/// the margins at both ends. The middle of the box says nothing about where a heading stands.
fn headed(shape: &Bounds, label: Bounds, at_the_side: bool) -> Bounds {
    let number = |number: f64| in_parts(number + A_HAIR);
    let start = |edge: f64, at: f64| number(in_parts(edge) + (at - edge));
    let along = |length: f64, words: f64| number(in_parts(length) - (length - words));
    Bounds {
        x: start(shape.x, label.x),
        y: start(shape.y, label.y),
        width: if at_the_side { number(label.width) } else { along(shape.width, label.width) },
        height: if at_the_side { along(shape.height, label.height) } else { number(label.height) },
    }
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
fn is_moved(reader: &Reader<'_>, units: &Units, at: &ShapeRef, usual: Usual, cells: &[&str]) -> bool {
    let res = reader.resolver();
    let is_own = |cell: &Cell| !matches!(cell.formula, FormulaSlot::Inherit);
    let holds = res.shape(at).is_some_and(|shape| cells.iter().any(|name| shape.sheet.cell(name).is_some_and(is_own)));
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
