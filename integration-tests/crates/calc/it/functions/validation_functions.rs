//! The twelve validation functions on a small drawing, and that they are unknown functions
//! everywhere but in a validation evaluation.
//!
//! The page (ID 1): shape 1 `S` and shape 2 `P` (two-dimensional), connector 3 glued from `S` (begin) to `P` (end), connector 4 glued at its begin to `P` with its end free, shape 5 a
//! container of 1 and 2, shape 6 a callout of 1, shape 7 a list of 1. `S` is on the layer `Flowchart`.

use std::sync::Arc;

use diacraft_calc::{Budget, CellError, EvalOptions, EvalResult, Value, evaluate_text, evaluate_text_with};
use diacraft_doc::formula_glue::derive_document;
use diacraft_doc::{CellAddr, CellEdit, Connect, Connects, Document, Owner, RowKey, ShapeType, SheetRef, TextPart, WriteOrigin};
use diacraft_testkit::book_glue::loc;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::relationships;

/// Expressions that are true whatever the row `Cost` holds, and that name it in a place where nothing would read it or an error of it would not come out.
const TRUE_BUT_FOR_A_ROW: [&str; 12] = [
    "IF(TRUE,TRUE,Prop.Cost>0)",
    "IF(FALSE,Prop.Cost>0,TRUE)",
    "NOT(IF(FALSE,Prop.Cost>0,FALSE))",
    "NOT(STRSAME(Prop.Cost,\"none\"))",
    "OR(TRUE,STRSAME(Prop.Cost,\"none\"))",
    "OR(TRUE,IF(FALSE,Prop.Cost>0,FALSE))",
    "IFERROR(Prop.Cost,9)>0",
    "NOT(ISERRNA(Prop.Cost))",
    "IF(TRUE,TRUE,Prop.cost>0)",
    "IF(TRUE,TRUE,STRSAME(Prop.Cost.Label,\"Cost\"))",
    "IF(TRUE,TRUE,-Prop.Cost%+1>0)",
    "IF(TRUE,TRUE,Sheet.3!NOT(Prop.Cost))",
];

/// A shape's ties: each code and the shapes after it.
type Ties<'a> = &'a [(u32, &'a [u32])];

fn connector(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id).cell("BeginX", "1").cell("BeginY", "1").cell("EndX", "2").cell("EndY", "1")
}

fn user(s: ShapeBuilder, row: &str, value: &str) -> ShapeBuilder {
    s.row_cell("User", None, RowKey::name(row), "Value", value)
}

fn glue(from: u32, end: &str, to: u32) -> Connect {
    Connect { from_sheet: from, from_cell: Some(end.into()), to_sheet: to, to_cell: Some("PinX".into()), ..Connect::default() }
}

fn drawing() -> Document {
    let mut doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new()
                .name("P1")
                .shape(ShapeBuilder::new(1).formula("Relationships", &relationships(&[(3, &[6]), (4, &[5])]), "0").cell("LayerMember", "0"))
                .shape(ShapeBuilder::new(2))
                .shape(connector(3))
                .shape(connector(4).cell("EndX", "9"))
                .shape(user(ShapeBuilder::new(5), "msvStructureType", "Container").formula("Relationships", &relationships(&[(1, &[1, 2])]), "0"))
                .shape(user(ShapeBuilder::new(6), "msvStructureType", "Callout").formula("Relationships", &relationships(&[(6, &[1])]), "0"))
                .shape(user(ShapeBuilder::new(7), "msvStructureType", "List").formula("Relationships", &relationships(&[(2, &[1])]), "0")),
        )
        .build();
    let mut page = (**doc.pages.iter().next().unwrap()).clone();
    page.connects.push(glue(3, "BeginX", 1));
    page.connects.push(glue(3, "EndX", 2));
    page.connects.push(glue(4, "BeginX", 2));
    doc.pages = doc.pages.iter().map(|_| std::sync::Arc::new(page.clone())).collect();
    let layer =
        |cell: &str, value: &str| (CellAddr::in_row("Layer", None, RowKey::Ix(0), cell), CellEdit::Value(diacraft_doc::Value::from_text(value)));
    for (addr, edit) in [layer("Name", "Flowchart"), layer("NameUniv", "Flowchart")] {
        doc.write_cell(&SheetRef::Page(1), &addr, edit, WriteOrigin::AutomationForce).unwrap();
    }
    doc
}

fn shape(doc: &Document, id: u32) -> SheetRef {
    SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap())
}

fn validating() -> EvalOptions {
    EvalOptions { validation: true, ..EvalOptions::default() }
}

