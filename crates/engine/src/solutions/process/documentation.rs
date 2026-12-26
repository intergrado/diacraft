//! The documentation of a BPMN element, a flow, a lane or a page: the row that holds it, and the text read as Markdown for every output that formats it.

use diacraft_doc::{Document, SheetRef};
use diacraft_report::markdown::{self, Documentation};
use diacraft_report::{Block, Link, Run, Target};

use crate::draw::container::sheet_categories;
use crate::draw::links;
use crate::draw::subprocess::activity::text_of as shape_data;
use crate::draw::{Reader, require_shape};
use crate::guard::catch_panic;

/// The row of an element, a flow and a page.
const DOCUMENTATION: &str = "BpmnDocumentation";

/// The row of a lane, which holds the text of its pool.
const POOL_DOCUMENTATION: &str = "BpmnPoolDocumentation";

/// The category of a lane.
const LANE: &str = "Swimlane";

/// The categories of the BPMN elements that are no lanes (without the flows and the list of a pool's lanes).
const ELEMENTS: [&str; 11] = [
    "Event",
    "Gateway",
    "Task",
    "Collapsed Sub-Process",
    "Expanded Sub-Process",
    "Data Object",
    "Data Store",
    "Message",
    "Text Annotation",
    "Group",
    "Pool",
];

/// The documentation `sheet` holds, as it is stored, whether its row is hidden or not. `None` for a sheet that is no page, BPMN element or flow, and for one without the row: a row of
/// that name on another shape is a text like any other.
pub(crate) fn text_of(doc: &Document, sheet: &SheetRef) -> Option<String> {
    let reader = Reader::new(doc);
    shape_data(&reader, sheet, row_of(&reader, sheet)?)
}

/// `text` read as Markdown as every formatted output shows it, for the preview of a text that is not stored yet: should the reader panic it is shown as typed, and a link a click would not
/// follow stays as its words.
pub fn blocks_of(text: &str) -> Documentation {
    let mut read = formatted(text);
    hold_links(&mut read);
    read
}

/// The row of shape data that holds the documentation of shape `id` of page `page`, or without `id` of the page itself; `None` for a sheet that holds no documentation and for one that is not there.
pub fn row_for(doc: &Document, page: u32, id: Option<u32>) -> Option<&'static str> {
    let sheet = match id {
        Some(id) => SheetRef::Shape(require_shape(doc, page, id).ok()?),
        None => {
            doc.page(page)?;
            SheetRef::Page(page)
        }
    };
    row_of(&Reader::new(doc), &sheet)
}

/// The documentation `sheet` holds, read as Markdown; with no block when it holds none.
pub(crate) fn read(doc: &Document, sheet: &SheetRef) -> Documentation {
    read_with(&Reader::new(doc), sheet)
}

/// [`read`] for a caller that reads many sheets and keeps its reader.
pub(crate) fn read_with(reader: &Reader<'_>, sheet: &SheetRef) -> Documentation {
    row_of(reader, sheet).map_or_else(Documentation::default, |row| read_row(reader, sheet, row))
}

/// The `BpmnDocumentation` of a lane, read as Markdown. An imported file may give a lane that row beside the one that holds the text of its pool.
pub(crate) fn read_own_of_lane(reader: &Reader<'_>, lane: &SheetRef) -> Documentation {
    read_row(reader, lane, DOCUMENTATION)
}

/// The documentation `sheet` holds, read as Markdown, when `row` is the row that holds it; `None` for any other row.
pub(crate) fn of_row(doc: &Document, sheet: &SheetRef, row: &str) -> Option<Documentation> {
    if row != DOCUMENTATION && row != POOL_DOCUMENTATION {
        return None;
    }
    (row_of(&Reader::new(doc), sheet)? == row).then(|| read(doc, sheet))
}

/// The text of the row `row` of `sheet`, read as Markdown.
fn read_row(reader: &Reader<'_>, sheet: &SheetRef, row: &str) -> Documentation {
    shape_data(reader, sheet, row).map_or_else(Documentation::default, |text| blocks_of(&text))
}

/// `text` read as Markdown. Should the reader panic, the text is shown as it was typed.
fn formatted(text: &str) -> Documentation {
    catch_panic(|| markdown::read(text)).unwrap_or_else(|_| markdown::plain(text))
}

/// Leaves as their words the links a click does not follow, and counts them. Every other address is written as a follow writes it.
fn hold_links(read: &mut Documentation) {
    let mut dropped = 0u32;
    let mut hold = |runs: &mut [Run]| dropped = dropped.saturating_add(follow_runs(runs));
    for block in &mut read.blocks {
        match block {
            Block::Text { runs, .. } => hold(runs),
            Block::Table(table) => table.header.iter_mut().chain(table.rows.iter_mut().flatten()).for_each(|cell| hold(&mut cell.runs)),
            Block::Picture(picture) => hold(&mut picture.caption),
            Block::Rule => {}
        }
    }
    read.links_dropped = read.links_dropped.saturating_add(dropped);
}

/// Holds the links of `runs` to a click's rule; runs beside each other with one link are one link, as a writer makes one of them. Gives how many are left as words.
fn follow_runs(runs: &mut [Run]) -> u32 {
    let mut dropped = 0u32;
    for group in runs.chunk_by_mut(|a, b| a.link == b.link) {
        let Some(Target::Address(address)) = group.first().and_then(|run| run.link.as_ref()).map(Link::target) else { continue };
        let followed = opened(address).and_then(|url| Link::address(&url));
        dropped = dropped.saturating_add(u32::from(followed.is_none()));
        for run in group {
            run.link.clone_from(&followed);
        }
    }
    dropped
}

/// The address a click on `address` opens, as it is written for the system, or `None` when a click opens none.
fn opened(address: &str) -> Option<String> {
    let (links::Target::Web { url } | links::Target::Mail { url }) = links::follow_address(address, "").ok()? else { return None };
    links::check_opening(&url).ok()?;
    Some(url)
}

/// The row that holds the documentation of `sheet`.
fn row_of(reader: &Reader<'_>, sheet: &SheetRef) -> Option<&'static str> {
    match sheet {
        SheetRef::Page(_) => return Some(DOCUMENTATION),
        SheetRef::Shape(_) => {}
        SheetRef::Document | SheetRef::Style(_) | SheetRef::Master(_) => return None,
    }
    if reader.is_one_d(sheet) && shape_data(reader, sheet, "BpmnConnectingObjectType").is_some() {
        return Some(DOCUMENTATION);
    }
    // An element has both the row and the category: the lanes of a plain cross-functional flowchart have the category alone.
    shape_data(reader, sheet, "BpmnElementType")?;
    let categories = sheet_categories(reader, sheet);
    let is = |word: &str| categories.iter().any(|category| category.eq_ignore_ascii_case(word));
    if is(LANE) { Some(POOL_DOCUMENTATION) } else { ELEMENTS.into_iter().any(is).then_some(DOCUMENTATION) }
}
