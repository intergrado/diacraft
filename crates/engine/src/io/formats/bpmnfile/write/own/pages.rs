//! The rows of each page: the description is the documentation of what the plane of the page names, or of the diagram of a sub-process's page, and every other row is a row of
//! the page on that element.

use std::collections::HashMap;

use diacraft_bpmn::write::model::{File, Key, Page, Plane, Process, Row};

use super::rows::{Elements, Kept};
use crate::draw::Problem;

/// The rows of the pages that sub-processes lead to, each by the key of its sub-process.
pub(super) type Embedded = HashMap<Key, Vec<Row>>;

/// Puts the rows of each page of `file` where they belong. Those of a page of a sub-process are answered, for the walk of the elements to put on it.
pub(super) fn fill(elements: &mut Elements<'_>, file: &mut File) -> Result<Embedded, Problem> {
    let mut embedded = Embedded::new();
    for page in &mut file.pages {
        let kept = elements.page(page.page)?;
        put(page, kept, &mut embedded);
    }
    Ok(embedded)
}

fn put(page: &mut Page, kept: Kept, embedded: &mut Embedded) {
    let Kept { documentation, rows, .. } = kept;
    match page.plane {
        Plane::Process => {
            if let Some(process) = process_of(page) {
                process.common.documentation = documentation;
                process.page_rows = rows;
            }
        }
        Plane::Collaboration => {
            if let Some(collaboration) = &mut page.collaboration {
                collaboration.common.documentation = documentation;
                collaboration.page_rows = rows;
            }
        }
        Plane::Activity(activity) => {
            page.diagram.documentation = documentation;
            embedded.insert(activity, rows);
        }
    }
}

/// The process that the plane of a page names: the one of what stands in no pool.
fn process_of(page: &mut Page) -> Option<&mut Process> {
    let outside = Key::PageProcess(page.page);
    let at = page.processes.iter().position(|process| process.common.key == outside).unwrap_or(0);
    page.processes.get_mut(at)
}