fn on(doc: &Document, sheet: &SheetRef, text: &str) -> Value {
    match evaluate_text_with(doc, sheet, None, text, &validating(), &Budget::default()).result {
        EvalResult::Value(v) => v,
        other => panic!("{text}: {other:?}"),
    }
}

fn number(v: &Value) -> f64 {
    match v {
        Value::Number(q) => q.stored,
        other => panic!("not a number: {other:?}"),
    }
}

fn count(doc: &Document, id: u32, set: &str) -> f64 {
    number(&on(doc, &shape(doc, id), &format!("AGGCOUNT({set})")))
}

/// The `ID`s of the shapes a set asked for on shape `id` holds, in the set's order.
fn members(doc: &Document, id: u32, set: &str) -> Vec<u32> {
    let Value::Set(sheets) = on(doc, &shape(doc, id), set) else { panic!("{set} on shape {id} is no set") };
    sheets
        .iter()
        .map(|sheet| match sheet {
            SheetRef::Shape(at) => doc.shape(at).unwrap().id,
            other => panic!("{set} on shape {id} holds {other:?}"),
        })
        .collect()
}

/// A page (ID 1) of shapes that hold these ties.
fn tied(shapes: &[(u32, Ties<'_>)]) -> Document {
    let page = shapes
        .iter()
        .fold(PageBuilder::new(), |page, (id, ties)| page.shape(ShapeBuilder::new(*id).formula("Relationships", &relationships(ties), "0")));
    DocBuilder::new().page(1, page).build()
}

/// A page (ID 1) of these shapes and `Connect` records.
fn glued(shapes: Vec<ShapeBuilder>, records: &[Connect]) -> Document {
    let mut doc = DocBuilder::new().page(1, shapes.into_iter().fold(PageBuilder::new(), PageBuilder::shape)).build();
    put_records(&mut doc, records.to_vec());
    doc
}

fn put_records(doc: &mut Document, records: Vec<Connect>) {
    std::sync::Arc::make_mut(doc.pages.get_mut(0).unwrap()).connects = Connects::from_vec(records);
}

/// `GLUEDSHAPES` answers these shapes for directions 0 to 5 on shape `id`.
#[track_caller]
fn assert_glued(doc: &Document, id: u32, expected: [&[u32]; 6]) {
    let found = [0, 1, 2, 3, 4, 5].map(|direction| members(doc, id, &format!("GLUEDSHAPES({direction})")));
    assert_eq!(found, expected, "GLUEDSHAPES(0) to GLUEDSHAPES(5) on shape {id}");
}

/// What `CONNECTEDSHAPES` answers on each of these shapes, for directions 0 to 2.
fn all_connected(doc: &Document, ids: &[u32]) -> Vec<[Vec<u32>; 3]> {
    ids.iter().map(|id| [0, 1, 2].map(|direction| members(doc, *id, &format!("CONNECTEDSHAPES({direction})")))).collect()
}

/// `CONNECTEDSHAPES` on these shapes answers what it does on the page with the records of connector ends alone.
#[track_caller]
fn assert_connected_as_by_ends_alone(doc: &Document, ids: &[u32]) {
    let mut ends = doc.clone();
    put_records(&mut ends, doc.page(1).unwrap().connects.iter().filter(|record| record.is_an_end()).cloned().collect());
    assert_eq!(all_connected(doc, ids), all_connected(&ends, ids));
}

#[test]
fn role_is_0_for_an_element_1_for_a_connector_2_for_a_container_or_list_and_4_for_a_callout() {
    let doc = drawing();
    for (id, role) in [(1, 0.0), (2, 0.0), (3, 1.0), (4, 1.0), (5, 2.0), (6, 4.0), (7, 2.0)] {
        assert_eq!(number(&on(&doc, &shape(&doc, id), "ROLE()")), role, "shape {id}");
    }
    assert_eq!(on(&doc, &SheetRef::Page(1), "ROLE()"), Value::Error(CellError::Ref), "a page has no role");
    assert_eq!(on(&doc, &SheetRef::Document, "ROLE()"), Value::Error(CellError::Ref), "the document has none");
}

#[test]
fn a_connector_glued_at_both_ends_one_end_and_none_says_so_by_the_two_dimensional_shapes_it_holds() {
    let doc = drawing();
    // The connector rule: a connector with exactly one two-dimensional shape at each end.
    assert_eq!((count(&doc, 3, "GLUEDSHAPES(4)"), count(&doc, 3, "GLUEDSHAPES(5)")), (1.0, 1.0));
    assert_eq!((count(&doc, 4, "GLUEDSHAPES(4)"), count(&doc, 4, "GLUEDSHAPES(5)")), (1.0, 0.0), "the end of connector 4 is free");
    assert_eq!(count(&doc, 3, "GLUEDSHAPES(3)"), 2.0);
    assert_eq!(count(&doc, 4, "GLUEDSHAPES(3)"), 1.0);
    // The shape at the begin of connector 3 is S (ID 1).
    assert_eq!(count(&doc, 3, "FILTERSET(GLUEDSHAPES(4),\"ID()=1\")"), 1.0);
}

#[test]
fn a_shape_holds_the_connectors_glued_to_it_by_the_end_that_is_glued() {
    let doc = drawing();
    // S: connector 3 begins at S, so it is outgoing; none ends at S.
    assert_eq!((count(&doc, 1, "GLUEDSHAPES(0)"), count(&doc, 1, "GLUEDSHAPES(1)"), count(&doc, 1, "GLUEDSHAPES(2)")), (1.0, 0.0, 1.0));
    // P: connector 3 ends at P (incoming) and connector 4 begins at P (outgoing).
    assert_eq!((count(&doc, 2, "GLUEDSHAPES(0)"), count(&doc, 2, "GLUEDSHAPES(1)"), count(&doc, 2, "GLUEDSHAPES(2)")), (2.0, 1.0, 1.0));
    // A two-dimensional shape is glued to no two-dimensional shape.
    assert_eq!(count(&doc, 2, "GLUEDSHAPES(3)"), 0.0);
}

#[test]
fn two_boxes_glued_without_a_connector_see_each_other_from_either_side() {
    // The pin of 2 on a point of 1, or a control handle of 2 on it.
    for cell in ["PinX", "PinY", "Controls.Row_1"] {
        let doc = glued(vec![ShapeBuilder::new(1), ShapeBuilder::new(2)], &[glue(2, cell, 1)]);
        assert_glued(&doc, 2, [&[], &[], &[], &[1], &[], &[1]]);
        assert_glued(&doc, 1, [&[], &[], &[], &[2], &[2], &[]]);
        assert_connected_as_by_ends_alone(&doc, &[1, 2]);
    }
}

#[test]
fn a_box_glued_by_its_pins_formula_alone_is_glued_by_the_records_made_of_it() {
    // The form (b): the pin and the angle of 2 follow point 1 of 1, which makes two records of one pair.
    let holder = ShapeBuilder::new(1).row_cell("Connection", None, RowKey::Ix(0), "X", "0").row_cell("Connection", None, RowKey::Ix(0), "Y", "0.5");
    let turned = "ANGLETOPAR(0 deg,Sheet.1!EventXFMod,EventXFMod)";
    let pinned = ShapeBuilder::new(2).formula("PinX", &loc(1, 1), "2").formula("PinY", &loc(1, 1), "5").formula("Angle", turned, "0");
    let mut doc = glued(vec![holder, pinned], &[]);
    assert_eq!(derive_document(&mut doc), 2);
    assert!(doc.page(1).unwrap().connects.iter().all(|record| record.derived));
    assert_glued(&doc, 2, [&[], &[], &[], &[1], &[], &[1]]);
    assert_glued(&doc, 1, [&[], &[], &[], &[2], &[2], &[]]);
    assert_connected_as_by_ends_alone(&doc, &[1, 2]);
}

#[test]
fn a_box_pinned_to_a_connectors_point_has_the_connector_by_neither_of_its_ends() {
    // Connector 3 goes from 1 to 2. The pin of 4 and a handle of 5 are on a point of it (the rule is the pin's), and 6 is pinned to 1.
    let shapes = [1, 2, 3, 4, 5, 6].map(|id| if id == 3 { connector(id) } else { ShapeBuilder::new(id) }).into();
    let records =
        [glue(3, "BeginX", 1), glue(3, "EndX", 2), glue(4, "PinX", 3), glue(4, "PinY", 3), glue(5, "Controls.Row_1", 3), glue(6, "PinX", 1)];
    let doc = glued(shapes, &records);
    assert_glued(&doc, 4, [&[3], &[], &[], &[], &[], &[]]);
    assert_glued(&doc, 5, [&[]; 6]);
    assert_glued(&doc, 3, [&[], &[], &[], &[1, 2], &[1], &[2]]);
    assert_glued(&doc, 1, [&[3], &[], &[3], &[6], &[6], &[]]);
    assert_glued(&doc, 2, [&[3], &[3], &[], &[], &[], &[]]);
    let connected: [[&[u32]; 3]; 6] = [[&[2], &[], &[2]], [&[1], &[1], &[]], [&[1, 2], &[1], &[2]], [&[]; 3], [&[]; 3], [&[]; 3]];
    assert_eq!(all_connected(&doc, &[1, 2, 3, 4, 5, 6]), connected);
    assert_connected_as_by_ends_alone(&doc, &[1, 2, 3, 4, 5, 6]);
}

#[test]
fn glue_to_the_shape_itself_or_a_deleted_one_counts_for_nothing_and_a_doubled_record_once() {
    // 2 is glued to itself, to the deleted 3, and three times to 1, which is glued to it too. Connector 4 is glued to itself, and to 2 by its end; 2 is pinned to it as well.
    let shapes = vec![ShapeBuilder::new(1), ShapeBuilder::new(2), ShapeBuilder::new(3).deleted(), connector(4)];
    let records = [
        glue(2, "PinX", 2),
        glue(2, "PinX", 3),
        glue(3, "PinX", 2),
        glue(2, "PinX", 1),
        glue(2, "PinY", 1),
        glue(2, "Controls.Row_1", 1),
        glue(1, "PinX", 2),
        glue(4, "BeginX", 4),
        glue(4, "EndX", 2),
        glue(2, "PinX", 4),
    ];
    let doc = glued(shapes, &records);
    assert_glued(&doc, 2, [&[4], &[4], &[], &[1], &[1], &[1]]);
    assert_glued(&doc, 1, [&[], &[], &[], &[2], &[2], &[2]]);
    assert_glued(&doc, 4, [&[], &[], &[], &[2], &[], &[2]]);
    assert_connected_as_by_ends_alone(&doc, &[1, 2, 4]);
}

#[test]
fn a_guide_a_box_is_held_to_is_no_shape_it_is_glued_to() {
    // Guide 3 holds box 1 by its pin and box 2 by its bottom edge; the connector 4 begins at the guide.
    let shapes = vec![ShapeBuilder::new(1), ShapeBuilder::new(2), ShapeBuilder::new(3).kind(ShapeType::Guide), connector(4)];
    let doc = glued(shapes, &[glue(1, "PinX", 3), glue(2, "AlignBottom", 3), glue(2, "PinX", 1), glue(4, "BeginX", 3)]);
    assert_glued(&doc, 1, [&[], &[], &[], &[2], &[2], &[]]);
    assert_glued(&doc, 2, [&[], &[], &[], &[1], &[], &[1]]);
    assert_eq!(members(&doc, 4, "GLUEDSHAPES(4)"), [3], "at a connector's end a guide counts");
    assert_connected_as_by_ends_alone(&doc, &[1, 2, 4]);
}

#[test]
fn connected_shapes_leave_out_the_connectors_and_the_shape_itself() {
    let doc = drawing();
    // S has an outgoing connection (to P) and no incoming one; P an incoming one (from S) and a connector that leads nowhere.
    assert_eq!((count(&doc, 1, "CONNECTEDSHAPES(0)"), count(&doc, 1, "CONNECTEDSHAPES(1)"), count(&doc, 1, "CONNECTEDSHAPES(2)")), (1.0, 0.0, 1.0));
    assert_eq!((count(&doc, 2, "CONNECTEDSHAPES(0)"), count(&doc, 2, "CONNECTEDSHAPES(1)"), count(&doc, 2, "CONNECTEDSHAPES(2)")), (1.0, 1.0, 0.0));
    assert_eq!(count(&doc, 2, "FILTERSET(CONNECTEDSHAPES(1),\"ID()=1\")"), 1.0, "P is connected from S");
}

#[test]
fn containers_lists_callouts_and_the_containers_a_shape_is_in() {
    let doc = drawing();
    assert_eq!(count(&doc, 5, "CONTAINERMEMBERS()"), 2.0);
    assert_eq!(count(&doc, 7, "LISTMEMBERS()"), 1.0);
    assert_eq!(count(&doc, 7, "CONTAINERMEMBERS()"), 1.0, "a list's members are a container's too");
    assert_eq!(count(&doc, 1, "CALLOUTS()"), 1.0);
    assert_eq!(count(&doc, 1, "PARENTCONTAINERS()"), 1.0);
    assert_eq!(count(&doc, 2, "PARENTCONTAINERS()"), 0.0);
    assert_eq!(count(&doc, 1, "ONBOUNDARYOF()"), 0.0);
}

#[test]
fn a_shape_in_a_lane_has_the_lane_the_list_of_lanes_and_the_frame_of_the_pool_round_it_in_this_order() {
    // Frame 1 holds list 2, which holds lane 3 (which names it under code 5), which holds the shape 4.
    let doc = tied(&[(1, &[(1, &[2])]), (2, &[(4, &[1]), (2, &[3])]), (3, &[(5, &[2]), (1, &[4])]), (4, &[(4, &[3])])]);
    assert_eq!(members(&doc, 4, "PARENTCONTAINERS()"), [3, 2, 1]);
    assert_eq!(members(&doc, 3, "PARENTCONTAINERS()"), [2, 1], "the lane is in its list");
    assert_eq!(members(&doc, 2, "PARENTCONTAINERS()"), [1]);
    assert!(members(&doc, 1, "PARENTCONTAINERS()").is_empty(), "nothing holds the frame");
    // What is asked downward, and what a cell's own function counts, follow the ties they did.
    assert_eq!(members(&doc, 1, "CONTAINERMEMBERS()"), [2, 3, 4]);
    assert_eq!(number(&on(&doc, &shape(&doc, 4), "CONTAINERCOUNT()")), 1.0, "a cell's function follows code 4 alone");
}

#[test]
fn a_shape_on_a_containers_edge_has_the_container_round_it_once() {
    // The code of an edge alone, for each of the four edges.
    for edge in 7..=10 {
        let doc = tied(&[(1, &[(1, &[2])]), (2, &[(edge, &[1])])]);
        assert_eq!(members(&doc, 2, "PARENTCONTAINERS()"), [1], "code {edge}");
        assert_eq!(members(&doc, 2, "ONBOUNDARYOF()"), [1], "code {edge}");
    }
    // The edge's code and the container's: one container.
    let both = tied(&[(1, &[(1, &[2])]), (2, &[(9, &[1]), (4, &[1])])]);
    assert_eq!(members(&both, 2, "PARENTCONTAINERS()"), [1]);
    // The container is given first, the list next and the edges last, however the formula orders them.
    let order = tied(&[(1, &[(10, &[2]), (7, &[3]), (5, &[4]), (4, &[5])]), (2, &[]), (3, &[]), (4, &[]), (5, &[])]);
    assert_eq!(members(&order, 1, "PARENTCONTAINERS()"), [5, 4, 3, 2]);
}

#[test]
fn containers_that_name_each_other_end_the_walk_upward() {
    // 1 sits on the edge of 2, which is in the list 1; 3 is in 1.
    let doc = tied(&[(1, &[(9, &[2])]), (2, &[(5, &[1])]), (3, &[(4, &[1])])]);
    assert_eq!(members(&doc, 3, "PARENTCONTAINERS()"), [1, 2]);
    assert_eq!(members(&doc, 1, "PARENTCONTAINERS()"), [2], "a shape is not round itself");
}

#[test]
fn a_chain_of_a_thousand_containers_is_walked_whole_or_stops_at_the_budget_with_the_loop_error() {
    let codes = [4, 5, 7, 8, 9, 10];
    let page = (1..=1_001_u32).fold(PageBuilder::new(), |page, id| {
        let code = codes[id as usize % codes.len()];
        let ties = if id > 1_000 { String::from("SUM(DEPENDSON(4))") } else { relationships(&[(code, &[id + 1])]) };
        page.shape(ShapeBuilder::new(id).formula("Relationships", &ties, "0"))
    });
    let doc = DocBuilder::new().page(1, page).build();
    assert_eq!(members(&doc, 1, "PARENTCONTAINERS()"), (2..=1_001).collect::<Vec<u32>>());
    // Wherever the work ends, the answer is the loop error, and never the part of the chain walked till then.
    for steps in (1..=200).chain([1_000, 5_000]) {
        let short = evaluate_text_with(&doc, &shape(&doc, 1), None, "PARENTCONTAINERS()", &validating(), &Budget::with_steps(steps));
        assert!(short.budget_exhausted, "{steps} steps");
        assert!(matches!(short.result, EvalResult::Value(Value::Error(CellError::Value))), "{steps} steps: {:?}", short.result);
    }
}

/// Asked of a page the call gives the page's top-level shapes. Asked of a shape it gives no shape and no error, and a rule for shapes names the page before the call.
#[test]
fn the_shapes_of_a_page_are_given_by_the_page_and_a_shape_gives_none() {
    let doc = drawing();
    let page = SheetRef::Page(1);
    assert_eq!(number(&on(&doc, &page, "AGGCOUNT(SHAPESONPAGE())")), 7.0);
    assert_eq!(number(&on(&doc, &page, "AGGCOUNT(ThePage!SHAPESONPAGE())")), 7.0);
    for id in [1, 3] {
        assert_eq!(members(&doc, id, "SHAPESONPAGE()"), Vec::<u32>::new(), "shape {id}");
        assert_eq!(members(&doc, id, "ThePage!SHAPESONPAGE()"), [1, 2, 3, 4, 5, 6, 7], "shape {id}");
    }
    assert_eq!(members(&doc, 3, "Sheet.1!SHAPESONPAGE()"), Vec::<u32>::new(), "another shape gives none either");
    // A text of a rule for pages is worked out on a shape.
    let from_a_shape = |call: &str| number(&on(&doc, &page, &format!("AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"AGGCOUNT({call})>0\"))")));
    assert_eq!((from_a_shape("SHAPESONPAGE()"), from_a_shape("ThePage!SHAPESONPAGE()")), (0.0, 7.0));
    assert_eq!(on(&doc, &SheetRef::Document, "AGGCOUNT(SHAPESONPAGE())"), Value::Error(CellError::Ref));
}

#[test]
fn filterset_keeps_the_members_for_which_its_text_is_true_in_their_own_sheet() {
    let doc = drawing();
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"ROLE()=1\"))")), 2.0);
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"HASCATEGORY(\"\"Nothing\"\")\"))")), 0.0);
    // A text that cannot be worked out leaves its member out.
    assert_eq!(number(&on(&doc, &SheetRef::Page(1), "AGGCOUNT(FILTERSET(SHAPESONPAGE(),\"1+\"))")), 0.0);
}

