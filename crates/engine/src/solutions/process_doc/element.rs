//! The section of one element: its heading, its documentation, the table of what it is, and its branches.

use diacraft_report::{Cell, Link, Run};

use super::content::Telling;
use super::draft::{Draft, cell, table_of};
use super::flows::branches;
use super::page_read::{PageRead, page_anchor};
use super::roles::{ROLES, names};
use super::tree::Told;
use super::words::{Label, kind_with_marks};
use crate::draw::Problem;
use crate::draw::shapedata::read_capped;
use crate::draw::subprocess::SubProcessLink;
use crate::solutions::process::documentation;

/// The Shape Data rows that the other parts of a section tell, beside those of [`ROLES`]: the ID, the name, the documentation and the rows the kind is read from.
const TOLD_ROWS: [&str; 17] = [
    "BpmnId",
    "BpmnName",
    "BpmnDocumentation",
    "BpmnPoolDocumentation",
    "BpmnElementType",
    "BpmnEventType",
    "BpmnTriggerOrResult",
    "BpmnActivityType",
    "BpmnTaskType",
    "BpmnBoundaryType",
    "BpmnLoopType",
    "BpmnIsForCompensation",
    "BpmnIsATransaction",
    "BpmnAdHoc",
    "BpmnGatewayType",
    "BpmnExclusiveType",
    "BpmnMarkerVisible",
];

/// The parts of the width of a table whose first column names its rows.
const HEAD_AND_VALUE: [u16; 2] = [1, 3];

/// Tells the element `told` of `page` in a section of the level `level`.
pub(super) fn tell(telling: &Telling<'_, '_>, page: &PageRead<'_>, told: Told, level: usize, draft: &mut Draft) -> Result<(), Problem> {
    let Some(of) = page.graph.elements.get(told.element) else { return Ok(()) };
    let (Some(section), Some(sheet)) = (page.sections.get(&of.shape), page.sheet(of.shape)) else { return Ok(()) };
    draft.chapter(level, &section.heading, section.anchor.clone())?;
    draft.documentation(documentation::read_with(telling.reader, &sheet), level)?;
    let words = telling.words;
    let mut rows: Vec<Vec<Cell>> = vec![vec![cell(words.of(Label::Kind)), cell(&kind_with_marks(words, of.kind))]];
    let lane = of.lane.and_then(|lane| page.graph.lanes.get(lane)).filter(|lane| !lane.name.is_empty() && !page.is_hidden(lane.shape));
    if let Some(lane) = lane {
        rows.push(vec![cell(words.of(Label::Lane)), cell(&lane.name)]);
    }
    for (row, role) in ROLES {
        let named = names(telling.reader, &sheet, row);
        if !named.is_empty() {
            rows.push(vec![cell(words.of(role)), cell(&named.join("; "))]);
        }
    }
    if let Some(leads_to) = sub_process_page(telling, of.subprocess) {
        rows.push(vec![cell(words.of(Label::SubProcessPage)), Cell { runs: vec![leads_to] }]);
    }
    if telling.choices.shape_data {
        let (listed, _) = read_capped(telling.reader.doc(), telling.reader.resolver(), &sheet)?;
        let is_told = |row: &str| TOLD_ROWS.contains(&row) || ROLES.iter().any(|(role, _)| *role == row);
        let others = listed.fields.iter().filter(|field| !field.invisible && !field.shown.trim().is_empty() && !is_told(&field.row));
        rows.extend(others.map(|field| vec![cell(label_of(&field.label, &field.row)), cell(&field.shown)]));
    }
    draft.table(table_of(&HEAD_AND_VALUE, &[], rows))?;
    branches(telling, page, told.element).map_or(Ok(()), |table| draft.table(table))
}

/// The label of a Shape Data row, or its name when it has none.
pub(super) fn label_of<'t>(label: &'t str, row: &'t str) -> &'t str {
    if label.trim().is_empty() { row } else { label }
}

/// The name of the sub-process page that `link` leads to, a link to its chapter when the report has it.
fn sub_process_page(telling: &Telling<'_, '_>, link: SubProcessLink) -> Option<Run> {
    let SubProcessLink::Page(id) = link else { return None };
    let page = telling.reader.doc().page(id)?;
    Some(Run { link: telling.told.contains(&id).then(|| Link::anchor(page_anchor(id))), ..Run::plain(&*page.name) })
}
