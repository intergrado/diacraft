//! What the walk of a page reads with: the drawing, the one resolver, the pages that are in the file and whether the tables are wanted.

use super::{Gathered, MAX_NAME_CHARS, Namer};
use crate::draw::links::{self, Link};
use crate::draw::subprocess::{SubProcessLink, SubProcessLinks};
use crate::draw::{Reader, shapedata};
use crate::io::export::shape_links::{self, Destination, default_link};
use crate::solutions::process::documentation;
use diacraft_doc::{Document, Page, Resolver, Shape, ShapeRef, SheetRef};
use diacraft_svg::{DataRow, DataValue, PageLink};
use kurbo::{Point, Rect};
use std::collections::HashSet;

/// The most rows the data tables of one file hold in all.
pub const MAX_DATA_ROWS: usize = 100_000;

/// The most bytes of text the rows of the data tables hold in all (what is read of the drawing, before it is escaped): past it a row is left out and counted, as past
/// [`MAX_DATA_ROWS`]. The file itself is held to its own cap as well.
pub const MAX_DATA_BYTES: usize = 64 * 1024 * 1024;

/// The most blocks, table rows, cells and runs that the formatted documentations of one file hold in all. A documentation of few letters still takes this memory, and a master's text is read again for
/// each of its instances: past it a row is left out and counted, as past [`MAX_DATA_BYTES`].
pub const MAX_DATA_PIECES: usize = 1_000_000;

/// What the walk of a page reads with: the drawing, the one resolver, the reader of boxes, the pages that are in the file and whether the tables are wanted.
pub(super) struct Walk<'a, 'd> {
    pub(super) doc: &'a Document,
    pub(super) res: &'a Resolver<'d>,
    pub(super) reader: &'a Reader<'d>,
    pub(super) in_file: &'a HashSet<u32>,
    pub(super) details: bool,
}

impl Walk<'_, '_> {
    /// One shape: its default link, its other links, its marker and its shape data.
    pub(super) fn shape(
        &self,
        page: u32,
        at: &ShapeRef,
        shape: &Shape,
        subprocess: &mut SubProcessLinks<'_>,
        gathered: &mut Gathered,
        rows: &mut Vec<DataRow>,
    ) {
        let mut namer = Namer { res: self.res, at, shape, named: None };
        self.links(page, at, shape.id, &mut namer, gathered, rows);
        self.marker(page, at, shape.id, subprocess, gathered);
        if self.details {
            self.data(at, &mut namer, gathered, rows);
        }
    }

    /// The links of one shape: the default one wraps its drawing, the others are rows of its table, and what is not written is counted.
    pub(super) fn links(&self, page: u32, at: &ShapeRef, id: u32, namer: &mut Namer<'_, '_>, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let found = match links::read_links_with(self.doc, self.res, at) {
            Ok(found) => found,
            // A shape whose links cannot be read (too many rows, too much text) is one link that could not be written.
            Err(_) => {
                gathered.refused = gathered.refused.saturating_add(1);
                return;
            }
        };
        let default = default_link(&found);
        for (i, link) in found.iter().enumerate() {
            let is_default = Some(i) == default;
            // A link a person cannot reach (hidden in the shape's menu) and that is not the shape's own is not listed.
            if !is_default && link.invisible {
                continue;
            }
            let Some((made, anchor)) = checked(self.doc, link, self.in_file) else {
                gathered.refused = gathered.refused.saturating_add(1);
                continue;
            };
            // A link counts as written when the file holds it: a shape's own link always, and another link when its row is in the table (the tables may be off, or full).
            let written = if is_default {
                gathered.links.set_link(page, id, made);
                true
            } else if self.details {
                push_row(gathered, rows, link_row(namer.get(), link, made))
            } else {
                false
            };
            if written {
                wrote_link(gathered, anchor);
            }
        }
    }

    /// The links of the page itself. A page has no drawing of its own for a link to stand round, so each that is not hidden is a row of the table, under the page's name.
    pub(super) fn page_links(&self, page: &Page, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let Ok(found) = links::read_page_links(self.doc, page.id) else {
            // Links that cannot be read (too many rows, too much text) are one that could not be written.
            gathered.refused = gathered.refused.saturating_add(1);
            return;
        };
        for link in found.iter().filter(|link| !link.invisible) {
            let Some((made, anchor)) = checked(self.doc, link, self.in_file) else {
                gathered.refused = gathered.refused.saturating_add(1);
                continue;
            };
            if self.details && push_row(gathered, rows, link_row(crate::text::shown(&page.name, MAX_NAME_CHARS), link, made)) {
                wrote_link(gathered, anchor);
            }
        }
    }

    /// The marker of a shape whose sub-process page is in the file: a link of its own, beside the shape's drawing. A shape that stands in a group has none.
    fn marker(&self, page: u32, at: &ShapeRef, id: u32, subprocess: &mut SubProcessLinks<'_>, gathered: &mut Gathered) {
        if at.path.len() != 1 {
            return;
        }
        let SubProcessLink::Page(target) = subprocess.state(page, id) else { return };
        if !self.in_file.contains(&target) {
            return;
        }
        let (Some(to), Some(around)) = (self.doc.page(target), paper_box(self.reader, page, at)) else { return };
        if gathered.links.add_marker(page, id, target, &to.name, around) {
            gathered.written = gathered.written.saturating_add(1);
        }
    }

