//! Writing the roles of activities into their rows.

use std::collections::HashMap;

use diacraft_doc::{Cell, CellAddr, CellEdit, CellWrite, Document, RowKey, ShapeRef, SheetRef, Value, WriteOrigin};

use super::lock::refuse_locked;
use super::role::Role;
use super::roles::Roles;
use super::store::{JOINED, text_of};
use crate::draw::shapedata::{FieldSpec, Kind, MAX_FIELDS, apply_at, once, read_at, settle_written};
use crate::draw::{Problem, Reader, name_in_summary, row_names};

/// The formula of a row's `Format`: the list it offers is the drawing's.
const OFFERS: &str = "GUARD(TheDoc!User.BpmnResources)";

/// Whether an edit gives an activity the rows that it lacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Rows {
    /// The values alone are written, in the rows there are.
    AsTheyAre,
    /// The four rows are there after it, each a list that offers the drawing's resources.
    Made,
}

/// Writes what each of `activities` is to say, all of them or none, and works out once what reads it.
pub(super) fn write_all(doc: &mut Document, activities: &[(ShapeRef, Roles)], rows: Rows) -> Result<(), Problem> {
    refuse_locked(doc, activities.iter().map(|(at, _)| at))?;
    once(doc, |doc| activities.iter().try_for_each(|(at, roles)| write_one(doc, at, roles, rows)))
}

/// Gives back what each of `activities` said, in the rows there are. No lock is asked: a value that is kept is not changed.
pub(super) fn restore(doc: &mut Document, activities: &[(ShapeRef, Roles)]) -> Result<(), Problem> {
    once(doc, |doc| activities.iter().try_for_each(|(at, roles)| write_one(doc, at, roles, Rows::AsTheyAre)))
}

fn write_one(doc: &mut Document, at: &ShapeRef, roles: &Roles, rows: Rows) -> Result<(), Problem> {
    let makes = rows == Rows::Made;
    if makes {
        row_names::revive(doc, at, "Property", |row| Role::of_row(row).is_some())?;
    }
    let held: HashMap<String, Kind> = read_at(doc, at)?.fields.into_iter().map(|field| (field.row, field.kind)).collect();
    let mut specs = Vec::new();
    for role in Role::ALL {
        let value = roles.value(role).or(makes.then_some(""));
        let Some(value) = value.map(str::to_owned) else { continue };
        let row = role.row().to_owned();
        let spec = match held.get(role.row()) {
            Some(kind) => {
                let takes_names = matches!(kind, Kind::String | Kind::FixedList | Kind::VariableList);
                FieldSpec { row: Some(row), kind: (makes || !takes_names).then_some(Kind::VariableList), ..FieldSpec::default() }
            }
            None => FieldSpec { name: Some(row), label: Some(role.label().to_owned()), kind: Some(Kind::VariableList), ..FieldSpec::default() },
        };
        specs.push(FieldSpec { value: Some(value), off_list: true, ..spec });
    }
    let made = specs.iter().filter(|spec| spec.row.is_none()).count();
    if held.len().saturating_add(made) > MAX_FIELDS {
        let name = name_in_summary(&Reader::new(doc), at);
        return Err(Problem::failed(format!("{name} has no room for four more rows of Shape Data: a shape holds at most {MAX_FIELDS}.")));
    }
    apply_at(doc, at, &specs, false, true)?;
    if makes { offer_the_list(doc, at) } else { Ok(()) }
}

/// Gives each of the four rows of the shape at `at` the drawing's list, where it offers another: a row just made, or one of a file with items of its own.
fn offer_the_list(doc: &mut Document, at: &ShapeRef) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let (offered, others) = {
        let reader = Reader::new(doc);
        let others: Vec<CellAddr> = Role::ALL.into_iter().map(format_of).filter(|addr| !offers_the_list(&reader, &sheet, addr)).collect();
        (text_of(&reader, JOINED), others)
    };
    if others.is_empty() {
        return Ok(());
    }
    let before = doc.clone();
    let touched = others.iter().map(|addr| (sheet.clone(), addr.clone())).collect();
    let writes = others.into_iter().map(|addr| {
        let cell = Cell::with_formula(OFFERS, Some(Value::from_text(&offered))).with_unit("STR");
        (sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::AutomationForce })
    });
    doc.write_batch(writes.collect()).map_err(Problem::from)?;
    settle_written(doc, &before, at, touched)
}

fn format_of(role: Role) -> CellAddr {
    CellAddr::in_row("Property", None, RowKey::name(role.row()), "Format")
}

/// Whether the formula of the cell `addr` is the one that reads the drawing's list.
fn offers_the_list(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> bool {
    let found = reader.resolver().resolve(sheet, addr);
    let formula = found.as_ref().and_then(|found| found.formula.cell).and_then(|cell| cell.formula.text());
    formula.is_some_and(|formula| formula.trim().trim_start_matches('=').eq_ignore_ascii_case(OFFERS))
}
