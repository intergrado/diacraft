//! What a part takes of the end it joins: its size, on a drop its material and its service, and the side that is up.

use diacraft_doc::{CellAddr, CellEdit, Document, RowKey, SheetRef, Value};

use super::choose::{Drawn, Role, SizeRow, drawn_after, row_of, rows_taken, size_at, swapped};
use super::facing::facing;
use super::lists::{SizeLists, row_name, size_words};
use super::parts::{EndRef, Parts, other_end, text};
use super::words;
use crate::draw::{Problem, Reader, Which, settle, write_cells};
use crate::schedule::parts::{prop, string, user};

/// The service of the masters that keep it on a drop: the vent bend and the vent tee.
const VENT: &str = "Vent";

/// How a part came to the end it joins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum How {
    /// Dropped with the pointer on the end.
    OnEnd,
    /// Dropped with an end of its own beside the end.
    DroppedBeside,
    /// Moved there.
    Moved,
}

/// What a part takes, and what is said of it.
pub(super) struct Taken {
    pub writes: Vec<CellChange>,
    pub notes: Vec<String>,
    /// The sizes it is drawn at afterwards.
    pub drawn: Drawn,
    /// The text of its size at the end it joins by.
    pub size: String,
    /// Whether its sides are swapped afterwards.
    pub swapped: bool,
}

/// A cell that is written: its sheet, its place there and what it becomes.
pub(super) type CellChange = (SheetRef, CellAddr, CellEdit);

/// What the part of `own` takes as it joins the end `to`; `None` for an end that is not there.
pub(super) fn taken(reader: &Reader<'_>, parts: &Parts, own: EndRef, to: EndRef, how: How) -> Option<Taken> {
    let (part, other) = (parts.get(own.0)?, parts.get(to.0)?);
    let (sheet, other_sheet) = (SheetRef::Shape(part.at.clone()), SheetRef::Shape(other.at.clone()));
    let mut taken = sizes(reader, parts, own, to)?;
    if how != How::Moved {
        taken.writes.extend(material_and_service(reader, &sheet, &other_sheet));
    }
    let now = reader.addr_number(&sheet, &user("Swap")) != 0.0;
    taken.swapped = now;
    if how == How::OnEnd && !part.is_pipe {
        let free = part.ends.iter().filter(|end| end.is_free && end.number != own.1);
        let ways: Vec<(Role, (f64, f64))> =
            free.filter_map(|end| Some((if end.number == 1 { Role::Outlet } else { Role::Inlet }, facing(reader, &sheet, end.number)?))).collect();
        taken.swapped = swapped(now, facing(reader, &sheet, own.1)?, parts.end(to)?.direction?, &ways);
        if taken.swapped != now {
            let side = if taken.swapped { "1" } else { "0" };
            taken.writes.push((sheet, user("Swap"), CellEdit::Value(Value::from_text(side))));
        }
    }
    Some(taken)
}

