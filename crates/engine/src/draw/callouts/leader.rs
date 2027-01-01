//! The end of a callout's leader (`docs/commands/containers.md`): which callouts have one that DiaCraft moves, how it is written when a
//! callout is tied and untied, and the drag of a handle that stands on it.
//!
//! BPMN's Text Annotation is told by its category and by its yellow handle, which
//! is bound to the end. The note of an older drawing and that of another program have the category and no such handle: they are tied as before, and
//! nothing is written into their figure.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, Resolver, RowKey, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Value};

use super::callout_fields::MARK_ROW;
use super::{effective_user_text, style_of, tie, untie};
use crate::draw::Problem;
use crate::draw::obstacle::{MEMBERS, PLACEABLE};
use crate::draw::read::Reader;
use crate::draw::routable::OBJ_TYPE;
use crate::draw::route::P;
use crate::stencil::hooks::inside;
use crate::stencil::{TIP_X, free_tip_cells, length_formula, plain, tied_tip_cells};

/// The category of BPMN's Text Annotation, and the row of its yellow handle.
const NOTE: &str = "Text Annotation";
const NOTE_HANDLE: &str = "Association";

/// The `User` row that hides the leader of a note.
const HIDE_ROW: &str = "HideLeader";

/// A write into a callout.
type Edit = (SheetRef, CellAddr, CellEdit);

/// Whether DiaCraft keeps the end of the shape's leader in `Scratch` row 0: a callout of the gallery, a data callout or a BPMN note.
pub(in crate::draw) fn holds_tip(doc: &Document, at: &ShapeRef, shape: &Shape) -> bool {
    style_of(shape).is_some() || effective_user_text(doc, at, MARK_ROW).is_some() || is_note(doc, at)
}

/// The cell `cell` of the end.
pub(in crate::draw) fn tip_addr(cell: &str) -> CellAddr {
    CellAddr::in_row("Scratch", None, RowKey::Ix(0), cell)
}

/// The cells of the end of the callout at `at` when it is tied to nothing, at `place` in its own frame. They are numbers, but a note's end is told from its pin: the pin stays where it is
/// while the words make the note higher, and the end with it.
pub(in crate::draw) fn free_cells(reader: &Reader<'_>, at: &ShapeRef, place: P) -> [(&'static str, Cell); 5] {
    let cells = free_tip_cells(place);
    if !is_note(reader.doc(), at) {
        return cells;
    }
    let sheet = SheetRef::Shape(at.clone());
    let from = |pin: &str, value: f64| {
        let away = value - reader.number(&sheet, pin);
        length_formula(&format!("{pin}{}{} in", if away < 0.0 { "-" } else { "+" }, away.abs()), value)
    };
    cells.map(|(name, cell)| match name {
        "X" => (name, from("LocPinX", place.0)),
        "Y" => (name, from("LocPinY", place.1)),
        _ => (name, cell),
    })
}

/// The writes that put the end of the callout at `at` at the edge of the shape it is tied to and show its leader. None for a callout whose end DiaCraft does not hold.
pub(super) fn tied_writes(doc: &Document, at: &ShapeRef) -> Vec<Edit> {
    if !doc.shape(at).is_some_and(|shape| holds_tip(doc, at, shape)) {
        return Vec::new();
    }
    let sheet = SheetRef::Shape(at.clone());
    let ends = tied_tip_cells().into_iter().map(|(name, cell)| (sheet.clone(), tip_addr(name), CellEdit::Cell(cell)));
    ends.chain(shown(&Reader::new(doc), &sheet)).collect()
}

/// The writes that leave the end of the callout at `at`, which is tied to nothing, where it is, or put it at the place `put` of the parent's frame and show its leader.
pub(super) fn free_writes(reader: &Reader<'_>, at: &ShapeRef, put: Option<P>) -> Vec<Edit> {
    let sheet = SheetRef::Shape(at.clone());
    let place = match put {
        Some(place) => reader.pose(&sheet).down(place),
        None => (reader.addr_number(&sheet, &tip_addr("X")), reader.addr_number(&sheet, &tip_addr("Y"))),
    };
    let ends = free_cells(reader, at, place).into_iter().map(|(name, cell)| (sheet.clone(), tip_addr(name), CellEdit::Cell(cell)));
    ends.chain(put.and_then(|_| shown(reader, &sheet))).collect()
}

