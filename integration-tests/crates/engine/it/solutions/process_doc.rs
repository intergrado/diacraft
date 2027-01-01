//! What the process report of a drawing tells: of drawings made by the commands a person has, with the cells written by hand that no command writes.

pub(crate) mod process_document;
pub(crate) mod process_document_word;

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, RowKey, SheetRef, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::process_doc::{self, Kinds, Made, Options, Order, PagePictures, Pages, Words};
use diacraft_render::Renderer;
use diacraft_render::print::PrintColor;
use diacraft_report::html::{self, Options as Bounds};
use diacraft_report::{Block, Cell as TableCell, Outline, Run, Table, Target, TextKind};
use serde_json::json;

use super::process_graph::{approval, drop_at, join, put_in};
use crate::run;

const NONE: Kinds = Kinds { activities: false, gateways: false, events: false, data: false };

fn doc(s: &Session) -> Document {
    s.document().unwrap().clone()
}

fn blank() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    s
}

fn made(doc: &Document, options: &Options) -> Made {
    process_doc::build(doc, None, options, &Words::default()).unwrap()
}

/// The report of `doc` with no choice made.
fn plain(doc: &Document) -> Made {
    made(doc, &Options::default())
}

/// The numbers and the texts of the listed headings.
fn outline(made: &Made) -> Vec<(String, String)> {
    Outline::of(&made.report).entries().iter().map(|entry| (entry.number.clone(), entry.text.clone())).collect()
}

/// The texts of the headings whose numbers have `parts` parts.
fn at_level(made: &Made, parts: usize) -> Vec<String> {
    outline(made).into_iter().filter(|(number, _)| number.split('.').count() == parts).map(|(_, text)| text).collect()
}

fn text(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect()
}

/// The text of a cell, each link in square brackets.
fn shown(cell: &TableCell) -> String {
    cell.runs.iter().map(|run| if run.link.is_some() { format!("[{}]", run.text) } else { run.text.clone() }).collect()
}

/// The blocks between the heading `heading` and the next one.
fn below<'m>(made: &'m Made, heading: &str) -> Vec<&'m Block> {
    let is_heading = |block: &Block| matches!(block, Block::Text { kind: TextKind::Heading { .. }, .. });
    let blocks = made.report.blocks();
    let at = blocks.iter().position(|block| matches!(block, Block::Text { runs, .. } if is_heading(block) && text(runs) == heading));
    let at = at.unwrap_or_else(|| panic!("no heading {heading} in {:?}", outline(made)));
    blocks[at + 1..].iter().take_while(|block| !is_heading(block)).collect()
}

fn has_heading(made: &Made, heading: &str) -> bool {
    let mut headings = made.report.blocks().iter().filter_map(|block| match block {
        Block::Text { kind: TextKind::Heading { .. }, runs } => Some(text(runs)),
        _ => None,
    });
    headings.any(|told| told == heading)
}

/// The tables below the heading `heading`, their rows as text.
fn tables(made: &Made, heading: &str) -> Vec<Vec<Vec<String>>> {
    let rows = |table: &Table| table.rows.iter().map(|row| row.iter().map(shown).collect()).collect();
    below(made, heading).into_iter().filter_map(|block| if let Block::Table(table) = block { Some(rows(table)) } else { None }).collect()
}

/// What the table of the element `name` says beside `head`.
fn told_of(made: &Made, name: &str, head: &str) -> Option<String> {
    tables(made, name).into_iter().next()?.into_iter().find(|row| row[0] == head).map(|row| row[1].clone())
}

/// The `ID` of the shape of the page 1 whose element or flow is called `name`.
fn named(s: &mut Session, name: &str) -> u32 {
    let graph = run(s, "bpmn.graph", json!({"page": 1}));
    let all = ["elements", "flows"].into_iter().flat_map(|key| graph[key].as_array().unwrap());
    let found = all.into_iter().find(|told| told["name"] == name).unwrap_or_else(|| panic!("no {name} in {graph}"));
    u32::try_from(found["shape"].as_u64().unwrap()).unwrap()
}