/// The size the part of `own` takes at that end to be of the size of the end `to`, in the texts of its own lists, and the notes.
fn sizes(reader: &Reader<'_>, parts: &Parts, own: EndRef, to: EndRef) -> Option<Taken> {
    let part = parts.get(own.0)?;
    let (own_size, wanted) = (parts.end(own)?.size, parts.end(to)?.size);
    let sheet = SheetRef::Shape(part.at.clone());
    let lists = SizeLists::of(reader, &sheet);
    let row = row_of(&part.kind, own.1);
    let kept = |notes: Vec<String>| {
        let size = size_words(reader, &sheet, &lists, (row, own_size));
        Taken { writes: Vec::new(), notes, drawn: part.drawn, size, swapped: false }
    };
    // A pipe that is joined to an end of another size at its other end keeps its own.
    if part.is_pipe && parts.partner((own.0, other_end(own.1))).and_then(|beyond| parts.end(beyond)).is_some_and(|far| far.size != wanted) {
        let unlike = own_size != wanted;
        let note = || words::unlike(&size_words(reader, &sheet, &lists, (row, own_size)), &end_words(reader, parts, to, wanted));
        return Some(kept(unlike.then(note).into_iter().collect()));
    }
    let reducer = part.kind == "reducer";
    let Some(rows) = rows_taken(row, wanted, part.drawn, reducer, |row, at| lists.text(row, at).is_some()) else {
        let name = text(reader, &sheet, &prop("Type")).unwrap_or_default();
        let (theirs, mine) = (end_words(reader, parts, to, wanted), size_words(reader, &sheet, &lists, (row, own_size)));
        return Some(kept(vec![words::lacks(&name, &theirs, &mine)]));
    };
    let drawn = drawn_after(part.drawn, &rows, reducer);
    let write = |(row, at): &(SizeRow, usize)| {
        let (addr, item) = (prop(row_name(*row)), lists.text(*row, *at)?);
        (text(reader, &sheet, &addr).as_deref() != Some(item)).then(|| (sheet.clone(), addr, CellEdit::Cell(string(item))))
    };
    let writes = rows.iter().filter_map(write).collect();
    // The other ends of the part may be joined already, to ends of the size it had.
    let mut notes: Vec<String> = Vec::new();
    for end in part.ends.iter().filter(|end| end.number != own.1) {
        let row = row_of(&part.kind, end.number);
        let (now, beyond) = (size_at(row, drawn), parts.partner((part.id, end.number)));
        if let Some((beyond, far)) = beyond.and_then(|beyond| Some((beyond, parts.end(beyond)?)))
            && now != end.size
            && now != far.size
        {
            notes.push(words::unlike(&size_words(reader, &sheet, &lists, (row, now)), &end_words(reader, parts, beyond, far.size)));
        }
    }
    let size = size_words(reader, &sheet, &lists, (row, size_at(row, drawn)));
    Some(Taken { writes, notes, drawn, size, swapped: false })
}

/// The size of the place `at` in the words of the part that has the end `end`.
pub(super) fn end_words(reader: &Reader<'_>, parts: &Parts, end: EndRef, at: usize) -> String {
    let Some(part) = parts.get(end.0) else { return String::new() };
    let sheet = SheetRef::Shape(part.at.clone());
    size_words(reader, &sheet, &SizeLists::of(reader, &sheet), (row_of(&part.kind, end.1), at))
}

/// The writes that give the part at `sheet` the material and the service of the part at `other`. A part that is for vents stays one, and a service that is none of its
/// list's is not taken.
fn material_and_service(reader: &Reader<'_>, sheet: &SheetRef, other: &SheetRef) -> Vec<CellChange> {
    let mut writes = Vec::new();
    for row in ["Material", "Service"] {
        let addr = prop(row);
        let (Some(theirs), Some(own)) = (text(reader, other, &addr), text(reader, sheet, &addr)) else { continue };
        if theirs.trim().is_empty() || theirs == own {
            continue;
        }
        if row == "Service" {
            let list = text(reader, sheet, &CellAddr::in_row("Property", None, RowKey::name(row), "Format")).unwrap_or_default();
            if own.eq_ignore_ascii_case(VENT) || !list.split(';').any(|item| item == theirs) {
                continue;
            }
        }
        writes.push((sheet.clone(), addr, CellEdit::Cell(string(&theirs))));
    }
    writes
}

/// The pipe `id`, whose end `which` a person has just glued, takes the size of the end it is glued to. → what is said of it: nothing for a line that is no pipe, and for an
/// end that is glued to no part.
pub(in crate::stencil::hooks) fn pipe_glued(doc: &mut Document, page: u32, id: u32, which: Which) -> Result<Vec<String>, Problem> {
    if super::parts::find_part(doc, page, id).is_none() {
        return Ok(Vec::new());
    }
    let own = (id, if which == Which::End { 1 } else { 2 });
    let parts = Parts::read(doc, page, &[id]);
    let taken = {
        let reader = Reader::new(doc);
        parts.partner(own).and_then(|to| sizes(&reader, &parts, own, to))
    };
    let Some(taken) = taken else { return Ok(Vec::new()) };
    if !taken.writes.is_empty() {
        let before = doc.clone();
        write_cells(doc, taken.writes)?;
        settle(doc, &before, page, &[id], &[])?;
    }
    Ok(taken.notes)
}
