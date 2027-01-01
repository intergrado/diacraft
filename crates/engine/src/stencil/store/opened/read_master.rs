//! One master read from a stencil's file, with what the file holds beside it.

use std::sync::Arc;

use diacraft_doc::standin::StandIns;
use diacraft_doc::{Master, Rel};
use diacraft_vsdx::MasterRead;

/// One master read from a stencil's file, with what the file holds beside it: a copy of the master asks for both.
#[derive(Clone, Debug)]
pub(super) struct ReadMaster {
    pub(super) master: Arc<Master>,
    /// The relationships and the stand-ins a `.vssx` holds of the master; `None` for a `.diacraft-stencil`, whose document part holds its relationships.
    beside: Option<Arc<MasterRead>>,
    /// The stand-ins that the master's own part of a `.diacraft-stencil` holds.
    of_part: StandIns,
}

impl ReadMaster {
    /// A master of a `.diacraft-stencil`, with the stand-ins of its part.
    pub(super) fn native((master, of_part): (Arc<Master>, StandIns)) -> ReadMaster {
        ReadMaster { master, beside: None, of_part }
    }

    /// A master of a `.vssx`.
    pub(super) fn vsdx(read: Arc<MasterRead>) -> ReadMaster {
        ReadMaster { master: Arc::clone(&read.master), beside: Some(read), of_part: StandIns::default() }
    }

    /// Adds what the file holds beside the master to what a document holds: the relationships that no field of the master says, and the PNGs that stand for its pictures.
    pub(super) fn add_beside(&self, rels: &mut Vec<Rel>, stand_ins: &mut StandIns) {
        let held = match &self.beside {
            Some(beside) => {
                rels.extend(beside.rels.iter().cloned());
                &beside.stand_ins
            }
            None => &self.of_part,
        };
        stand_ins.take_for(held, &self.master.shapes);
    }
}