/// Writes the cell `cell` of the row `row` as a file may hold it.
fn write(doc: &mut Document, sheet: &SheetRef, (section, row, cell): (&str, &str, &str), value: &str) {
    let addr = CellAddr::in_row(section, None, RowKey::name(row), cell);
    doc.write_cell(sheet, &addr, CellEdit::Cell(Cell::text_constant(value)), WriteOrigin::Drawing).unwrap();
}

fn sheet_of(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap())
}

fn hold(doc: &mut Document, id: u32, row: &str, value: &str) {
    let sheet = sheet_of(doc, id);
    write(doc, &sheet, ("Property", row, "Value"), value);
}

fn only(kinds: Kinds) -> Options {
    Options { kinds: Some(kinds), ..Options::default() }
}

/// The shapes on a page without a pool, dropped one beside the other.
fn without_pool() -> Session {
    let mut s = blank();
    let steps = [("start-event", "Start"), ("task", "Enter"), ("gateway", "OK?"), ("task", "Pay"), ("end-event", "End"), ("end-event", "Rejected")];
    let mut x = 0.0;
    let ids = steps.map(|(master, name)| {
        x += 1.5;
        drop_at(&mut s, master, name, x, 5.0)
    });
    for (name, from, to) in [("", 0, 1), ("", 1, 2), ("Yes", 2, 3), ("No", 2, 5), ("", 3, 4)] {
        join(&mut s, "sequence-flow", name, ids[from], ids[to]);
    }
    s
}

#[test]
fn an_approval_is_told_pool_by_pool_in_the_order_it_flows() {
    let (mut s, _) = approval();
    let graph = run(&mut s, "bpmn.graph", json!({"page": 1}));
    let pool = graph["pools"][0]["name"].as_str().filter(|name| !name.is_empty()).unwrap_or("Pool").to_owned();
    let doc = doc(&s);
    let made = plain(&doc);
    let page = doc.page(1).unwrap().name.to_string();
    let steps = ["Start", "Enter", "OK?", "Pay", "End", "Rejected"];
    let mut wanted = vec![("1".to_owned(), page.clone()), ("1.1".to_owned(), pool)];
    wanted.extend(steps.iter().zip(1..).map(|(name, at)| (format!("1.1.{at}"), (*name).to_owned())));
    assert_eq!(outline(&made), wanted);
    assert_eq!(steps.map(|name| told_of(&made, name, "Lane").unwrap()), ["Clerk", "Clerk", "Boss", "Clerk", "Clerk", "Boss"]);
    assert_eq!(
        steps.map(|name| told_of(&made, name, "Kind").unwrap()),
        ["Start Event", "Task", "Exclusive Gateway", "Task", "End Event", "End Event"]
    );
    assert_eq!(tables(&made, "OK?")[1], [["Yes", "", "[Pay]"], ["No", "", "[Rejected]"]]);
    assert_eq!(steps.map(|name| tables(&made, name).len()), [1, 1, 2, 1, 1, 1], "one flow is no branch");
    assert_eq!((made.counts.elements, made.counts.pages.len(), made.counts.resources), (6, 1, 0));
    assert_eq!((made.counts.pages[0].id, made.counts.pages[0].name.as_str(), made.counts.pages[0].elements), (1, page.as_str(), 6));
    assert!(!has_heading(&made, "Messages") && !has_heading(&made, "Notes") && !has_heading(&made, "Resources"));
}

#[test]
fn elements_of_no_pool_stand_right_below_the_page_or_in_the_last_chapter() {
    let made_without = plain(&doc(&without_pool()));
    let numbers: Vec<String> = outline(&made_without).into_iter().map(|(number, _)| number).collect();
    assert_eq!(numbers, ["1", "1.1", "1.2", "1.3", "1.4", "1.5", "1.6"]);
    assert_eq!(told_of(&made_without, "Pay", "Lane"), None);
    let (mut s, _) = approval();
    drop_at(&mut s, "pool", "", 5.0, 40.0);
    drop_at(&mut s, "task", "Alone", 60.0, 60.0);
    let made = plain(&doc(&s));
    let chapters: Vec<(String, String)> = outline(&made).into_iter().filter(|(number, _)| number.split('.').count() == 2).collect();
    assert_eq!(chapters.len(), 3, "{chapters:?}");
    assert_eq!(chapters[2], ("1.3".to_owned(), "Outside the pools".to_owned()));
    assert_eq!(outline(&made).last().unwrap(), &("1.3.1".to_owned(), "Alone".to_owned()));
}