#[test]
fn a_shape_is_on_a_layer_by_its_layer_member_list_and_a_page_has_the_layer_by_its_table() {
    let doc = drawing();
    let flow = |id: u32| on(&doc, &shape(&doc, id), "ONLAYER(\"Flowchart\")");
    assert_eq!((flow(1), flow(2)), (Value::Bool(true), Value::Bool(false)));
    assert_eq!(on(&doc, &shape(&doc, 1), "ONLAYER(\"flowchart\")"), Value::Bool(true), "without regard to letter case");
    assert_eq!(on(&doc, &shape(&doc, 1), "ONLAYER(\"Other\")"), Value::Bool(false));
    assert_eq!(on(&doc, &SheetRef::Page(1), "ONLAYER(\"Flowchart\")"), Value::Bool(true));
    assert_eq!(on(&doc, &SheetRef::Document, "ONLAYER(\"Flowchart\")"), Value::Error(CellError::Ref));
}

#[test]
fn a_shape_is_on_no_layer_that_only_its_master_lists() {
    let master = MasterBuilder::new().shape(ShapeBuilder::new(5).cell("LayerMember", "0"));
    let page = PageBuilder::new()
        .row_cell("Layer", None, RowKey::Ix(0), "Name", "Flowchart")
        .row_cell("Layer", None, RowKey::Ix(0), "NameUniv", "Flowchart")
        .shape(ShapeBuilder::new(1).master(1));
    let doc = DocBuilder::new().master(1, master).page(1, page).build();
    assert_eq!(on(&doc, &shape(&doc, 1), "ONLAYER(\"Flowchart\")"), Value::Bool(false));
    assert_eq!(on(&doc, &SheetRef::Page(1), "ONLAYER(\"Flowchart\")"), Value::Bool(true), "the page has the layer");
}

