//! Whether a page is a BPMN page: the drawing's rule set `BPMN 2.0`, or a BPMN element on the page. The answer of the walk is kept with the page's version, so that no
//! command walks a page twice.

use std::cell::RefCell;
use std::sync::{Arc, Weak};

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, Owner, Page, ShapeRef};

use crate::draw::Reader;
use crate::solutions::process::graph;
use crate::validate::rule_sets::BPMN_SET;

/// The most answers that are kept, the newest first.
const KEPT: usize = 16;

thread_local! {
    static ANSWERS: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

/// The answer for one version of a page: of the page, and of the masters its shapes take their rows from. What is written gets a new allocation while these hold the old one.
struct Kept {
    page: Weak<Page>,
    masters: Option<Weak<Masters>>,
    holds_element: bool,
}

/// What the list of a drawing's masters is behind.
type Masters = Vec<Arc<Vec<Arc<Master>>>>;

/// Whether the page `page` is a BPMN page: the drawing holds a rule set whose `NameU` is `BPMN 2.0`, switched on or off, or the page holds a BPMN element. `false` for a page
/// that is not there.
pub(crate) fn is_bpmn_page(doc: &Document, page: u32) -> bool {
    let Some(on) = doc.pages.iter().find(|held| held.id == page) else { return false };
    if doc.validation.rule_sets.iter().any(|set| &*set.name_u == BPMN_SET) {
        return true;
    }
    let masters = doc.masters.top_arc();
    if let Some(known) = kept(on, masters) {
        return known;
    }
    let holds = holds_element(doc, on);
    keep(on, masters, holds);
    holds
}

fn kept(page: &Arc<Page>, masters: Option<&Arc<Masters>>) -> Option<bool> {
    ANSWERS.with_borrow(|answers| {
        let same =
            |answer: &&Kept| Weak::as_ptr(&answer.page) == Arc::as_ptr(page) && answer.masters.as_ref().map(Weak::as_ptr) == masters.map(Arc::as_ptr);
        answers.iter().find(same).map(|answer| answer.holds_element)
    })
}

fn keep(page: &Arc<Page>, masters: Option<&Arc<Masters>>, holds_element: bool) {
    let answer = Kept { page: Arc::downgrade(page), masters: masters.map(Arc::downgrade), holds_element };
    ANSWERS.with_borrow_mut(|answers| {
        answers.retain(|held| held.page.strong_count() > 0);
        answers.truncate(KEPT - 1);
        answers.insert(0, answer);
    });
}

/// Whether the page holds a BPMN element: a walk with a list of its own that stops at the first.
fn holds_element(doc: &Document, page: &Page) -> bool {
    let reader = Reader::new(doc);
    let mut levels = vec![(&page.shapes, 0_usize)];
    let mut path: Vec<u32> = Vec::new();
    let mut seen = 0_usize;
    while let Some(level) = levels.last_mut() {
        let (list, place) = (level.0, level.1);
        level.1 = place.saturating_add(1);
        let Some(shape) = list.get(place) else {
            levels.pop();
            continue;
        };
        // A deleted member is no shape of the page.
        if shape.del {
            continue;
        }
        seen = seen.saturating_add(1);
        let Ok(step) = u32::try_from(place) else { return false };
        if seen > MAX_SHAPES_PER_PAGE {
            return false;
        }
        path.truncate(levels.len().saturating_sub(1));
        path.push(step);
        // A shape with no master and no Shape Data of its own holds none of the rows asked for.
        let may_hold = shape.master.is_some() || shape.sheet.sections.iter().any(|section| section.name.as_str() == "Property");
        if may_hold && graph::is_element(&reader, &ShapeRef { owner: Owner::Page(page.id), path: path.clone() }) {
            return true;
        }
        if !shape.children.is_empty() && levels.len() < MAX_SHAPE_DEPTH {
            levels.push((&shape.children, 0));
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/process/bpmn_page/tests.rs"]
mod tests;