/// As far as the report goes.
#[test]
fn the_order_chosen_holds_for_every_chapter() {
    let doc = doc(&without_pool());
    let by = |order: Order| at_level(&made(&doc, &Options { order: Some(order), ..Options::default() }), 2);
    assert_eq!(by(Order::Name), ["End", "Enter", "OK?", "Pay", "Rejected", "Start"]);
    assert_eq!(by(Order::Flow), ["Start", "Enter", "OK?", "Pay", "End", "Rejected"]);
    assert_eq!(by(Order::Drawing), ["Start", "Enter", "OK?", "Pay", "End", "Rejected"]);
}

#[test]
fn a_branch_tells_its_condition_and_goes_to_a_section_only_when_there_is_one() {
    let mut s = without_pool();
    let (yes, no) = (named(&mut s, "Yes"), named(&mut s, "No"));
    run(&mut s, "shapedata.set", json!({"id": no, "row": "BpmnConditionType", "value": "Default"}));
    let mut doc = doc(&s);
    let flow = sheet_of(&doc, yes);
    write(&mut doc, &flow, ("User", "bpmn_condition", "Value"), "amount < 100");
    let all = plain(&doc);
    assert_eq!(tables(&all, "OK?")[1], [["Yes", "amount < 100", "[Pay]"], ["No", "Otherwise", "[Rejected]"]]);
    let gateways = made(&doc, &only(Kinds { gateways: true, ..NONE }));
    assert_eq!(at_level(&gateways, 2), ["OK?"]);
    assert_eq!(tables(&gateways, "OK?")[1], [["Yes", "amount < 100", "Pay"], ["No", "Otherwise", "Rejected"]]);
}

#[test]
fn what_is_inside_a_sub_process_stands_one_level_below_it_and_in_its_place_without_it() {
    let mut s = blank();
    let start = drop_at(&mut s, "start-event", "Start", 1.0, 5.0);
    let outer = drop_at(&mut s, "expanded-sub-process", "Handle", 6.0, 5.0);
    let inside = [("start-event", "Opened"), ("task", "Look"), ("end-event", "Closed")].map(|(master, name)| {
        let id = drop_at(&mut s, master, name, 6.0, 5.0);
        put_in(&mut s, id, outer);
        id
    });
    let last = drop_at(&mut s, "end-event", "End", 12.0, 5.0);
    for (from, to) in [(start, outer), (inside[0], inside[1]), (inside[1], inside[2]), (outer, last)] {
        join(&mut s, "sequence-flow", "", from, to);
    }
    let doc = doc(&s);
    let numbered = |made: &Made| outline(made).into_iter().skip(1).map(|(number, name)| format!("{number} {name}")).collect::<Vec<_>>();
    assert_eq!(numbered(&plain(&doc)), ["1.1 Start", "1.2 Handle", "1.2.1 Opened", "1.2.2 Look", "1.2.3 Closed", "1.3 End"]);
    let events = made(&doc, &only(Kinds { events: true, ..NONE }));
    assert_eq!(numbered(&events), ["1.1 Start", "1.2 Opened", "1.3 Closed", "1.4 End"]);
}