#[test]
fn a_set_is_taken_by_aggcount_and_filterset_only() {
    let doc = drawing();
    let page = SheetRef::Page(1);
    assert_eq!(on(&doc, &page, "AGGCOUNT(3)"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &page, "AGGCOUNT(\"x\")"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &page, "FILTERSET(4,\"TRUE\")"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &shape(&doc, 3), "GLUEDSHAPES(9)"), Value::Error(CellError::Value), "a direction from 0 to 5");
    assert_eq!(on(&doc, &shape(&doc, 3), "GLUEDSHAPES(1.5)"), Value::Error(CellError::Value));
    assert_eq!(on(&doc, &shape(&doc, 1), "CONNECTEDSHAPES(3)"), Value::Error(CellError::Value), "a direction from 0 to 2");
    // A set is no number, no text and no Boolean.
    assert_eq!(on(&doc, &shape(&doc, 1), "GLUEDSHAPES(0)+1"), Value::Error(CellError::Value));
}

#[test]
fn outside_a_validation_evaluation_each_is_an_unknown_function() {
    let doc = drawing();
    for call in [
        "ROLE()",
        "ONLAYER(\"Flowchart\")",
        "GLUEDSHAPES(0)",
        "CONNECTEDSHAPES(0)",
        "CONTAINERMEMBERS()",
        "LISTMEMBERS()",
        "CALLOUTS()",
        "PARENTCONTAINERS()",
        "ONBOUNDARYOF()",
        "SHAPESONPAGE()",
        "AGGCOUNT(1)",
        "FILTERSET(1,\"TRUE\")",
    ] {
        let name = call.split('(').next().unwrap();
        match evaluate_text(&doc, &shape(&doc, 1), None, call, &Budget::default()).result {
            EvalResult::Value(Value::Unsupported(n)) => assert_eq!(&*n, name, "{call}"),
            other => panic!("{call}: {other:?}"),
        }
    }
}

