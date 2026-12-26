//! What the reading of a drawing costs: paid before it is done, and once, however many rules ask.

use std::sync::Arc;

use diacraft_doc::{RowKey, TextPart};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::validate::process_rules::ProcessRule;

/// A text of five bytes in one part: six steps.
const NAME: &str = "Check";

/// The steps of reading a page of `tasks` tasks named [`NAME`] in a drawing of one page.
const fn cost_of_tasks(tasks: u64) -> u64 {
    tasks * (16 + 6) + 1
}

/// A drawing of one page with `count` tasks named [`NAME`].
fn tasks(count: u32) -> Document {
    DocBuilder::new().page(1, (1..=count).fold(PageBuilder::new(), |page, id| page.shape(task(id)))).build()
}

fn task(id: u32) -> ShapeBuilder {
    let shape = ShapeBuilder::new(id).text(NAME).row_cell("Property", None, RowKey::name("BpmnElementType"), "Value", "Sub-Process");
    shape.row_cell("User", None, RowKey::name("msvShapeCategories"), "Value", "Task")
}

/// The steps that the rule spends on the first page, of plenty.
fn spent(reads: &mut ProcessReads<'_>, rule: ProcessRule) -> u64 {
    let mut left = 1_000_000;
    let page = reads.doc().pages.get(0).unwrap();
    rule.found_on(reads, page, &mut left).unwrap();
    1_000_000 - left
}

#[test]
fn a_page_is_paid_for_before_it_is_read_and_read_once() {
    let doc = tasks(500);
    let page = doc.pages.get(0).unwrap();
    let mut reads = ProcessReads::new(&doc);
    reads.allot(cost_of_tasks(500) - 1);
    assert_eq!(reads.page(page).err(), Some(Stop::OutOfSteps));
    assert!(reads.pages.is_empty(), "nothing is read that is not paid for");
    reads.allot(cost_of_tasks(500));
    assert_eq!(reads.page(page).unwrap().elements().count(), 500);
    assert_eq!(reads.page(page).unwrap().elements().count(), 500, "a page that is read costs nothing more");
    assert_eq!(reads.steps_left(), 0);
}

/// The steps of each rule on a page of 500 tasks: the first that reads the page pays for it, and each then a step for each thing it looks at.
#[test]
fn each_rule_goes_once_through_what_it_compares() {
    let doc = tasks(500);
    let mut reads = ProcessReads::new(&doc);
    let steps = [
        (ProcessRule::PageWithoutName, 1),
        // The rule, and the page with the six letters of its name.
        (ProcessRule::DuplicatePageName, 1 + 7),
        (ProcessRule::DuplicateFlow, cost_of_tasks(500)),
        (ProcessRule::DuplicateLaneName, 0),
        (ProcessRule::DuplicatePhaseName, 0),
        (ProcessRule::BoundaryEventNotAllowed, 500),
        (ProcessRule::DuplicateLinkCatch, 500),
        (ProcessRule::LinkCatchWithoutThrow, 1_000),
        (ProcessRule::LinkThrowWithoutCatch, 1_000),
        (ProcessRule::SeveralNoneStartEvents, 500),
        (ProcessRule::DuplicatePoolName, 1),
        // A step to compare each and seven to read what it shows.
        (ProcessRule::DuplicateElementName, 500 * 8),
    ];
    for (rule, want) in steps {
        assert_eq!(spent(&mut reads, rule), want, "{rule:?}");
    }
    assert_eq!(spent(&mut reads, ProcessRule::DuplicateElementName), 500, "a text that is read costs nothing more");
}