/// Its last part.
#[test]
fn a_collapsed_sub_process_leads_to_its_page_when_the_report_has_it() {
    let mut s = blank();
    let call = drop_at(&mut s, "call-activity", "Bill", 5.0, 5.0);
    run(&mut s, "page.add", json!({"name": "Billing"}));
    run(&mut s, "hyperlink.add", json!({"page": 1, "ids": [call], "links": [{"sub_address": "Billing"}]}));
    let doc = doc(&s);
    let of = |pages: Pages| told_of(&made(&doc, &Options { pages: Some(pages), ..Options::default() }), "Bill", "Sub-process page");
    assert_eq!(of(Pages::All).as_deref(), Some("[Billing]"));
    assert_eq!(of(Pages::These(vec![1])).as_deref(), Some("Billing"));
    assert_eq!(at_level(&plain(&doc), 1).len(), 1, "the page without a BPMN element is not told unasked");
}

#[test]
fn the_resources_stand_last_with_the_activities_that_name_them() {
    let mut s = without_pool();
    let enter = named(&mut s, "Enter");
    let mut doc = doc(&s);
    for (row, value) in [("BpmnResources", "Clerk;Auditor"), ("BpmnResource_1", "Clerk"), ("BpmnResource_2", "Auditor")] {
        write(&mut doc, &SheetRef::Document, ("User", row, "Value"), value);
    }
    write(&mut doc, &SheetRef::Document, ("User", "BpmnResource_2_Kind", "Value"), "Entity");
    hold(&mut doc, enter, "BpmnResponsible", " Clerk ;clerk;");
    hold(&mut doc, enter, "BpmnConsulted", "");
    let all = plain(&doc);
    assert_eq!(told_of(&all, "Enter", "Responsible").as_deref(), Some("Clerk"));
    assert!(["Accountable", "Consulted", "Informed"].iter().all(|role| told_of(&all, "Enter", role).is_none()));
    assert_eq!(outline(&all).last().unwrap(), &("2".to_owned(), "Resources".to_owned()));
    assert_eq!(tables(&all, "Resources")[0], [["Clerk", "Role", "[Enter]"], ["Auditor", "Entity", ""]]);
    assert_eq!(all.counts.resources, 2);
    let used = made(&doc, &Options { unused_resources: Some(false), ..Options::default() });
    assert_eq!(tables(&used, "Resources")[0], [["Clerk", "Role", "[Enter]"]]);
    hold(&mut doc, enter, "BpmnInformed", "Case Clerk");
    assert_eq!(tables(&plain(&doc), "Resources")[0][2], ["Case Clerk", "", "[Enter]"], "a name the list lacks");
}

#[test]
fn a_resource_that_a_page_left_out_names_is_used_all_the_same() {
    let mut s = without_pool();
    let enter = named(&mut s, "Enter");
    run(&mut s, "page.add", json!({"name": "Other"}));
    let mut doc = doc(&s);
    write(&mut doc, &SheetRef::Document, ("User", "BpmnResource_1", "Value"), "Clerk");
    hold(&mut doc, enter, "BpmnAccountable", "Clerk");
    let other = doc.numbered_pages().nth(1).unwrap().id;
    let options = Options { pages: Some(Pages::These(vec![other])), unused_resources: Some(false), ..Options::default() };
    let made = made(&doc, &options);
    assert_eq!(at_level(&made, 1), ["Other", "Resources"]);
    assert_eq!(tables(&made, "Resources")[0], [["Clerk", "Role", "Enter"]], "named without a link");
}

