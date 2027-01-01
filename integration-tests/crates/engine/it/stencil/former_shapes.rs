//! A shape whose master holds an identity that 0.2.8 or 0.3.0 wrote and that no master writes now is still known for what it is and does: its wall, its
//! fields, its timeline, its label, its menu and its handles. A drop adds the master of today beside the old one, and a save leaves the old identity in the file.
//!
//! `identities` holds every identity of the two releases against the masters and the table of former identities. `saved` edits the drawings that the two releases saved, and `dropped`
//! shapes of today whose masters are given a former identity.

mod dropped;
mod identities;
mod saved;

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Owner, RawAttrs, Resolver, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::test_support::former_identities::{self, Declared};

/// Inches a test allows a place to be out by.
const NEAR: f64 = 1.0e-6;

/// What the start of a built-in identity is changed to for one that no master writes.
const WRITTEN: &str = "{D1AC";
const FORMER: &str = "{D1AE";

/// Gives each built-in master of the drawing an identity that no master writes and tells the table of former identities of it, as if a release had written it: what an old drawing is once
/// its masters have new identities. → what the table was told, held for as long as the test needs it.
fn renew_masters(s: &mut Session) -> Vec<Declared> {
    let mut told = Vec::new();
    change_identities(s, |former, id| told.push(former_identities::declare(former, id)));
    assert!(!told.is_empty(), "the drawing holds a built-in master");
    told
}

/// Gives each built-in master of the drawing an identity that no master writes; `changed` is told of each, with the id of the master, before the drawing takes it.
fn change_identities(s: &mut Session, mut changed: impl FnMut(&str, &'static str)) {
    let edited = s.edit("Former identities", |doc| {
        for at in 0..doc.masters.len() {
            let Some(master) = doc.masters.get_mut(at) else { continue };
            let Some(guid) = master.raw.get("BaseID").map(str::to_owned) else { continue };
            let Some(id) = former_identities::known(&guid) else { continue };
            let former = guid.replacen(WRITTEN, FORMER, 1);
            assert!(former != guid && !former_identities::is_written(&former), "{former} of {id} is one that no master writes");
            changed(&former, id);
            let pairs = master.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { former.clone() } else { value.to_owned() }));
            let raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
            Arc::make_mut(master).raw = raw;
        }
        Ok(())
    });
    edited.unwrap_or_else(|e| panic!("the masters take other identities: {e}"));
}

/// The `BaseID` of each master of the drawing, in the drawing's order.
fn base_ids(doc: &Document) -> Vec<String> {
    doc.masters.iter().map(|m| m.raw.get("BaseID").unwrap_or("").to_owned()).collect()
}

fn sheet_of(doc: &Document, page: u32, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}")))
}

fn value(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Option<Value> {
    Resolver::new(doc).resolve(sheet, addr)?.value.cell?.value.clone()
}

/// The number the cell `cell` of the shape `id` holds or inherits; a true cell is 1.
fn number(s: &Session, page: u32, id: u32, cell: &str) -> f64 {
    number_at(s, page, id, &CellAddr::direct(cell))
}

/// The number of the row `row` of the section `section` of the shape `id`.
fn row_number(s: &Session, page: u32, id: u32, section: &str, row: &str) -> f64 {
    let cell = if section == "Control" { "X" } else { "Value" };
    number_at(s, page, id, &CellAddr::in_row(section, None, RowKey::name(row), cell))
}

fn number_at(s: &Session, page: u32, id: u32, addr: &CellAddr) -> f64 {
    let doc = s.document().unwrap();
    value(doc, &sheet_of(doc, page, id), addr)
        .and_then(|v| v.number())
        .unwrap_or_else(|| panic!("shape {id} of page {page}: {addr:?} holds no number"))
}

/// The formula the cell `addr` of the shape `id` holds of its own, or an empty text.
fn own_formula(s: &Session, page: u32, id: u32, addr: &CellAddr) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    match doc.shape(&at).unwrap().sheet.lookup(addr) {
        diacraft_doc::Lookup::Found(cell) => cell.formula.text().unwrap_or_default().to_owned(),
        _ => String::new(),
    }
}

/// The `BaseID` of the master the shape `id` is an instance of.
fn base_id_of(s: &Session, page: u32, id: u32) -> String {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    master.raw.get("BaseID").unwrap_or("").to_owned()
}

fn near(got: f64, want: f64, what: &str) {
    assert!((got - want).abs() <= NEAR, "{what}: {got} is not {want}");
}