    /// The rows of the shape's data that are shown.
    fn data(&self, at: &ShapeRef, namer: &mut Namer<'_, '_>, gathered: &mut Gathered, rows: &mut Vec<DataRow>) {
        let sheet = SheetRef::Shape(at.clone());
        let Ok(listed) = shapedata::read_sheet_with(self.doc, self.res, &sheet) else {
            // Data that cannot be read (more fields or text than a shape may have) is left out of the table, and counted as a row that had no room: never left out in silence.
            gathered.left_out = gathered.left_out.saturating_add(1);
            return;
        };
        for field in listed.fields.iter().filter(|f| !f.invisible) {
            let read = documentation::of_row(self.doc, &sheet, &field.row);
            // A documentation with nothing to show gives no row.
            if read.as_ref().is_some_and(|read| read.blocks.is_empty()) {
                continue;
            }
            let label = if field.label.trim().is_empty() { field.row.clone() } else { field.label.clone() };
            let (value, plain, dropped) = match read {
                Some(read) => (DataValue::Blocks(read.blocks), read.plain, read.links_dropped),
                None => (DataValue::Text(field.shown.clone()), false, 0),
            };
            // The counts are of what the file holds: a row past the tables' room adds none.
            if push_row(gathered, rows, DataRow { shape: namer.get(), label, value }) {
                gathered.documentation_plain = gathered.documentation_plain.saturating_add(usize::from(plain));
                gathered.links_dropped = gathered.links_dropped.saturating_add(usize::try_from(dropped).unwrap_or(usize::MAX));
            }
        }
    }
}

/// The upright box of the corners of the shape at `at`, on paper in inches; `None` when a corner is not finite.
fn paper_box(reader: &Reader<'_>, page: u32, at: &ShapeRef) -> Option<Rect> {
    let per_inch = reader.units_per_inch(page);
    let corners = reader.corners(at).map(|(x, y)| Point::new(x / per_inch, y / per_inch));
    if !corners.iter().all(|p| p.is_finite()) {
        return None;
    }
    let [first, rest @ ..] = corners;
    Some(rest.into_iter().fold(Rect::from_points(first, first), |around, corner| around.union_pt(corner)))
}

/// Adds a row, or counts it left out when the tables are full: whether it was added.
pub(super) fn push_row(gathered: &mut Gathered, rows: &mut Vec<DataRow>, row: DataRow) -> bool {
    let (text, pieces) = match &row.value {
        DataValue::Text(text) => (text.len(), 0),
        DataValue::Link { text, href, .. } => (text.len().saturating_add(href.len()), 0),
        DataValue::Blocks(blocks) => blocks.iter().fold((0, 0), |(letters, pieces): (usize, usize), block| {
            (letters.saturating_add(block.text_bytes()), pieces.saturating_add(block.pieces()))
        }),
    };
    let size = row.shape.len().saturating_add(row.label.len()).saturating_add(text);
    let full = gathered.rows >= MAX_DATA_ROWS || gathered.bytes.saturating_add(size) > MAX_DATA_BYTES;
    if full || gathered.pieces.saturating_add(pieces) > MAX_DATA_PIECES {
        gathered.left_out = gathered.left_out.saturating_add(1);
        return false;
    }
    gathered.rows += 1;
    gathered.bytes = gathered.bytes.saturating_add(size);
    gathered.pieces = gathered.pieces.saturating_add(pieces);
    rows.push(row);
    true
}

/// Counts a link that the file holds, with the shape it points at, when it points at one.
fn wrote_link(gathered: &mut Gathered, anchor: Option<(u32, u32)>) {
    gathered.written = gathered.written.saturating_add(1);
    if let Some((page, shape)) = anchor {
        gathered.links.add_anchor(page, shape);
    }
}

/// The row of the table for a link of `shape`, by the name of a shape or of a page: the link's description, else its address, else where it goes.
fn link_row(shape: String, link: &Link, made: PageLink) -> DataRow {
    let said = [link.description.trim(), link.address.trim(), &made.href].into_iter().find(|text| !text.is_empty()).unwrap_or_default();
    let text = crate::text::shown(said, MAX_NAME_CHARS);
    DataRow { shape, label: "Link".to_owned(), value: DataValue::Link { text, href: made.href, new_window: made.new_window } }
}

/// What a link is written as, or `None` when it is not written, and the shape it points at, when it points at one.
fn checked(doc: &Document, link: &Link, in_file: &HashSet<u32>) -> Option<(PageLink, Option<(u32, u32)>)> {
    let title: String = link.description.trim().chars().take(MAX_NAME_CHARS).collect();
    match shape_links::destination(doc, link)? {
        Destination::Address(url) => Some((PageLink { href: url, title, new_window: link.new_window }, None)),
        Destination::Page(page) => in_file.contains(&page).then(|| (PageLink { href: format!("#page-{page}"), title, new_window: false }, None)),
        Destination::Shape { page, shape } => {
            in_file.contains(&page).then(|| (PageLink { href: format!("#shape-{page}-{shape}"), title, new_window: false }, Some((page, shape))))
        }
    }
}