#[test]
fn a_hidden_row_is_not_told_but_for_the_name_and_the_documentation() {
    let mut s = without_pool();
    let pay = named(&mut s, "Pay");
    let mut doc = doc(&s);
    let sheet = sheet_of(&doc, pay);
    for (row, cell, value) in [
        ("Cost", "Value", "12"),
        ("Cost", "Invisible", "1"),
        ("Unit", "Value", "h"),
        ("Unit", "Label", "Unit of time"),
        ("Bare", "Value", "yes"),
        ("Empty", "Label", "Nothing"),
        ("BpmnDocumentation", "Value", "Pays **at once**."),
        ("BpmnDocumentation", "Invisible", "1"),
    ] {
        write(&mut doc, &sheet, ("Property", row, cell), value);
    }
    let all = plain(&doc);
    let Block::Text { kind: TextKind::Paragraph, runs } = below(&all, "Pay")[0] else { panic!("the documentation comes first") };
    assert_eq!((text(runs).as_str(), runs[1].style.bold), ("Pays at once.", true));
    assert_eq!(told_of(&all, "Pay", "Unit of time").as_deref(), Some("h"));
    assert_eq!(told_of(&all, "Pay", "Bare").as_deref(), Some("yes"), "a row without a label is told by its name");
    let heads: Vec<String> = tables(&all, "Pay")[0].iter().map(|row| row[0].clone()).collect();
    assert!(["Cost", "Nothing", "ID", "Name", "Documentation"].iter().all(|head| !heads.contains(&(*head).to_owned())), "{heads:?}");
    let bare = made(&doc, &Options { shape_data: Some(false), ..Options::default() });
    assert_eq!(tables(&bare, "Pay")[0], [["Kind", "Task"]]);
}

/// The rule for shapes: one that a print leaves out, and one whose layers are hidden.
#[test]
fn a_hidden_shape_is_neither_told_nor_drawn() {
    let mut s = without_pool();
    let (pay, end) = (named(&mut s, "Pay"), named(&mut s, "End"));
    let layer = run(&mut s, "layer.add", json!({"page": 1, "name": "Draft"}))["id"].clone();
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [end], "layers": [layer]}));
    run(&mut s, "layer.set", json!({"page": 1, "layer": layer, "visible": false}));
    let mut doc = doc(&s);
    let sheet = sheet_of(&doc, pay);
    doc.write_cell(&sheet, &CellAddr::direct("NonPrinting"), CellEdit::Cell(Cell::text_constant("1")), WriteOrigin::Drawing).unwrap();
    let made = plain(&doc);
    assert_eq!(at_level(&made, 2), ["Start", "Enter", "OK?", "Rejected"]);
    assert_eq!(tables(&made, "OK?")[1], [["Yes", "", "Pay"], ["No", "", "[Rejected]"]], "named without a link");
    let drawn = made.pictures[0].sheet.shapes.clone().expect("a list, for a print would draw what the hidden layer holds");
    assert!(!drawn.contains(&end) && !drawn.contains(&pay) && drawn.len() == doc.page(1).unwrap().shapes.len() - 2);
}

/// A pool that is hidden is not told, and what is in it stands as if no pool held it.
#[test]
fn what_a_hidden_pool_holds_stands_right_below_the_page() {
    let (s, [pool, ..]) = approval();
    let mut doc = doc(&s);
    let sheet = sheet_of(&doc, u32::try_from(pool).unwrap());
    doc.write_cell(&sheet, &CellAddr::direct("NonPrinting"), CellEdit::Cell(Cell::text_constant("1")), WriteOrigin::Drawing).unwrap();
    let made = plain(&doc);
    assert_eq!(at_level(&made, 2), ["Start", "Enter", "OK?", "Pay", "End", "Rejected"]);
    assert!(!has_heading(&made, "Outside the pools"));
}

#[test]
fn a_note_is_told_with_what_it_is_about_or_neither_told_nor_drawn() {
    let mut s = without_pool();
    let enter = u64::from(named(&mut s, "Enter"));
    let note = drop_at(&mut s, "text-annotation", "Check the total.\nThen file it.", 3.0, 8.0);
    let line = join(&mut s, "association", "", note, enter);
    let doc = doc(&s);
    let all = plain(&doc);
    assert_eq!(tables(&all, "Notes")[0], [["Check the total.\nThen file it.", "[Enter]"]]);
    assert!(all.pictures[0].sheet.shapes.is_none(), "every shape is drawn");
    assert_eq!(outline(&all).len(), 7, "a note has no section, and its heading no number");
    let without = made(&doc, &Options { annotations: Some(false), ..Options::default() });
    assert!(!has_heading(&without, "Notes"));
    let drawn: BTreeSet<u64> = without.pictures[0].sheet.shapes.as_ref().unwrap().iter().map(|id| u64::from(*id)).collect();
    let wanted: BTreeSet<u64> = doc.page(1).unwrap().shapes.iter().map(|shape| u64::from(shape.id)).filter(|id| *id != note && *id != line).collect();
    assert_eq!(drawn, wanted);
    assert!(without.pictures[0].sheet.height < all.pictures[0].sheet.height, "and no room is kept for it");
}

