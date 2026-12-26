//! What a person took out of the drawing by hand, with "Remove Objects and Pictures No Shape Shows". A save into the drawing's own file follows the drawing for these: what the drawing holds is put
//! back into the file when the file lacks it, and what the drawing lacks is taken out of the file.

use std::sync::Arc;

use crate::held::odf::Definition;
use crate::parts::package::{Part, Rel};

/// The things a command took out of a drawing, each as the drawing held it. It is one record for the drawing and every snapshot of it: an undo gives the things back, and the record still says to a
/// writer that the file may lack them.
#[derive(Clone, Debug, Default)]
pub struct TakenOut {
    /// Relationships of pages and masters (VSDX).
    pub rels: Vec<Rel>,
    /// Package entries of an `.odg`.
    pub entries: Vec<Arc<Part>>,
    /// Fill-picture definitions of an `.odg`, each as it was.
    pub fills: Vec<Definition>,
}

impl TakenOut {
    pub fn is_empty(&self) -> bool {
        self.rels.is_empty() && self.entries.is_empty() && self.fills.is_empty()
    }

    /// Adds what `more` says, leaving out what is here already.
    pub(super) fn add(&mut self, more: TakenOut) {
        let TakenOut { rels, entries, fills } = more;
        for rel in rels {
            if !self.rels.contains(&rel) {
                self.rels.push(rel);
            }
        }
        for entry in entries {
            if !self.entries.contains(&entry) {
                self.entries.push(entry);
            }
        }
        for fill in fills {
            if !self.fills.contains(&fill) {
                self.fills.push(fill);
            }
        }
    }
}