#[test]
fn a_filter_that_loops_through_nested_filtersets_ends_at_the_budget() {
    // A FILTERSET inside a FILTERSET over every shape. The text inside one is asked of a shape, so it names its page to go over the shapes again.
    let doc = drawing();
    let over = |shapes: &str, inner: &str| format!("AGGCOUNT(FILTERSET({shapes},\"{}\"))", inner.replace('"', "\"\""));
    let nest = |inner_shapes: &str| {
        let level2 = format!("{}>0", over(inner_shapes, "TRUE"));
        let level1 = format!("{}>0", over(inner_shapes, &level2));
        over("SHAPESONPAGE()", &level1)
    };
    let worked_out = |text: &str, budget: &Budget| evaluate_text_with(&doc, &SheetRef::Page(1), None, text, &validating(), budget);
    let loops = nest("ThePage!SHAPESONPAGE()");
    let small = worked_out(&loops, &Budget::with_steps(120));
    assert!(small.budget_exhausted, "{small:?}");
    // With room, a text three levels deep is worked out: it never runs away. Every shape of the page finds the seven.
    let big = worked_out(&loops, &Budget::default());
    assert!(!big.budget_exhausted && matches!(&big.result, EvalResult::Value(v) if number(v) == 7.0), "{big:?}");
    // A shape that names no page finds no shape, so there is nothing to go over again.
    let ends = worked_out(&nest("SHAPESONPAGE()"), &Budget::with_steps(120));
    assert!(!ends.budget_exhausted && matches!(&ends.result, EvalResult::Value(v) if number(v) == 0.0), "{ends:?}");
}