#[test]
fn a_message_is_told_from_where_to_where() {
    let mut s = blank();
    let (ask, answer) = (drop_at(&mut s, "task", "Ask", 2.0, 5.0), drop_at(&mut s, "task", "Answer", 6.0, 5.0));
    join(&mut s, "message-flow", "The question", ask, answer);
    drop_at(&mut s, "message-flow", "Lost", 9.0, 9.0);
    let events_alone = only(Kinds { events: true, ..NONE });
    let doc = doc(&s);
    assert_eq!(tables(&plain(&doc), "Messages")[0], [["[Ask]", "The question", "[Answer]"], ["", "Lost", ""]]);
    assert_eq!(tables(&made(&doc, &events_alone), "Messages")[0][0], ["Ask", "The question", "Answer"]);
}

#[test]
fn a_page_without_a_process_is_told_as_a_table_of_its_shape_data() {
    let mut s = blank();
    let ids = [1.0, 3.0, 5.0].map(|x| {
        u32::try_from(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 3.0}))["id"].as_u64().unwrap()).unwrap()
    });
    let mut doc = doc(&s);
    for (id, row, value) in [(ids[2], "Unit", "h"), (ids[0], "Cost", "12"), (ids[0], "Owner", "Ana"), (ids[1], "Empty", "")] {
        hold(&mut doc, id, row, value);
    }
    let page = doc.page(1).unwrap().name.to_string();
    let made = plain(&doc);
    assert_eq!(outline(&made), [("1".to_owned(), page.clone())]);
    let blocks = below(&made, &page);
    assert!(matches!(blocks[..], [Block::Picture(_), Block::Table(_)]), "{blocks:?}");
    let data: Vec<String> = tables(&made, &page)[0].iter().map(|row| row[1].clone()).collect();
    assert_eq!(data, ["Cost: 12\nOwner: Ana", "Unit: h"]);
    assert_eq!(made.counts.elements, 0);
}

#[test]
fn an_empty_drawing_gives_its_page_and_the_picture_of_an_empty_page() {
    let doc = doc(&blank());
    let made = plain(&doc);
    let page = doc.page(1).unwrap().name.to_string();
    let [Block::Picture(picture)] = below(&made, &page)[..] else { panic!("a picture and nothing else") };
    let size = diacraft_render::page_paper_size(&doc, 1).unwrap();
    assert_eq!((picture.width, picture.height), size, "the page in full");
    assert!(picture.wide && picture.alt == format!("Diagram of {page}"));
    assert_eq!((made.pictures.len(), made.counts.pages.len()), (1, 1));
}

#[test]
fn a_picture_leaves_out_what_a_background_page_does_not_print() {
    let mut s = blank();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 4.0}));
    let back = u32::try_from(run(&mut s, "page.add", json!({"name": "Behind", "background": true}))["id"].as_u64().unwrap()).unwrap();
    let printed = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 5.0, "y": 4.0}))["id"].clone();
    let non_printing =
        u32::try_from(run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 30.0, "y": 4.0}))["id"].as_u64().unwrap()).unwrap();
    let screen_only = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": back, "x": 40.0, "y": 4.0}))["id"].clone();
    run(&mut s, "layer.add", json!({"page": back, "name": "Screen only", "print": false}));
    run(&mut s, "layer.assign", json!({"page": back, "ids": [screen_only], "layers": ["Screen only"]}));
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    let mut d = doc(&s);
    let at = d.find_shape(Owner::Page(back), non_printing).unwrap();
    d.write_cell(&SheetRef::Shape(at), &CellAddr::direct("NonPrinting"), CellEdit::Cell(Cell::text_constant("1")), WriteOrigin::Drawing).unwrap();
    let made = plain(&d);
    let area = made.pictures[0].sheet.area.unwrap();
    assert!(area.x1 > 4.0 && area.x1 < 7.0, "only the background shape that prints is in the picture, with {printed} beside it: {area:?}");
}

