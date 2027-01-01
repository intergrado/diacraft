//! **What a VSDX file says of our lists to other programs** (of `docs/commands/file.md`): where the items of a list begin, which way they go, and the room round and between them.
//!
//! DiaCraft lays the items of a class, of a task list or of a menu bar out by what it knows of the shape. Another program goes by `User` rows. Without the two of a heading it puts the first item onto
//! the head of the list as soon as an item comes in, and without the direction it puts the items of a bar one under the next.
//!
//! * **The rows are the file's and not the drawing's**: [`put_in`] gives them to the copy that is written, and [`taken_out`] takes them off a drawing that is read.
//! * The drawing's master gets them, and every shape made from it has them by that. The head of a class on a page gets them itself where it does not take after the master's.
//! * A master of an earlier release gets them too and keeps its identity, and one that another program made gets none. A row that says something else stays.
//! * The titles of containers are marked in the same way: the program that fits a container to its contents leaves a heading its room.
//! * A drawing that is as its file has it is written as it was read, and a sheet that has the rows in the file is written as the file has it.
//! * Another program works a length out again: it writes other digits, and on a page with a scale its product, on the list of the page too. Those rows are ours still.
//! * A formula that reads another cell is a person's and stays, whatever it comes to at the moment. Ours read the scale of the drop alone.

mod designs;
pub(crate) mod members;

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, Master, Owner, Row, RowKey, SectionKey, Shape, ShapeList, ShapeRef, Sheet, Value,
};

use super::untouched::is_the_same_drawing;
use crate::draw::shape_mut;
use crate::snap::hold::any_ref;
use crate::stencil::container::Side;
use crate::stencil::known_master;

/// The row that says what a shape is in its structure, and its word for a heading.
const STRUCTURE: &str = "msvStructureType";
const HEADING: &str = "Heading";
/// The row that says which edge of the heading the items begin at.
const EDGE: &str = "msvSDContainerHeadingEdge";
/// The row that says which way the items of a list go, and its numbers: from left to right, and from top to bottom.
const DIRECTION: &str = "msvSDListDirection";
const TO_THE_RIGHT: Rows = &[(DIRECTION, Word::Number("0"))];
const DOWN: Rows = &[(DIRECTION, Word::Number("2"))];
/// The row that says at which side of the list the items stand (0 at the left or the top, 2 at the right or the bottom), the one with the room between two items, and the one with the room round them.
const SIDE: &str = "msvSDListAlignment";
const SPACING: &str = "msvSDListSpacing";
const MARGIN: &str = "msvSDContainerMargin";
const DOWN_THE_LEFT: Rows = &[(DIRECTION, Word::Number("2")), (SIDE, Word::Number("0"))];
/// Half a point, one point and half a millimetre: with them the items make the box that the shape has.
const LIST_BOX: Rows = &[(DIRECTION, Word::Number("2")), (SIDE, Word::Number("0")), (MARGIN, Word::Length("0.006944444"))];
const STATUS_BAR: Rows = &[(DIRECTION, Word::Number("0")), (SIDE, Word::Number("2")), (MARGIN, Word::Length("0.013888889"))];
const TAB_BAR: Rows = &[(DIRECTION, Word::Number("0")), (SIDE, Word::Number("0")), (SPACING, Word::Length("0.019685039"))];
/// Two lengths closer than this are the same: another program rounds what it writes.
const SAME: f64 = 1.0e-6;
/// The rows of a head at each side of its shape: the edge named is the one that faces the inside.
const AT_THE_TOP: Rows = &[(STRUCTURE, Word::Text(HEADING)), (EDGE, Word::Text("Bottom"))];
const AT_THE_RIGHT: Rows = &[(STRUCTURE, Word::Text(HEADING)), (EDGE, Word::Text("Left"))];
const AT_THE_BOTTOM: Rows = &[(STRUCTURE, Word::Text(HEADING)), (EDGE, Word::Text("Top"))];
const AT_THE_LEFT: Rows = &[(STRUCTURE, Word::Text(HEADING)), (EDGE, Word::Text("Right"))];

