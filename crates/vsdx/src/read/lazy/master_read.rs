//! One master read alone, with what a whole read of the file puts beside it in the document.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::standin::StandIns;
use diacraft_doc::{Document, Master, Rel};
use diacraft_sheetxml::model::held_bytes_of;

use crate::report::ReadReport;

/// One master read alone, with what a whole read of the file puts beside it in the document.
#[derive(Clone, Debug)]
pub struct MasterRead {
    /// The master, as it is in the document of a whole read.
    pub master: Arc<Master>,
    /// The relationships of the master's part that no field of the master says (an embedded object, a control): the rows of `VsdxHeld::rels` whose source is `Master::part_name`.
    pub rels: Vec<Rel>,
    /// The PNGs of the file that stand for the pictures of this master that are not drawn from their own bytes (`Document::stand_ins`).
    pub stand_ins: StandIns,
    /// What reading this one part said and counted.
    pub report: ReadReport,
}

/// The bytes `master` holds with what is beside it: its model, each picture it shows once, the PNGs of `stand_ins` that stand for its pictures, and `rels`.
pub(super) fn master_bytes(master: &Arc<Master>, stand_ins: &StandIns, rels: &[Rel]) -> u64 {
    let mut one = Document::empty();
    one.masters.push(Arc::clone(master));
    let mut seen: HashSet<usize> = HashSet::new();
    let shown = master.shapes.walk().filter_map(|(shape, _)| shape.foreign.as_ref()?.picture.as_ref());
    let pictures =
        shown.filter(|media| seen.insert(Arc::as_ptr(&media.bytes).addr())).fold(0u64, |sum, media| sum.saturating_add(media.bytes.len() as u64));
    let texts = |rel: &Rel| [&rel.source, &rel.id, &rel.kind, &rel.target].iter().fold(size_of::<Rel>(), |sum, text| sum.saturating_add(text.len()));
    let rows = rels.iter().fold(0u64, |sum, rel| sum.saturating_add(texts(rel) as u64));
    held_bytes_of([&one], u64::MAX).saturating_add(pictures).saturating_add(stand_ins.bytes()).saturating_add(rows)
}