#[test]
fn a_page_with_more_elements_than_a_process_may_have_stops_only_the_rules_that_read_it() {
    let doc = tasks(5_001);
    let page = doc.pages.get(0).unwrap();
    let mut reads = ProcessReads::new(&doc);
    let mut left = 1_000_000;
    let why = Stop::NotRead("This page has more than 5,000 BPMN elements.".to_owned());
    assert_eq!(ProcessRule::DuplicateElementName.found_on(&mut reads, page, &mut left).as_ref(), Err(&why));
    let after_one = left;
    assert_eq!(ProcessRule::DuplicateFlow.found_on(&mut reads, page, &mut left), Err(why));
    assert_eq!(left, after_one, "it is not tried again");
    assert!(ProcessRule::PageWithoutName.found_on(&mut reads, page, &mut left).unwrap().at.is_empty(), "a rule that reads no process is run");
}

/// A drawing of one page with ten shapes of a master, which is `of_master`, each made into what `shape` says.
fn ten_of(of_master: ShapeBuilder, shape: impl Fn(ShapeBuilder) -> ShapeBuilder) -> Document {
    let page = (1..=10).fold(PageBuilder::new(), |page, id| page.shape(shape(ShapeBuilder::new(id).master(2))));
    DocBuilder::new().master(2, MasterBuilder::new().shape(of_master)).page(1, page).build()
}

/// That the reading of the page takes `steps`, and is not done for one less.
fn assert_costs(doc: &Document, steps: u64) {
    let page = doc.pages.get(0).unwrap();
    let mut reads = ProcessReads::new(doc);
    reads.allot(steps - 1);
    assert_eq!(reads.page(page).err(), Some(Stop::OutOfSteps));
    reads.allot(steps);
    assert!(reads.page(page).is_ok());
    assert_eq!(reads.steps_left(), 0);
}

/// The text a master gives its shapes is paid for by each of them, for each reads it: a short page may not have the work of a long one for nothing.
#[test]
fn the_text_of_a_master_is_paid_for_by_each_shape_that_shows_it() {
    let words = "x".repeat(1_000);
    assert_costs(&ten_of(ShapeBuilder::new(5).text(&words), |shape| shape), 10 * (16 + 1_001) + 1);
}

/// A field of a master's text holds one character there and shows 1,000 on each shape: what it shows is paid for, by the page that reads it and by the rule that compares it.
#[test]
fn what_a_field_of_a_masters_text_shows_on_a_shape_is_paid_for() {
    let of_master = ShapeBuilder::new(5).text_parts(vec![TextPart::Fld { ix: 0, text: Arc::from("?") }]);
    let words = "x".repeat(1_000);
    let doc =
        ten_of(of_master.row_cell("Field", None, RowKey::Ix(0), "Value", "?"), |shape| shape.row_cell("Field", None, RowKey::Ix(0), "Value", &words));
    let shown = 2 + 1_001;
    assert_costs(&doc, 10 * (16 + shown) + 1);
    let mut reads = ProcessReads::new(&doc);
    reads.allot(1_000_000);
    let read = reads.page(doc.pages.get(0).unwrap()).unwrap();
    reads.allot(shown);
    assert_eq!(reads.name(&read, 1).err(), Some(Stop::OutOfSteps));
    reads.allot(shown + 1);
    assert_eq!(reads.name(&read, 1), Ok(Name::of(&words)));
    assert_eq!(reads.steps_left(), 0);
}

/// The ties that a master gives its shapes are paid for by each of them, a step for eight bytes.
#[test]
fn the_ties_of_a_master_are_paid_for_by_each_shape_that_takes_them() {
    let ties = format!("SUM({})", ["DEPENDSON(1,Sheet.77!SheetRef())"; 100].join(","));
    let doc = ten_of(ShapeBuilder::new(5).formula("Relationships", &ties, "0"), |shape| shape);
    let of_ties = ties.len().div_ceil(TIE_BYTES_A_STEP);
    assert!(of_ties > 400, "{of_ties}");
    assert_eq!(ties_cost(&Reader::new(&doc), doc.pages.get(0).unwrap()), 10 * of_ties);
    assert_costs(&doc, u64::try_from(10 * (16 + of_ties) + 1).unwrap());
}
