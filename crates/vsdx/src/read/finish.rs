//! What a read says when it is done: the package's own warnings, and the figures of the report.

mod set_apart;

use diacraft_doc::{CellAddr, Document, Lookup, RowKey, Value};
use diacraft_opc::Warning as OpcWarning;

use crate::VsdxError;
use crate::read::reader::Reader;
use crate::report::ReadReport;

impl Reader<'_> {
    /// The last steps on the model read whole: the rows of its lists that glue nothing are set apart, the connections its glue formulas make are added, and then the face and language cells that a writer of DiaCraft's states on the root, which are the
    /// file's and not the drawing's (`diacraft_doc::root_face`).
    pub(crate) fn complete_model(&mut self, doc: &mut Document) -> Result<(), VsdxError> {
        self.set_apart_silent_rows(doc)?;
        self.derive_glue(doc)?;
        self.take_out_the_writers_cells(doc);
        Ok(())
    }

    /// Takes the cells a writer of DiaCraft's states on the root out of `doc`: for the whole read, and for an open that reads no master. The package's `Application` is what
    /// `doc` holds of it, or what the reader holds where the model has not been given the package (an open). The report says whether the writer's face was there.
    pub(crate) fn take_out_the_writers_cells(&mut self, doc: &mut Document) {
        let props = doc.vsdx.as_deref().map_or(self.held.props_rest.as_slice(), |package| package.props_rest.as_slice());
        let names_diacraft = diacraft_doc::package_names_diacraft(props);
        let named = face_of_the_root(doc).is_some();
        diacraft_doc::root_face::taken_out(doc, names_diacraft);
        self.notes.report.states_the_default_face = named && face_of_the_root(doc).is_none();
    }

    /// The package's own warnings, as classes (`opc` words them; this counts them).
    pub(crate) fn package_warnings(&mut self, warnings: &[OpcWarning]) {
        for w in warnings {
            self.opc_warning(w);
        }
    }

    pub(crate) fn opc_warning(&mut self, w: &OpcWarning) {
        let class = match w {
            OpcWarning::BytesAfterEndRecord { .. } => "opc_bytes_after_end_record",
            OpcWarning::DirectoryItem { .. } | OpcWarning::MoreDirectoryItems { .. } => "opc_directory_item",
            OpcWarning::OrphanRelationships { .. } | OpcWarning::MoreOrphanRelationships { .. } => "opc_orphan_relationships",
            OpcWarning::DuplicateDefault { .. } => "opc_duplicate_default",
            OpcWarning::DuplicateOverride { .. } => "opc_duplicate_override",
            OpcWarning::IncompleteContentTypeEntry { .. } => "opc_incomplete_content_type_entry",
            OpcWarning::IncompleteRelationship { .. } => "opc_incomplete_relationship",
            OpcWarning::DuplicateRelationshipId { .. } => "opc_duplicate_relationship_id",
        };
        self.notes.warn(class, || w.to_string());
        // A warning that stands for many counts them all.
        if let OpcWarning::MoreDirectoryItems { count } | OpcWarning::MoreOrphanRelationships { count } = w
            && let Some(n) = self.notes.report.warning_counts.get_mut(class)
        {
            *n = n.saturating_add((*count as u64).saturating_sub(1));
        }
    }

    /// Fills in the report once the document is built.
    pub(crate) fn finish(&mut self, doc: Option<&Document>, file_bytes: usize) -> ReadReport {
        let mut report = std::mem::take(&mut self.notes.report);
        let stats = &mut report.stats;
        stats.file_bytes = file_bytes as u64;
        stats.zip_rows = self.pkg.rows();
        stats.parts = self.pkg.parts().count();
        stats.uncompressed_bytes = self.pkg.parts().map(|p| self.len_of(p) as u64).fold(0u64, u64::saturating_add);
        stats.max_part_bytes = self.pkg.parts().map(|p| self.len_of(p) as u64).max().unwrap_or(0);
        stats.max_part_name_bytes = self.pkg.parts().map(str::len).max().unwrap_or(0);
        stats.content_type_rows = self.pkg.content_types().defaults.len().saturating_add(self.pkg.content_types().overrides.len());
        stats.max_rels_bytes = self.max_rels_bytes;
        stats.max_rels_rows = self.max_rels_rows;
        stats.max_xml_items = self.xml.items;
        stats.max_xml_depth = self.xml.depth;
        stats.max_xml_attr_bytes = self.xml.attr_bytes;
        // A refused file has no document: the counts are those of what had been read.
        stats.styles = doc.map_or(self.styles_read, |d| d.styles.len());
        stats.masters = doc.map_or(self.masters_read, |d| d.masters.len());
        stats.pages = doc.map_or(self.pages_read, |d| d.pages.len());
        stats.shapes = self.caps.shapes.saturating_sub(self.shapes_left).saturating_sub(self.markers);
        stats.max_shape_depth = self.max_shape_depth;
        let sheets = self.sheets.stats();
        stats.cells = sheets.cells;
        stats.items = sheets.items;
        stats.xml_bytes = self.limits.max_xml_bytes.saturating_sub(self.xml_bytes_left);
        stats.formula_nodes = sheets.formula_nodes;
        stats.max_cells_in_one_place = sheets.max_cells_in_one_place;
        stats.max_sections_in_a_sheet = sheets.max_sections_in_a_sheet;
        stats.max_rows_in_a_section = sheets.max_rows_in_a_section;
        stats.media_bytes = self.media.bytes;
        stats.memory_bytes = sheets.bytes;
        stats.memory_peak = sheets.bytes_peak;
        stats.max_tree_bytes = self.xml.tree_bytes;
        stats.connects = self.connects;
        report.stats.formula_cells = sheets.formula_cells;
        report
    }
}

/// The face that the root style of `doc` names in its first row of letters.
fn face_of_the_root(doc: &Document) -> Option<&str> {
    match doc.style(0)?.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Font")) {
        Lookup::Found(cell) => cell.value.as_ref().map(Value::text),
        _ => None,
    }
}
