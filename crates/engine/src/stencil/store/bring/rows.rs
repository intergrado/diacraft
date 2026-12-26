//! The relationships of a stencil's file that no field of its model says, found by the part each comes from and its `Id`.
//!
//! A picture whose row says no more than its fields do has none here (`crates/vsdx/src/read/held.rs`): what is found is a row that leads to something else, or one spelt in
//! another way.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, Rel, VsdxHeld};
use diacraft_opc::name::fold;

/// The relationships of a stencil's file that no field of its model says. They are read once for the masters of one copy, and again when a master comes from another file.
#[derive(Default)]
pub(super) struct Rows {
    /// What the rows were read from.
    of: Option<Arc<VsdxHeld>>,
    /// What each leads to, by the part it comes from and its `Id`, both as OPC compares them.
    leads: HashMap<String, HashMap<String, LeadsTo>>,
}

/// What a relationship leads to, by its type and its `TargetMode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LeadsTo {
    /// A picture of the file.
    Picture,
    /// Something outside the file that is no object: a web address, or another file.
    Outside,
    /// An object of another program, in the file or outside it.
    Object,
    Control,
    Other,
}

impl Rows {
    /// Reads the rows `from` holds, unless the last read was of the same.
    pub(super) fn read(&mut self, from: &Document) {
        if let (Some(read), Some(held)) = (&self.of, &from.vsdx)
            && Arc::ptr_eq(read, held)
        {
            return;
        }
        self.leads.clear();
        self.of.clone_from(&from.vsdx);
        for row in self.of.iter().flat_map(|held| held.rels.iter()) {
            self.leads.entry(fold(&row.source)).or_default().entry(row.id.to_ascii_lowercase()).or_insert_with(|| leads_to(row));
        }
    }

    /// What the row `id` of the part `part` leads to; `None` where the model's fields say all of it, and where there is no such row.
    pub(super) fn find(&self, part: &str, id: &str) -> Option<LeadsTo> {
        self.leads.get(&fold(part))?.get(&id.to_ascii_lowercase()).copied()
    }
}

/// What `row` leads to. The type is a URI in one of two forms of the standard, whose last word is the same in both.
fn leads_to(row: &Rel) -> LeadsTo {
    let word = row.kind.rsplit('/').next().unwrap_or_default().to_ascii_lowercase();
    match word.as_str() {
        "oleobject" | "package" => LeadsTo::Object,
        _ if word.contains("control") || word.contains("activex") => LeadsTo::Control,
        _ if row.external => LeadsTo::Outside,
        "image" => LeadsTo::Picture,
        _ => LeadsTo::Other,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/store/bring/rows/tests.rs"]
mod tests;