#[test]
fn a_property_a_shape_lacks_makes_a_filter_not_apply_and_one_it_has_raises_a_test() {
    // Filter `Prop.Cost>0` on a shape without `Prop.Cost` does not work out; with the row, a test `Prop.Cost>0` is TRUE for a positive cost.
    let doc = DocBuilder::new()
        .page(
            1,
            PageBuilder::new().shape(ShapeBuilder::new(1)).shape(ShapeBuilder::new(2).row_cell("Property", None, RowKey::name("Cost"), "Value", "5")),
        )
        .build();
    let without = on(&doc, &shape(&doc, 1), "Prop.Cost>0");
    assert!(matches!(without, Value::Error(_)), "{without:?}");
    assert_eq!(on(&doc, &shape(&doc, 2), "Prop.Cost>0"), Value::Bool(true));
}

/// A rule asks whether a shape has a text: its words and the shown form of each field, which the model holds. In a cell the same call answers as it did, so that the saved value stands.
#[test]
fn a_rule_reads_the_shown_text_of_a_field_and_a_cell_does_not() {
    let field = |shown: &str| TextPart::Fld { ix: 0, text: Arc::from(shown) };
    let words = |chars: &str| TextPart::Chars(Arc::from(chars));
    let page = PageBuilder::new()
        .shape(ShapeBuilder::new(1).text_parts(vec![field("Page-1")]))
        .shape(ShapeBuilder::new(2).text_parts(vec![words("Sheet "), field("2"), words("\n")]))
        .shape(ShapeBuilder::new(3).text_parts(vec![field("")]))
        .shape(ShapeBuilder::new(4));
    let doc = DocBuilder::new().page(1, page).build();
    let has_text = "NOT(STRSAME(SHAPETEXT(TheText),\"\"))";
    for (id, shown) in [(1, "Page-1"), (2, "Sheet 2"), (3, ""), (4, "")] {
        let sheet = shape(&doc, id);
        assert_eq!(on(&doc, &sheet, "SHAPETEXT(TheText)"), Value::Text(shown.into()), "shape {id}");
        assert_eq!(on(&doc, &sheet, has_text), Value::Bool(!shown.is_empty()), "shape {id}");
    }
    for id in [1, 2, 3] {
        for call in ["SHAPETEXT(TheText)", has_text] {
            let result = evaluate_text(&doc, &shape(&doc, id), None, call, &Budget::default()).result;
            assert!(matches!(&result, EvalResult::Value(Value::Unsupported(n)) if &**n == "SHAPETEXT"), "shape {id} {call}: {result:?}");
        }
    }
}

