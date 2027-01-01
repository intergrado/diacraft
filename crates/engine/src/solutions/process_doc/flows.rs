//! The flows of a page in tables: the branches of an element and the messages.

use diacraft_bpmn::model::{Condition, LinkKind};
use diacraft_doc::{CellAddr, RowKey, SheetRef};
use diacraft_report::{Cell, Run, Table};

use super::content::Telling;
use super::draft::{cell, listed, table_of};
use super::page_read::PageRead;
use super::words::Label;
use crate::draw::Reader;
use crate::solutions::process::graph::{Connector, Reached};

/// The User row of a sequence flow that holds the expression of its condition.
const CONDITION: &str = "bpmn_condition";

/// The branches of an element that two or more sequence flows leave, in the order the flows were added; `None` for any other element.
pub(super) fn branches(telling: &Telling<'_, '_>, page: &PageRead<'_>, element: usize) -> Option<Table> {
    let leaving = page.graph.outgoing(element).iter().filter_map(|flow| page.graph.flows.get(*flow));
    let mut leaving: Vec<(&Connector, Condition)> = leaving
        .filter(|flow| !page.is_hidden(flow.shape))
        .filter_map(|flow| if let LinkKind::Sequence(condition) = flow.kind { Some((flow, condition)) } else { None })
        .collect();
    if leaving.len() < 2 {
        return None;
    }
    leaving.sort_by_key(|(flow, _)| flow.shape);
    let words = telling.words;
    let rows = leaving.into_iter().map(|(flow, condition)| {
        let condition = match condition {
            Condition::Default => words.of(Label::Otherwise).to_owned(),
            Condition::None | Condition::Expression => {
                page.sheet(flow.shape).and_then(|sheet| user_text(telling.reader, &sheet, CONDITION)).unwrap_or_default()
            }
        };
        vec![cell(&flow.name), cell(&condition), end(telling, page, flow.to)]
    });
    let header = [Label::Branch, Label::Condition, Label::GoesTo].map(|label| words.of(label));
    Some(table_of(&[1, 1, 1], &header, rows.collect()))
}

/// The message flows of the page, in the order they were added: from, the message and to.
pub(super) fn messages(telling: &Telling<'_, '_>, page: &PageRead<'_>) -> Table {
    let mut flows: Vec<&Connector> = page.graph.flows.iter().filter(|flow| flow.kind == LinkKind::Message && !page.is_hidden(flow.shape)).collect();
    flows.sort_by_key(|flow| flow.shape);
    let rows = flows.into_iter().map(|flow| vec![end(telling, page, flow.from), cell(&flow.name), end(telling, page, flow.to)]);
    let header = [Label::From, Label::Message, Label::To].map(|label| telling.words.of(label));
    table_of(&[1, 1, 1], &header, rows.collect())
}

/// The cell of what an end of a flow is at; empty for a loose end.
fn end(telling: &Telling<'_, '_>, page: &PageRead<'_>, end: Option<Reached>) -> Cell {
    let named: Vec<Run> = end.map(|end| page.named(telling.reader, telling.words, end)).into_iter().collect();
    listed(named)
}

/// The text of the User row `row` of `sheet`, its own or its master's, with no blank at either end.
fn user_text(reader: &Reader<'_>, sheet: &SheetRef, row: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    Some(reader.worked().text_of(sheet, &addr, &found)?.trim().to_owned())
}
