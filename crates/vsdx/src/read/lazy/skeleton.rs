//! The document of a stencil without its masters' shapes: what an open reads, and what each master is read against.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, SharedVec};
use diacraft_opc::PackageOnDemand;

use super::carried::{Apart, Carried};
use super::noted_rows::NotedRows;
use crate::error::VsdxError;
use crate::limits::Limits;
use crate::ns::{VIS, rel_type};
use crate::read::master_rows::RowPart;
use crate::read::reader::Reader;
use crate::report::ReadReport;

/// What an open read: the document without its masters' shapes, and what a master is read against.
pub(super) struct Skeleton {
    pub doc: Document,
    pub report: ReadReport,
    /// The part each master's row leads to, in the document's order.
    pub parts: Vec<Option<RowPart>>,
    /// The `ID`s of the document's styles.
    pub style_ids: Arc<HashSet<u32>>,
    /// The items of DiaCraft's own that ride in the masters.
    pub carried: Carried,
    /// The document part leads to a pages index: its pages are checked against the masters.
    pub pages: bool,
    /// The root style names the default face, as a writer of DiaCraft's states it there ([`ReadReport::states_the_default_face`]).
    pub states_the_face: bool,
}

impl Skeleton {
    /// Reads the document part of `parts`, the masters index, the themes, the properties and DiaCraft's own settings. No master, page or picture is inflated.
    pub(super) fn read(parts: &PackageOnDemand, limits: &Limits) -> Result<Skeleton, VsdxError> {
        let mut reader = Reader::on_demand(parts, limits);
        reader.apart = Apart::Open(Carried::default());
        reader.package_warnings(parts.names().warnings());
        let mut rows = NotedRows::default();
        let read = reader.read_skeleton(&mut rows);
        let (doc, pages) = reader.answer(read)?;
        doc.check_limits().map_err(VsdxError::Model)?;
        let carried = match std::mem::take(&mut reader.apart) {
            Apart::Open(carried) => carried,
            _ => Carried::default(),
        };
        let report = reader.finish(Some(&doc), parts.file_bytes());
        Ok(Skeleton {
            doc,
            states_the_face: report.states_the_default_face,
            report,
            parts: rows.0,
            style_ids: Arc::clone(&reader.style_ids),
            carried,
            pages,
        })
    }

    /// The skeleton of a file whose open was refused: what a check that only looks for the refusal of a whole read needs.
    pub(super) fn none() -> Skeleton {
        Skeleton {
            doc: Document::empty(),
            report: ReadReport::default(),
            parts: Vec::new(),
            style_ids: Arc::default(),
            carried: Carried::default(),
            pages: true,
            states_the_face: false,
        }
    }
}

impl Reader<'_> {
    /// The document without what an open leaves unread, and whether it leads to a pages index.
    fn read_skeleton(&mut self, rows: &mut NotedRows) -> Result<(Document, bool), VsdxError> {
        let (mut doc, leads) = self.read_to_masters()?;
        let pages = leads.doc_rels.items.iter().any(|row| row.ty == rel_type(VIS, "pages"));
        self.read_masters(&leads.doc_rels, &mut doc, rows)?;
        self.read_themes(&leads.doc_name, &leads.doc_rels, &mut doc);
        self.read_properties(&leads.root_rels, &mut doc)?;
        self.read_diacraft(&leads.doc_rels, &mut doc)?;
        self.take_out_the_writers_cells(&mut doc);
        // The parts of the other format that DiaCraft's part carries sit beside the model, as the package's own unknown parts do.
        doc.parts = SharedVec::default();
        Ok((doc, pages))
    }
}