/// Shapes 1 to 5 of a page: 1 and 2 have no Shape Data, 3 has the row `Cost` of its own, 4 has it from its master, and 5 has it from its master and holds it deleted.
fn with_costs() -> Document {
    let priced = |shape: ShapeBuilder| shape.row_cell("Property", None, RowKey::name("Cost"), "Value", "5");
    let master = MasterBuilder::new().shape(priced(ShapeBuilder::new(5)));
    let page = PageBuilder::new()
        .shape(ShapeBuilder::new(1))
        .shape(user(ShapeBuilder::new(2), "Kind", "7"))
        .shape(priced(ShapeBuilder::new(3)))
        .shape(ShapeBuilder::new(4).master(1))
        .shape(ShapeBuilder::new(5).master(1).del_row("Property", None, RowKey::name("Cost")));
    DocBuilder::new().master(1, master).page(1, page).build()
}

/// An expression that names a Shape Data row the shape lacks is not true, wherever the row stands in it.
#[test]
fn an_expression_that_names_a_shape_data_row_the_shape_lacks_is_not_true() {
    let doc = with_costs();
    for text in TRUE_BUT_FOR_A_ROW {
        for id in [3, 4] {
            assert_eq!(on(&doc, &shape(&doc, id), text), Value::Bool(true), "{text} on shape {id}, which has the row");
        }
        for id in [1, 2, 5] {
            assert_eq!(on(&doc, &shape(&doc, id), text), Value::Error(CellError::Ref), "{text} on shape {id}, which lacks the row");
        }
    }
}

