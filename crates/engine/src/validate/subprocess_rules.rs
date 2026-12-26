//! The two checks of the pages that sub-processes lead to, each one walk of the drawing.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Owner, Page, ShapeRef, ShapeType, SheetRef};

use crate::draw::Reader;
use crate::draw::container::Holders;
use crate::draw::subprocess::activity::text_of;
use crate::draw::subprocess::{SubProcessLink, SubProcessLinks};

/// What the two rules raise, each walked once in a check, and only when a set asks for it.
#[derive(Default)]
pub(crate) struct Findings {
    without_page: Option<Raised>,
    pools: Option<Raised>,
}

/// The shapes that raise a rule, by page, in the order the pages hold them.
type Raised = HashMap<u32, Vec<u32>>;

impl Findings {
    /// The collapsed sub-processes of page `page`, Call Activities among them, that lead to no page and to no other document.
    pub(crate) fn without_page(&mut self, doc: &Document, page: u32) -> &[u32] {
        self.without_page.get_or_insert_with(|| without_page(doc)).get(&page).map_or(&[], Vec::as_slice)
    }

    /// The frames of the pools of page `page`, when an embedded sub-process leads there.
    pub(crate) fn pools(&mut self, doc: &Document, page: u32) -> &[u32] {
        self.pools.get_or_insert_with(|| pools_on_sub_process_pages(doc)).get(&page).map_or(&[], Vec::as_slice)
    }
}

fn without_page(doc: &Document) -> Raised {
    let reader = Reader::new(doc);
    let mut links = SubProcessLinks::states_only(doc);
    let mut raised = Raised::new();
    for page in doc.pages.iter().filter(|page| !page.background) {
        for (id, sheet) in top_shapes(page) {
            if is_collapsed_sub_process(&reader, &sheet) && matches!(links.state(page.id, id), SubProcessLink::None | SubProcessLink::Missing) {
                raised.entry(page.id).or_default().push(id);
            }
        }
    }
    raised
}

fn pools_on_sub_process_pages(doc: &Document) -> Raised {
    let led = led_to_by_embedded(doc);
    let mut raised = Raised::new();
    for page in doc.pages.iter().filter(|page| !page.background && led.contains(&page.id)) {
        // Only a page with more shapes than a page may have cannot be read, and then it holds no pool that is checked.
        let Ok(holders) = Holders::read(doc, page.id) else { continue };
        let frames = top_shapes(page).filter(|(id, _)| holders.is_pool_frame(*id).unwrap_or(false)).map(|(id, _)| id);
        raised.insert(page.id, frames.collect());
    }
    raised
}

/// The pages that at least one embedded activity leads to: a shape whose activity type says something and whose boundary is not Call.
fn led_to_by_embedded(doc: &Document) -> HashSet<u32> {
    let reader = Reader::new(doc);
    let mut links = SubProcessLinks::states_only(doc);
    let mut led = HashSet::new();
    for page in doc.pages.iter() {
        for (id, sheet) in top_shapes(page) {
            let is_embedded = text_of(&reader, &sheet, "BpmnActivityType").is_some() && !says(&reader, &sheet, "BpmnBoundaryType", "Call");
            if is_embedded && let SubProcessLink::Page(to) = links.state(page.id, id) {
                led.insert(to);
            }
        }
    }
    led
}

/// Each shape that stands on the page itself, but the guides, with its sheet.
fn top_shapes(page: &Page) -> impl Iterator<Item = (u32, SheetRef)> {
    let shapes = page.shapes.iter().enumerate().filter(|(_, shape)| !shape.del && shape.kind != ShapeType::Guide);
    shapes.map(|(at, shape)| (shape.id, SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(at).unwrap_or(u32::MAX)))))
}

/// Whether the shape's activity type is Sub-Process and it is collapsed.
fn is_collapsed_sub_process(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    says(reader, sheet, "BpmnActivityType", "Sub-Process")
        && text_of(reader, sheet, "BpmnIsCollapsed")
            .is_some_and(|text| text.eq_ignore_ascii_case("TRUE") || text.trim().parse::<f64>().is_ok_and(|number| number != 0.0))
}

/// Whether the Shape Data row `row` holds `word`, in any letter case.
fn says(reader: &Reader<'_>, sheet: &SheetRef, row: &str, word: &str) -> bool {
    text_of(reader, sheet, row).is_some_and(|text| text.eq_ignore_ascii_case(word))
}