#[test]
fn the_picture_is_what_is_drawn_with_a_tenth_of_an_inch_round_it() {
    let mut s = blank();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0}));
    let doc = doc(&s);
    let sheet = plain(&doc).pictures[0].sheet.clone();
    let area = sheet.area.unwrap();
    let id = doc.page(1).unwrap().shapes.iter().next().unwrap().id;
    let corners = diacraft_engine::draw::shape_corners(&doc, 1, id).unwrap();
    let (left, right) = corners.iter().fold((f64::MAX, f64::MIN), |(low, high), (x, _)| (low.min(*x), high.max(*x)));
    // The line of the figure is drawn half outside it.
    assert!((left - 0.1 - area.x0 - 0.01).abs() < 0.011 && (area.x1 - right - 0.1 - 0.01).abs() < 0.011, "{area:?} round {left} to {right}");
    let far = made(&doc, &Options { landscape: Some(false), ..Options::default() });
    let Block::Picture(picture) = &far.report.blocks()[1] else { panic!("a picture") };
    assert!(!picture.wide && (picture.width - sheet.width).abs() < 1e-9);
}

#[test]
fn a_pool_has_its_own_documentation_else_that_of_its_lanes() {
    let (s, [pool, clerk, boss]) = approval();
    let [pool, clerk, boss] = [pool, clerk, boss].map(|id| u32::try_from(id).unwrap());
    let mut doc = doc(&s);
    hold(&mut doc, boss, "BpmnPoolDocumentation", "Orders");
    hold(&mut doc, clerk, "BpmnDocumentation", "Front desk");
    let told = |doc: &Document| {
        let made = plain(doc);
        let heading = at_level(&made, 2)[0].clone();
        let texts = below(&made, &heading).into_iter().map(|block| match block {
            Block::Text { runs, .. } => (text(runs), runs[0].style.bold),
            other => panic!("{other:?}"),
        });
        texts.collect::<Vec<_>>()
    };
    let lines = |of_pool: &str| vec![(of_pool.to_owned(), false), ("Clerk".to_owned(), true), ("Front desk".to_owned(), false)];
    assert_eq!(told(&doc), lines("Orders"));
    hold(&mut doc, pool, "BpmnDocumentation", "Sales");
    assert_eq!(told(&doc), lines("Sales"));
}

#[test]
fn a_page_tells_its_version_its_author_and_its_description() {
    let mut doc = doc(&without_pool());
    let page = SheetRef::Page(1);
    for (row, value) in [("BpmnVersion", "1.3"), ("BpmnAuthor", " Ana "), ("BpmnDocumentation", "# How\n\nAn order is taken.")] {
        write(&mut doc, &page, ("Property", row, "Value"), value);
    }
    let made = plain(&doc);
    let name = doc.page(1).unwrap().name.to_string();
    let Block::Text { runs, .. } = below(&made, &name)[0] else { panic!("a line") };
    assert_eq!(text(runs), "Version: 1.3 \u{b7} Author: Ana");
    let Some(Block::Text { kind: TextKind::Heading { level, listed, .. }, .. }) = made.report.blocks().get(2) else {
        panic!("the description's heading")
    };
    assert_eq!((*level, *listed), (2, false), "a heading of the description has no number");
    assert_eq!(at_level(&made, 2).len(), 6);
}