/// Keeps the note `sheet`, an instance that a reader of files gave its size, as the file has it: it draws no leader, for the file's shape has none, until a drag of its handle shows one, and its
/// height is the file's until Resize with Text is chosen. The connectors of the file are glued to it, so a route goes round it and not round its members. A sheet that has no room for a
/// cell keeps what the master gives.
pub(crate) fn keep_as_read(sheet: &mut Sheet) {
    let user = |row: &str| CellAddr::in_row("User", None, RowKey::name(row), "Value");
    sheet.set_cell(&user(HIDE_ROW), truth(true)).ok();
    sheet.set_cell(&CellAddr::direct(OBJ_TYPE), plain(f64::from(MEMBERS | PLACEABLE))).ok();
    let Some(height) = sheet.cell("Height").and_then(|cell| cell.value.as_ref()).and_then(Value::number) else { return };
    let follows = "IF(User.ResizeWithText,TEXTHEIGHT(TheText,TxtWidth),0)";
    if sheet.set_cell(&user("ResizeWithText"), truth(false)).is_ok() {
        sheet.set_cell(&CellAddr::direct("Height"), length_formula(&format!("BOUND({height} in,0,FALSE,{follows},1000000 in)"), height)).ok();
    }
}

/// Whether the control row `row` of the shape at `at` is the yellow handle on the end of its leader.
pub(in crate::draw) fn is_handle(doc: &Document, at: &ShapeRef, row: &str) -> bool {
    row.eq_ignore_ascii_case(NOTE_HANDLE) && is_note(doc, at)
}

/// The drag of that handle of the callout `id` to `place` on `page`, in drawing units, as the window's gesture has it: the callout is tied to the shape in front there, or its end put at the
/// place where there is none. → the shapes to work out again.
pub(in crate::draw) fn drag_end(doc: &mut Document, page: u32, id: u32, place: P) -> Result<Vec<u32>, Problem> {
    match in_front(doc, page, id, place) {
        Some(target) => {
            tie(doc, page, id, target)?;
            Ok(vec![id, target])
        }
        None => {
            untie(doc, page, id, Some(place))?;
            Ok(vec![id])
        }
    }
}

/// The shape of the page's own list that is in front at `place`, but for the callout `id`: a shape with a box, neither a guide nor a line.
fn in_front(doc: &Document, page: u32, id: u32, place: P) -> Option<u32> {
    let reader = Reader::new(doc);
    let shapes = &doc.page(page)?.shapes;
    (0..shapes.len()).rev().find_map(|index| {
        let shape = shapes.get(index).filter(|shape| shape.id != id && !shape.del && shape.kind != ShapeType::Guide)?;
        let at = ShapeRef::top(Owner::Page(page), u32::try_from(index).ok()?);
        let is_there = !reader.is_one_d(&SheetRef::Shape(at.clone())) && inside(&reader.corners(&at), place);
        is_there.then_some(shape.id)
    })
}

/// Whether the shape at `at` is a Text Annotation whose handle stands on the end this module writes.
fn is_note(doc: &Document, at: &ShapeRef) -> bool {
    has_the_word_of_a_note(doc, at) && handle_place(doc, at).as_deref() == Some(TIP_X)
}

/// Whether the shape at `at` has the category of BPMN's Text Annotation, of whatever program it is.
fn has_the_word_of_a_note(doc: &Document, at: &ShapeRef) -> bool {
    effective_user_text(doc, at, "msvShapeCategories").is_some_and(|words| words.split(';').any(|word| word.trim() == NOTE))
}

/// The formula that places the yellow handle of the shape at `at` across it.
fn handle_place(doc: &Document, at: &ShapeRef) -> Option<String> {
    let resolver = Resolver::new(doc);
    let found = resolver.resolve(&SheetRef::Shape(at.clone()), &CellAddr::in_row("Control", None, RowKey::name(NOTE_HANDLE), "X"))?;
    found.formula.cell?.formula.text().map(str::to_owned)
}

/// The write that shows the leader of a callout that hides it.
fn shown(reader: &Reader<'_>, sheet: &SheetRef) -> Option<Edit> {
    let hides = CellAddr::in_row("User", None, RowKey::name(HIDE_ROW), "Value");
    (reader.addr_number(sheet, &hides) != 0.0).then(|| (sheet.clone(), hides, CellEdit::Cell(truth(false))))
}

fn truth(is_true: bool) -> Cell {
    Cell::constant(Value::from_text(if is_true { "1" } else { "0" })).with_unit("BOOL")
}

/// Whether the shape `id` of `page` says it is a callout (`User.msvStructureType`) or BPMN's Text Annotation, of its own or by its master. A page or shape that is not there is none.
pub(crate) fn says_callout(doc: &Document, page: u32, id: u32) -> bool {
    let Ok(at) = crate::draw::require_shape_indexed(doc, page, id) else { return false };
    effective_user_text(doc, &at, "msvStructureType").is_some_and(|kind| kind.trim() == "Callout") || has_the_word_of_a_note(doc, &at)
}
