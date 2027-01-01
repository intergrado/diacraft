//! Which relationships of the drawing's pages and masters a shape named when the drawing was read: by it a save tells an object that a person deleted from one
//! that another program left in the file.
//!
//! A **lead** is a row of a page or master part to an embedded object, a control or a picture, or to such a thing outside the package ([`is_lead`]). It is named by a shape that holds its `Id`
//! ([`LeadNames`]). An OpenDocument package has no such rows: its lead is a name in the markup of a shape, and the note holds the names that each shape said ([`EntryNames`]).
//! The note says nothing of the drawing: two drawings are equal whatever theirs say, and no file, stamp or comparison holds it.

mod entry_names;
mod lead_names;
mod look;
mod object_frames;
mod taken_out;

pub use entry_names::{EntryBytes, EntryNames, ShapePlace, entry_names_of, makes_the_package};
pub use lead_names::LeadNames;
pub use look::{Care, around_shapes, each_named_id};
pub use object_frames::{OBJECT_ELEMENTS, is_object_frame};
pub use taken_out::TakenOut;

use std::collections::HashSet;
use std::sync::{Arc, Mutex, PoisonError};

use super::Rel;
use crate::Document;

/// What a lead of the note takes beside its two texts, and what the name of a part takes: the entry of its table at its emptiest, and the heads of the texts.
const ROW_BYTES: usize = 160;
const PART_BYTES: usize = 80;

/// The kinds of target that go with the last lead to them, by the end of the relationship's type.
pub const LEAD_KINDS: [&str; 4] = ["/image", "/oleObject", "/package", "/activeXControlBinary"];

/// The note of a drawing: the leads that a shape of it named when it was read, and those put into it later. Empty for a drawing with no object of an OpenDocument file whose package has no lead and no
/// entry that a shape names, and an empty note lets nothing go.
#[derive(Clone, Debug, Default)]
pub struct NamedLeads {
    noted: Option<Arc<Noted>>,
    /// What a command took out by hand, shared by the drawing and every snapshot of it ([`TakenOut`]).
    taken: Arc<Mutex<TakenOut>>,
}

/// What a note holds: part names in lower case, as a package compares them, and relationship `Id`s as written.
#[derive(Clone, Debug, Default)]
struct Noted {
    /// The leads that a shape named: the part each comes from, and its `Id`.
    rows: HashSet<(String, String)>,
    /// The names of the parts that pages and masters had.
    parts: HashSet<String>,
    /// The names of entries of an OpenDocument package that each shape said.
    entries: EntryNames,
}

impl NamedLeads {
    /// The note of `doc` as it is now, for the reader that has just made it. One walk of the shapes for each kind of package, and none for one that holds no lead. A drawing past the limits of a walk
    /// has no note of that package.
    pub fn of(doc: &Document) -> NamedLeads {
        let leads = leads_of(doc);
        let entries = EntryNames::of(doc).unwrap_or_default();
        if leads.is_none() && entries.is_empty() {
            return NamedLeads::default();
        }
        let noted = Noted { entries, ..leads.unwrap_or_default() };
        NamedLeads { noted: Some(Arc::new(noted)), ..NamedLeads::default() }
    }

    /// The most bytes that the note of `doc` takes ([`NamedLeads::of`]), for a reader that charges what it holds before it makes it. Nothing for a drawing with no lead.
    pub fn most_bytes(doc: &Document) -> u64 {
        NamedLeads::most_bytes_with(doc, EntryBytes::default())
    }

    /// [`NamedLeads::most_bytes`] of the drawing that `doc` was before a reader let go of shapes of its pages, whose names and objects take `let_go`.
    pub fn most_bytes_with(doc: &Document, let_go: EntryBytes) -> u64 {
        let entries = entry_names::most_bytes(doc, let_go);
        let leads = doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| is_lead(&row.kind));
        let rows = leads.fold(0usize, |sum, row| sum.saturating_add(ROW_BYTES + row.source.len() + row.id.len()));
        if rows == 0 {
            return entries as u64;
        }
        let parts = doc.pages.iter().map(|page| &page.part_name).chain(doc.masters.iter().map(|master| &master.part_name)).flatten();
        parts.fold(rows.saturating_add(entries), |sum, name| sum.saturating_add(PART_BYTES + name.len())) as u64
    }

    /// Whether nothing was noted.
    pub fn is_empty(&self) -> bool {
        self.noted.is_none()
    }

    /// Whether a shape named the lead `id` of the part `source`.
    pub fn holds(&self, source: &str, id: &str) -> bool {
        self.noted.as_ref().is_some_and(|noted| noted.rows.contains(&key(source, id)))
    }

    /// Whether `source` was the part of a page or of a master.
    pub fn had_part(&self, source: &str) -> bool {
        self.noted.as_ref().is_some_and(|noted| noted.parts.contains(&fold(source)))
    }

    /// The names of entries that shapes said when the drawing was read, with the places of the objects; `None` when none was noted.
    pub fn entries(&self) -> Option<&EntryNames> {
        self.noted.as_ref().map(|noted| &noted.entries).filter(|entries| !entries.is_empty())
    }

    /// Notes the lead `id` of the part `source`, which was put into the drawing with a shape that names it.
    pub fn note(&mut self, source: &str, id: &str) {
        Arc::make_mut(self.noted.get_or_insert_with(Arc::default)).rows.insert(key(source, id));
    }
}

impl NamedLeads {
    /// What a command took out of this drawing, or out of a snapshot of it, by hand.
    pub fn taken_out(&self) -> TakenOut {
        self.taken.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Records that a command took `more` out of the drawing.
    pub fn record_taken_out(&self, more: TakenOut) {
        self.taken.lock().unwrap_or_else(PoisonError::into_inner).add(more);
    }
}

/// Two notes are always equal: a note says how a drawing was read, and nothing of the drawing.
impl PartialEq for NamedLeads {
    fn eq(&self, _: &NamedLeads) -> bool {
        true
    }
}

/// The leads that a shape of `doc` names, and the parts of its pages and masters; `None` when its package has no lead, or for a drawing past the limits of the walk.
fn leads_of(doc: &Document) -> Option<Noted> {
    let leads: Vec<&Rel> = doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| is_lead(&row.kind)).collect();
    if leads.is_empty() {
        return None;
    }
    let ids: HashSet<String> = leads.iter().map(|row| row.id.to_string()).collect();
    let names = LeadNames::of(doc, &ids, Care::Named)?;
    let rows = leads.iter().filter(|row| names.surely(&row.source, &row.id)).map(|row| key(&row.source, &row.id)).collect();
    Some(Noted { rows, parts: names.into_parts(), ..Noted::default() })
}

/// Whether a relationship of the type `kind` is a lead.
pub fn is_lead(kind: &str) -> bool {
    LEAD_KINDS.iter().any(|end| kind.ends_with(end))
}

/// A part's name as a package compares names: from the root, in ASCII lower case.
fn fold(name: &str) -> String {
    let folded = name.to_ascii_lowercase();
    if folded.starts_with('/') { folded } else { format!("/{folded}") }
}

/// What tells a lead from the others: its part, folded as a package compares part names, and its `Id`, as written.
fn key(source: &str, id: &str) -> (String, String) {
    (fold(source), id.to_owned())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/parts/package/named_leads/tests.rs"]
mod tests;
