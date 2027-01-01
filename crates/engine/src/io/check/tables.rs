//! What a save that wrote words into tables says to the check after it: the words of the cells, the tables whose markup it wrote anew and the pictures beside them that it took out or put back.

use std::collections::HashSet;

use diacraft_doc::{Document, Format, Owner, RawNode, Shape, SharedVec, Text, TextPart, local_name};
use diacraft_odg::table::edit::{CellEdit, TableEdits};
use diacraft_opc::name::lenient_decode;

use super::{Rewritten, Said};

/// What a save says of one cell that was changed since the file was read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct CellWords {
    /// Row and column.
    pub(crate) at: (u32, u32),
    /// The rows and columns that the cell covers as it is drawn.
    pub(crate) spans: (u32, u32),
    /// The words, without white space.
    pub(crate) words: String,
    /// The text holds a field or an element of the file's own, whose characters the words do not count.
    pub(crate) more: bool,
}

impl CellWords {
    fn of(cell: &CellEdit) -> CellWords {
        let (words, more) = words_of(cell.new.text.as_deref());
        CellWords { at: (cell.row, cell.column), spans: cell.spans, words, more }
    }
}

impl Said {
    /// Adds what a save of the tables of `edits`, into the drawing `doc` with its tables as object shapes, says of them.
    pub(crate) fn of_tables(&mut self, doc: &Document, edits: &TableEdits) {
        for (&(page, shape), edit) in edits {
            self.tables.insert((page, shape), edit.cells.iter().map(CellWords::of).collect());
            if !edit.writes_into_file() {
                continue;
            }
            self.unwritten.insert((page, shape));
            if edit.cells.iter().any(|cell| cell.differs)
                && let Some(object) = shape_of(doc, page, shape)
            {
                if edit.as_read { &mut self.put_back } else { &mut self.gone }.extend(pictures(object));
            }
        }
    }
}

/// The parts that saves took out of the file and that none put back: those that the saves before took out, `earlier`, with what this one said.
pub(super) fn gone_by_now(earlier: &HashSet<String>, said: &Said) -> HashSet<String> {
    earlier.iter().filter(|part| !said.put_back.contains(*part)).chain(&said.gone).cloned().collect()
}

/// What the saves into a file start from after the model writer made it, of which it said `said`.
pub(crate) fn after_the_model(said: Said) -> Rewritten {
    let shape_ids = said.unwritten.iter().map(|&(page, shape)| (Owner::Page(page), shape)).collect();
    Rewritten { of_the_model: true, muted: said.muted, shape_ids, gone: said.gone, ..Rewritten::default() }
}

/// `doc` without the parts of the file named in `gone`; `None` when it holds none of them.
pub(super) fn without_parts(doc: &Document, gone: &HashSet<String>) -> Option<Document> {
    let goes = |part: &diacraft_doc::Part| part.format == Format::Odf && gone.contains(&*part.name);
    if gone.is_empty() || !doc.parts.iter().any(|part| goes(part)) {
        return None;
    }
    let mut without = doc.clone();
    without.parts = SharedVec::from_vec(doc.parts.iter().filter(|part| !goes(part)).cloned().collect());
    Some(without)
}

fn words_of(text: Option<&Text>) -> (String, bool) {
    let mut words = String::new();
    let mut more = false;
    for part in text.map_or(&[][..], |text| &text.parts) {
        match part {
            TextPart::Chars(chars) => words.extend(chars.chars().filter(|c| !c.is_whitespace())),
            TextPart::Fld { .. } | TextPart::OdfRaw(_) => more = true,
            _ => {}
        }
    }
    (words, more)
}

fn shape_of(doc: &Document, page: u32, shape: u32) -> Option<&Shape> {
    let page = doc.pages.iter().find(|candidate| candidate.id == page)?;
    page.shapes.walk().map(|(found, _)| found).into_iter().find(|found| found.id == shape).map(|found| &**found)
}

/// The parts that the pictures beside the table of `object` link.
fn pictures(object: &Shape) -> impl Iterator<Item = String> {
    let kept = object.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter());
    kept.filter_map(|placed| match &placed.node {
        RawNode::Element(element) if local_name(&element.name) == "image" => element.attrs.get("xlink:href"),
        _ => None,
    })
    .map(|link| lenient_decode(link.strip_prefix("./").unwrap_or(link)))
}