/// What is no Shape Data row of the shape itself is read as it was: a missing cell of another section, a row of another sheet, a name in a text, and each expression that names no row.
#[test]
fn an_expression_that_names_no_missing_shape_data_row_of_its_shape_is_worked_out_as_before() {
    let doc = with_costs();
    let one = shape(&doc, 1);
    for text in [
        "IF(TRUE,TRUE,User.Kind>0)",
        "NOT(STRSAME(User.Kind,\"none\"))",
        "IF(TRUE,TRUE,Actions.Kind.Checked)",
        "IF(TRUE,TRUE,Sheet.2!Prop.Cost>0)",
        "NOT(STRSAME(Sheet.2!Prop.Cost,\"none\"))",
        "Sheet.3!Prop.Cost=5",
        "STRSAME(\"Prop.Cost\",\"prop.cost\",TRUE)",
        "AGGCOUNT(FILTERSET(ThePage!SHAPESONPAGE(),\"Prop.Cost>0\"))=2",
    ] {
        assert_eq!(on(&doc, &one, text), Value::Bool(true), "{text}");
    }
}

/// The text of a `FILTERSET` is an expression of its own on each shape of the set: a shape that lacks a row the text names is left out, and what holds the text loses nothing.
#[test]
fn a_filterset_leaves_out_a_shape_that_lacks_a_shape_data_row_its_text_names() {
    let doc = with_costs();
    let page = SheetRef::Page(1);
    let quoted = |text: &str| format!("\"{}\"", text.replace('"', "\"\""));
    let kept = |text: &str| number(&on(&doc, &page, &format!("AGGCOUNT(FILTERSET(SHAPESONPAGE(),{}))", quoted(text))));
    assert_eq!((kept("ROLE()=0"), kept("IF(TRUE,TRUE,User.Kind>0)")), (5.0, 5.0));
    for text in TRUE_BUT_FOR_A_ROW {
        assert_eq!(kept(text), 2.0, "{text}");
    }
    // The text inside the text names the row, the text round it does not.
    let inside = format!("AGGCOUNT(FILTERSET(ThePage!SHAPESONPAGE(),{}))=2", quoted("OR(TRUE,STRSAME(Prop.Cost,\"none\"))"));
    assert_eq!(kept(&inside), 5.0);
}

/// A formula of a cell is no expression of a rule: it reads a missing row as it did.
#[test]
fn a_formula_of_a_cell_that_names_a_missing_shape_data_row_answers_as_it_did() {
    let doc = with_costs();
    for text in ["IF(TRUE,TRUE,Prop.Cost>0)", "NOT(STRSAME(Prop.Cost,\"none\"))", "ISERROR(Prop.Cost)"] {
        assert_eq!(evaluate_text(&doc, &shape(&doc, 1), None, text, &Budget::default()).result, EvalResult::Value(Value::Bool(true)), "{text}");
    }
}