/// The lists and containers whose master leaves something unsaid. One with a member for its head has that marked; [`members`] gives one to those that draw their head themselves.
static HOLDERS: [Holder; 23] = [
    Holder { master: "uml-class.class", head: Some(Head::AsHighAs("HdrHgt")), rows: &[] },
    Holder { master: "uml-class.interface", head: Some(Head::AsHighAs("HdrHgt")), rows: &[] },
    Holder { master: "uml-class.enumeration", head: Some(Head::AsHighAs("HdrHgt")), rows: &[] },
    Holder { master: "uml-sequence.alternative-fragment", head: Some(Head::AsHighAs("HdrHgt")), rows: DOWN },
    Holder { master: "todo-list.task-list", head: Some(Head::At(0)), rows: DOWN },
    Holder { master: "todo-list.task-list-2", head: Some(Head::At(0)), rows: DOWN },
    Holder { master: "todo-list.task-list-3", head: Some(Head::At(1)), rows: DOWN },
    Holder { master: "todo-list.task-list-4", head: Some(Head::At(0)), rows: DOWN },
    Holder { master: "ui-controls.list-box", head: Some(Head::At(0)), rows: LIST_BOX },
    Holder { master: "data-legend.outer-list", head: Some(Head::At(1)), rows: &[] },
    Holder { master: "ui-controls.tree-control", head: None, rows: DOWN_THE_LEFT },
    Holder { master: "ui-toolbars.drop-down-menu", head: None, rows: DOWN_THE_LEFT },
    Holder { master: "ui-toolbars.menu-bar", head: None, rows: TO_THE_RIGHT },
    Holder { master: "ui-dialogs.tab-bar", head: None, rows: TAB_BAR },
    Holder { master: "ui-dialogs.status-bar", head: None, rows: STATUS_BAR },
    Holder { master: "ui-dialogs.dialog-form", head: Some(Head::At(0)), rows: &[] },
    Holder { master: "ui-dialogs.application-form", head: Some(Head::At(0)), rows: &[] },
    Holder { master: "ui-dialogs.notification-bubble", head: Some(Head::At(0)), rows: &[] },
    Holder { master: "wireframe-mobile-cards-and-containers.container", head: Some(Head::At(0)), rows: &[] },
    Holder { master: "wireframe-web-containers.container", head: Some(Head::At(0)), rows: &[] },
    Holder { master: "wireframe-web-containers.internet-browser", head: Some(Head::At(1)), rows: &[] },
    Holder { master: "uml-sequence.fragment", head: Some(Head::At(1)), rows: &[] },
    Holder { master: "data-legend.field-container", head: Some(Head::At(1)), rows: &[] },
];