#[test]
fn the_head_is_the_title_the_subject_and_the_author_and_a_choice_comes_first() {
    let mut doc = doc(&without_pool());
    let path = Path::new("orders.vsdx");
    let of = |doc: &Document, options: &Options| process_doc::build(doc, Some(path), options, &Words::default()).unwrap().report;
    doc.title = "".into();
    assert_eq!(of(&doc, &Options::default()).title, "orders", "the drawing's name");
    doc.title = "Order to cash".into();
    let props = Arc::make_mut(&mut doc.props);
    (props.subject, props.creator) = (Some("How an order is paid".into()), Some("Ana".into()));
    let report = of(&doc, &Options::default());
    assert_eq!((report.title.as_str(), report.subtitle.as_str()), ("Order to cash", "How an order is paid"));
    assert_eq!(
        (report.facts, report.contents_title.as_str(), report.without_contents),
        (vec![("Author".to_owned(), "Ana".to_owned())], "Contents", false)
    );
    let chosen = Options { title: Some("Sales".to_owned()), subtitle: Some(String::new()), contents: Some(false), ..Options::default() };
    let report = of(&doc, &chosen);
    assert_eq!((report.title.as_str(), report.subtitle.as_str(), report.without_contents), ("Sales", "", true));
}

#[test]
fn a_page_that_is_not_there_is_refused_in_words() {
    let options = Options { pages: Some(Pages::These(vec![1, 99])), ..Options::default() };
    let refused = process_doc::build(&doc(&blank()), None, &options, &Words::default()).unwrap_err();
    assert_eq!((refused.message.as_str(), refused.bad_params), ("There is no page 99.", true));
}

#[test]
fn the_words_of_the_caller_stand_for_the_reports_own() {
    let words = Words::with(&json!({"kind": "Art", "task": "Aufgabe", "goes_to": "Weiter zu"})).unwrap();
    let made = process_doc::build(&doc(&without_pool()), None, &Options::default(), &words).unwrap();
    assert_eq!(told_of(&made, "Pay", "Art").as_deref(), Some("Aufgabe"));
    let Block::Table(branches) = below(&made, "OK?")[1] else { panic!("the branches") };
    assert_eq!(branches.header.iter().map(shown).collect::<Vec<_>>(), ["Branch", "Condition", "Weiter zu"]);
}

/// The same drawing gives the same bytes. Every link inside the report goes to one of its sections.
#[test]
fn equal_drawings_give_equal_pages_and_every_link_in_them_arrives() {
    let (mut s, _) = approval();
    let note = drop_at(&mut s, "text-annotation", "Check", 3.0, 8.0);
    let enter = u64::from(named(&mut s, "Enter"));
    join(&mut s, "association", "", note, enter);
    let doc = doc(&s);
    let written = || {
        let made = plain(&doc);
        let mut renderer = Renderer::new();
        let mut pictures =
            PagePictures { renderer: &mut renderer, doc: &doc, pictures: &made.pictures, color: PrintColor::Grayscale, skipped: Vec::new() };
        let page = html::write(&made.report, &mut pictures, &Bounds { max_bytes: usize::MAX, go_on: &|| true }).unwrap();
        assert_eq!(renderer.print_color(), PrintColor::Color, "the renderer is as it was");
        (made, String::from_utf8(page).unwrap())
    };
    let ((first, page), (second, again)) = (written(), written());
    assert_eq!(first.report, second.report);
    assert_eq!((&first.pictures[0].sheet, &first.pictures[0].links), (&second.pictures[0].sheet, &second.pictures[0].links));
    assert_eq!(page, again);
    let targets: BTreeSet<&str> = page.split("href=\"#").skip(1).filter_map(|rest| rest.split('"').next()).collect();
    assert!(targets.contains(format!("element-1-{enter}").as_str()), "{targets:?}");
    assert!(targets.iter().all(|target| page.contains(&format!("id=\"{target}\""))), "{targets:?}");
    let picture = &page[page.find("<svg").unwrap()..page.find("</svg>").unwrap()];
    assert!(picture.contains(&format!("href=\"#element-1-{enter}\"")), "a click on the shape goes to its section");
    let anchors = first.report.blocks().iter().filter_map(|block| match block {
        Block::Table(table) => Some(table.rows.iter().flatten().flat_map(|cell| &cell.runs)),
        _ => None,
    });
    let mut links = anchors.flatten().filter_map(|run| run.link.as_ref());
    assert!(links.all(|link| matches!(link.target(), Target::Anchor(_))));
}
