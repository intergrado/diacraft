//! A save into a file follows the drawing for what a command took out of it by hand ([`diacraft_doc::package::TakenOut`]): a relationship the drawing holds again, after an undo, is written into the
//! file that lacks it, with what it leads to, and one the drawing no longer holds is taken out of the file that has it. No shape names these, so nothing else in a save asks for them.

use std::collections::HashSet;

use diacraft_doc::Rel;
use diacraft_opc::name::fold;

use super::back::row_in;
use super::taken_ids::same_lead;
use crate::write::trees::parts::RelRow;
use crate::write::{Plan, R};

impl Plan<'_> {
    /// Takes out, or puts back, each relationship that a command took out of the drawing by hand, and leaves alone every other.
    pub(in crate::write) fn follow_taken_out(&mut self) -> R<()> {
        let taken = self.doc.named_leads.taken_out().rels;
        if taken.is_empty() {
            return Ok(());
        }
        let held: HashSet<(String, String, String, bool)> = self.doc.vsdx.iter().flat_map(|held| held.rels.iter()).map(key_of).collect();
        for rel in &taken {
            let Some(part) = self.file_part_of(&rel.source) else { continue };
            if held.contains(&key_of(rel)) {
                self.give_back(&part, rel)?;
            } else {
                self.take_from_file(&part, rel)?;
            }
        }
        Ok(())
    }

    /// The part the file has for the page or master that the drawing's part `source` is of; `None` when the drawing or the file has none.
    fn file_part_of(&self, source: &str) -> Option<String> {
        let of = |name: Option<&str>| name.is_some_and(|name| fold(name) == fold(source));
        if let Some(page) = self.doc.pages.iter().find(|page| of(page.part_name.as_deref())) {
            return self.page_part.get(&page.id).cloned();
        }
        let id = self.doc.masters.iter().find(|master| of(master.part_name.as_deref()))?.id;
        let at = self.base.masters.iter().position(|master| master.id == id)?;
        self.base_master_parts.get(at).cloned().flatten()
    }

    /// The row of `rel` given to the file's part `part` again, unless it has it.
    fn give_back(&mut self, part: &str, rel: &Rel) -> R<()> {
        let Some(asked) = row_in(part, rel, None) else { return Ok(()) };
        let there: Vec<RelRow> = self.rels_mut(part)?.rows();
        if there.iter().find(|row| row.id == asked.id).is_some_and(|row| same_lead(part, row, &asked)) {
            return Ok(());
        }
        let Some(lead) = self.lead_of(rel)? else { return Ok(()) };
        let rows: Vec<RelRow> = row_in(part, rel, Some(&lead)).into_iter().collect();
        self.give_rows_to(part, rows)?;
        self.edited = true;
        Ok(())
    }

    /// The row of `rel` taken out of the file's part `part`, when it is that row: a row of its `Id` that leads elsewhere is another's.
    fn take_from_file(&mut self, part: &str, rel: &Rel) -> R<()> {
        let Some(asked) = row_in(part, rel, None) else { return Ok(()) };
        let there: Vec<RelRow> = self.rels_mut(part)?.rows();
        let Some(row) = there.iter().find(|row| row.id == asked.id).filter(|row| same_lead(part, row, &asked)) else { return Ok(()) };
        self.rels_mut(part)?.remove_first(&HashSet::from([row.id.as_str()]));
        self.edited = true;
        Ok(())
    }
}

/// What tells a relationship from another: its part, its `Id`, where it leads and whether that is outside.
fn key_of(rel: &Rel) -> (String, String, String, bool) {
    (fold(&rel.source), rel.id.to_ascii_lowercase(), rel.target.to_string(), rel.external)
}
