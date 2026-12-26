//! Compare Drawings pairs the shapes of two masters whose save gave them other numbers: by the one amount every number is raised by, else by their order in trees of the same
//! form. Formulas and connects read their shape numbers through the pairs.

use std::sync::Arc;

use diacraft_doc::{Connect, Connects, Document};
use diacraft_engine::diff::{self, Request};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

/// A master "Trio" with a group and three members, numbered `ids`, whose members read one another by `Sheet.<id>!`, with a connect joining the second member to the first.
fn drawing(ids: [u32; 4], third_height: &str, reordered: bool) -> Document {
    let [group_id, one_id, two_id, three_id] = ids;
    let changed = if reordered { " changed" } else { "" };
    let one = ShapeBuilder::new(one_id).cell("Width", "1").cell("Height", "1").cell("PinX", "1").cell("PinY", "1").text(&format!("One{changed}"));
    let two = ShapeBuilder::new(two_id)
        .formula("Width", &format!("Sheet.{one_id}!Width*2"), "2")
        .cell("Height", "1")
        .formula("PinX", &format!("Sheet.{one_id}!PinX+1"), "2")
        .cell("PinY", "1")
        .text(&format!("Second{changed}"));
    let three = ShapeBuilder::new(three_id)
        .formula("Width", &format!("Sheet.{two_id}!Width"), "2")
        .cell("Height", third_height)
        .cell("PinX", "3")
        .cell("PinY", "1")
        .text("Third");
    let mut members = vec![one, two, three];
    if reordered {
        members.swap(0, 1);
    }
    let mut group = ShapeBuilder::new(group_id)
        .group()
        .formula("Width", &format!("Sheet.{one_id}!Width+Sheet.{three_id}!Width"), "3")
        .cell("Height", "1")
        .cell("PinX", "2")
        .cell("PinY", "1");
    for member in members {
        group = group.child(member);
    }
    let master = MasterBuilder::new().name("Trio").formula("Width", &format!("Sheet.{one_id}!Width"), "1").shape(group);
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new().name("Page-1")).build();
    let master = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    master.unique_id = Some(Arc::from("MASTER-TRIO"));
    master.connects = Connects::from_vec(vec![Connect {
        from_sheet: two_id,
        from_cell: Some(Arc::from("BeginX")),
        to_sheet: one_id,
        to_cell: Some(Arc::from("PinX")),
        ..Connect::default()
    }]);
    doc
}

/// A master item that tells one change.
fn assert_master_changed(answer: &diff::Answer) {
    assert!(!answer.same, "{:#?}", answer.items);
    assert_eq!(answer.items.len(), 1, "{:#?}", answer.items);
    assert_eq!(answer.items[0].kind.id(), "masters", "{:#?}", answer.items[0]);
    assert_eq!(answer.items[0].words, "Master Trio \u{b7} Master: added, now changed", "{:#?}", answer.items[0]);
}

/// Every master shape raised by the one amount 100, with each formula and connect in step: no difference is told, from either side and with formulas compared.
#[test]
fn a_masters_shapes_raised_by_one_amount_with_their_formulas_in_step_are_the_same() {
    let older = drawing([5, 6, 7, 8], "1", false);
    let newer = drawing([105, 106, 107, 108], "1", false);
    for this_is_newer in [true, false] {
        let answer = diff::compare(&newer, &older, ("new", "old"), &Request { this_is_newer, ..Request::default() });
        assert!(answer.same, "this_is_newer={this_is_newer}: {:#?}", answer.items);
        let answer = diff::compare(&newer, &older, ("new", "old"), &Request { this_is_newer, formulas: true, ..Request::default() });
        assert!(answer.same, "formulas, this_is_newer={this_is_newer}: {:#?}", answer.items);
    }
}

/// The same raised master with one cell changed: that change is told.
#[test]
fn a_masters_shapes_raised_by_one_amount_with_one_cell_changed_are_told_as_changed() {
    let older = drawing([5, 6, 7, 8], "1", false);
    let newer = drawing([105, 106, 107, 108], "2", false);
    let answer = diff::compare(&newer, &older, ("new", "old"), &Request::default());
    assert_master_changed(&answer);
}

/// Two members in another order, with other content: told as changed.
#[test]
fn two_members_in_another_order_with_other_content_are_told_as_changed() {
    let older = drawing([5, 6, 7, 8], "1", false);
    let newer = drawing([105, 106, 107, 108], "1", true);
    let answer = diff::compare(&newer, &older, ("new", "old"), &Request::default());
    assert_master_changed(&answer);
}

/// No one amount raises every number, but the trees have the same form: the shapes are paired by their order in the tree, with formulas and connects in step.
#[test]
fn a_masters_shapes_without_one_amount_are_the_same_when_paired_by_tree_order() {
    let older = drawing([5, 6, 7, 8], "1", false);
    let newer = drawing([105, 206, 307, 408], "1", false);
    let answer = diff::compare(&newer, &older, ("new", "old"), &Request { formulas: true, ..Request::default() });
    assert!(answer.same, "{:#?}", answer.items);
}