/// What a row says.
#[derive(Clone, Copy, Debug)]
enum Word {
    Text(&'static str),
    Number(&'static str),
    /// Inches on the paper, on the scale of the drop.
    Length(&'static str),
}

/// The member of a group that is its head.
#[derive(Clone, Copy, Debug)]
enum Head {
    /// The one whose `Height` names this `User` row of the group.
    AsHighAs(&'static str),
    /// The one at this place.
    At(usize),
}

/// A master that holds other shapes: its head, and the rows that the list itself leaves unsaid.
#[derive(Debug)]
struct Holder {
    master: &'static str,
    head: Option<Head>,
    rows: Rows,
}

/// A sheet that leaves something unsaid, with the rows. One that is made from a master has them by the master, and holds a row itself only where another program wrote what it worked out.
struct Unsaid {
    at: ShapeRef,
    rows: Rows,
    is_made: bool,
}

/// What the shapes of the pages take from a master: the member that is the head, and the rows of a list with a length, whose value depends on the scale of the page.
struct Taken {
    master: u32,
    head: Option<Head>,
    lengths: Rows,
}

/// `User` rows, each with what it says.
type Rows = &'static [(&'static str, Word)];

impl Word {
    fn cell(self) -> Cell {
        match self {
            Word::Text(text) => Cell::constant(Value::from_text(text)).with_unit("STR"),
            Word::Number(number) => Cell::constant(Value::from_text(number)),
            Word::Length(inches) => {
                Cell::with_formula(&format!("{inches}*IF(DropOnPageScale>0,DropOnPageScale,1)"), Some(Value::from_text(inches))).with_unit("IN")
            }
        }
    }

    /// Whether the cell says the word. A length may have other digits, and any value where its formula is ours.
    fn is_said_by(self, held: &Cell) -> bool {
        let text = held.value.as_ref().map_or("", |value| value.text().trim());
        let is_near = |number: &str, room: f64| {
            number.parse::<f64>().ok().zip(text.parse::<f64>().ok()).is_some_and(|(number, held)| (held - number).abs() <= room)
        };
        match self {
            Word::Text(word) => text.eq_ignore_ascii_case(word),
            Word::Number(number) => is_near(number, 0.0),
            Word::Length(inches) => is_near(inches, SAME) || has_the_formula_of(held, &self.cell()),
        }
    }

    /// Whether a save gives the cell: it says the word, and by no formula that will say something else when the cell that it reads changes.
    fn is_given_as(self, held: &Cell) -> bool {
        let is_the_scale = |name: &str| name.eq_ignore_ascii_case("DropOnPageScale");
        self.is_said_by(held) && !any_ref(Some(held), |reference| !reference.path.last().is_some_and(|cell| is_the_scale(&cell.name)))
    }
}

/// The drawing with what its lists leave unsaid, `None` when they say it all. `file` is the drawing as its file reads, for a save into that file.
pub(crate) fn put_in(doc: &Document, file: Option<&Document>) -> Option<Document> {
    let unsaid = sheets_of(doc);
    if unsaid.is_empty() || file.is_some_and(|file| is_the_same_drawing(doc, file)) {
        return None;
    }
    let mut out: Option<Document> = None;
    for Unsaid { at, rows, is_made } in &unsaid {
        let Some(shape) = doc.shape(at) else { continue };
        let filed = file.and_then(|file| file.shape(&file.find_shape(at.owner, shape.id)?));
        let given = || if *is_made { None } else { with(&shape.sheet, rows) };
        let Some(sheet) = as_filed(&shape.sheet, filed.map(|there| &there.sheet), rows).or_else(given) else { continue };
        *sheet_mut(out.get_or_insert_with(|| doc.clone()), at)? = sheet;
    }
    out
}

/// The drawing without the rows that [`put_in`] gives its lists, `None` when it holds none.
pub(crate) fn taken_out(doc: &Document) -> Option<Document> {
    let mut out: Option<Document> = None;
    for Unsaid { at, rows, .. } in sheets_of(doc) {
        let Some(sheet) = doc.shape(&at).and_then(|shape| without(&shape.sheet, rows)) else { continue };
        *sheet_mut(out.get_or_insert_with(|| doc.clone()), &at)? = Arc::new(sheet);
    }
    out
}

/// The sheets that leave something unsaid: the lists of the drawing's masters and the heads of these and of their containers, the heads on the pages that take after no master's, and the lists on the
/// pages that inherit a length.
fn sheets_of(doc: &Document) -> Vec<Unsaid> {
    let mut found = Vec::new();
    let mut taken = Vec::new();
    for master in doc.masters.iter() {
        let Some((holder, shape)) = holder_of(master).zip(master.shapes.get(0)) else { continue };
        let at = ShapeRef::top(Owner::Master(master.id), 0);
        let head = holder.head.and_then(|head| Some((head, place_of(shape, head)?)));
        if let Some((_, place)) = head {
            found.push(Unsaid { at: at.child(place), rows: AT_THE_TOP, is_made: false });
        }
        if !holder.rows.is_empty() {
            found.push(Unsaid { at, rows: holder.rows, is_made: false });
        }
        let has_a_length = holder.rows.iter().any(|(_, word)| matches!(word, Word::Length(_)));
        let lengths = if has_a_length && !says_otherwise(&shape.sheet, holder.rows) { holder.rows } else { &[] };
        if head.is_some() || !lengths.is_empty() {
            taken.push(Taken { master: master.id, head: head.map(|(head, _)| head), lengths });
        }
    }
    for page in doc.pages.iter() {
        on_a_page(&page.shapes, &mut ShapeRef { owner: Owner::Page(page.id), path: Vec::new() }, &taken, &mut found);
    }
    found
}

fn holder_of(master: &Master) -> Option<&'static Holder> {
    let (_, spec) = known_master(master)?;
    HOLDERS.iter().find(|holder| holder.master == spec.id)
}

/// The place of the head among the members of `group`.
fn place_of(group: &Shape, head: Head) -> Option<u32> {
    let mut members = (0u32..).zip(group.children.iter()).filter(|(_, member)| !member.del);
    let found = match head {
        Head::AsHighAs(row) => members.find(|(_, member)| is_as_high_as(member, row)),
        Head::At(at) => members.nth(at),
    };
    found.map(|(place, _)| place)
}

/// Whether the member's `Height` names the `User` row `row` of its group.
fn is_as_high_as(member: &Shape, row: &str) -> bool {
    any_ref(member.sheet.cell("Height"), |reference| match reference.path.as_slice() {
        [section, name] => section.name.eq_ignore_ascii_case("User") && name.name.eq_ignore_ascii_case(row),
        _ => false,
    })
}

/// The sheets of a page, in groups and containers too. A head is one of them where it stands for no member of a master: that of a copy that was cut loose, and the title of a design of the gallery, which
/// has no master.
fn on_a_page(list: &ShapeList, at: &mut ShapeRef, taken: &[Taken], found: &mut Vec<Unsaid>) {
    if at.path.len() >= MAX_SHAPE_DEPTH {
        return;
    }
    for (place, shape) in (0u32..).zip(list.iter()).filter(|(_, shape)| !shape.del) {
        at.path.push(place);
        match shape.master.and_then(|id| taken.iter().find(|taken| taken.master == id)) {
            Some(Taken { head, lengths, .. }) => {
                if !lengths.is_empty() {
                    found.push(Unsaid { at: at.clone(), rows: lengths, is_made: true });
                }
                let is_loose =
                    |place: &u32| usize::try_from(*place).is_ok_and(|n| shape.children.get(n).is_some_and(|member| member.master_shape.is_none()));
                let loose = head.and_then(|head| place_of(shape, head)).filter(is_loose);
                found.extend(loose.map(|place| Unsaid { at: at.child(place), rows: AT_THE_TOP, is_made: false }));
            }
            None => match designs::title_of(shape) {
                Some((place, side)) => found.push(Unsaid { at: at.child(place), rows: head_at(side), is_made: false }),
                None => on_a_page(&shape.children, at, taken, found),
            },
        }
        at.path.pop();
    }
}

/// The rows of a head at this side.
fn head_at(side: Side) -> Rows {
    match side {
        Side::Top => AT_THE_TOP,
        Side::Right => AT_THE_RIGHT,
        Side::Bottom => AT_THE_BOTTOM,
        Side::Left => AT_THE_LEFT,
    }
}

/// The sheet as the file has it, where that is this one with the rows.
fn as_filed(sheet: &Sheet, filed: Option<&Arc<Sheet>>, rows: Rows) -> Option<Arc<Sheet>> {
    filed.filter(|filed| without(filed, rows).is_some_and(|bare| bare == *sheet)).map(Arc::clone)
}

/// The sheet with each of the rows that it lacks. `None` where it lacks none, and for one that says that it is something else than a heading.
fn with(sheet: &Arc<Sheet>, rows: Rows) -> Option<Arc<Sheet>> {
    let is_another = |(row, word): &(&str, Word)| *row == STRUCTURE && cell_of(sheet, row).is_some_and(|held| !word.is_said_by(held));
    if rows.iter().any(is_another) {
        return None;
    }
    let mut out = Arc::clone(sheet);
    for (row, word) in rows.iter().filter(|(row, _)| cell_of(sheet, row).is_none()) {
        // Refused only for a sheet with as many rows as one may hold: the file then goes without.
        let _ = Arc::make_mut(&mut out).set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), word.cell());
    }
    (!Arc::ptr_eq(&out, sheet)).then_some(out)
}

/// The sheet without those of the rows that say what a save would, or what the master says. `None` where there is none.
fn without(sheet: &Sheet, rows: Rows) -> Option<Sheet> {
    let is_given = |row: &Row| {
        let word = rows.iter().find(|(name, _)| row.name.as_deref() == Some(*name)).map(|(_, word)| word);
        word.zip(row.cells.get("Value")).is_some_and(|(word, held)| matches!(held.formula, FormulaSlot::Inherit) || word.is_given_as(held))
    };
    let user = SectionKey::new("User", None);
    if !sheet.section(&user)?.rows.iter().any(|row| is_given(row)) {
        return None;
    }
    let mut out = sheet.clone();
    out.section_mut(&user).ok()?.retain_rows(|row| !is_given(row));
    out.remove_sections(|section| section.name.as_str() == "User" && section.rows.is_empty() && section.cells.is_empty());
    Some(out)
}

/// Whether one of the rows is there and is another than a save gives.
fn says_otherwise(sheet: &Sheet, rows: Rows) -> bool {
    rows.iter().any(|(row, word)| cell_of(sheet, row).is_some_and(|held| !word.is_given_as(held)))
}

/// Whether both cells have one formula, however it is written.
fn has_the_formula_of(held: &Cell, own: &Cell) -> bool {
    match (&held.formula, &own.formula) {
        (FormulaSlot::Local(held), FormulaSlot::Local(own)) => held.ast.is_ok() && held.ast == own.ast,
        _ => false,
    }
}

/// The word that the sheet itself holds in the `User` row `row`.
pub(super) fn word_of<'s>(sheet: &'s Sheet, row: &str) -> Option<&'s str> {
    Some(cell_of(sheet, row)?.value.as_ref()?.text())
}

/// What the sheet itself holds in the `User` row `row`.
fn cell_of<'s>(sheet: &'s Sheet, row: &str) -> Option<&'s Cell> {
    sheet.section(&SectionKey::new("User", None))?.row(&RowKey::name(row))?.cells.get("Value")
}

/// The sheet of the shape at `at`, to change: of a page's shape, or of the first shape of a master or a member of it.
fn sheet_mut<'d>(doc: &'d mut Document, at: &ShapeRef) -> Option<&'d mut Arc<Sheet>> {
    let shape = match at.owner {
        Owner::Page(page) => shape_mut(doc, page, &at.path)?,
        Owner::Master(id) => {
            let place = doc.masters.iter().position(|master| master.id == id)?;
            let mut steps = at.path.iter().map(|step| usize::try_from(*step).ok());
            let mut shape = Arc::make_mut(Arc::make_mut(doc.masters.get_mut(place)?).shapes.get_mut(steps.next()??)?);
            for step in steps {
                shape = Arc::make_mut(shape.children.get_mut(step?)?);
            }
            shape
        }
    };
    Some(&mut shape.sheet)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/list_heads/tests.rs"]
mod tests;
