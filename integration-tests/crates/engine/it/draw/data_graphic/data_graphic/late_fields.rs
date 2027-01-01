//! A data graphic follows its shape when the shape gets a field later, loses one, or changes its size (`docs/commands/data.md`
//!), through `Session::execute` as the control channel, the CLI and MCP call the commands.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, ColumnType, Key, NewDataSet};
use diacraft_doc::{Cell, CellAddr, CellEdit, Owner, RowKey, Shape, SheetRef, Value, WriteOrigin};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{doc, num, shape, txt, user_of, value};
use crate::draw::shapes::edit::{drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

const RED: &str = "#ff0000";
const GREEN: &str = "#00ff00";

fn steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn number(label: &str, text: &str) -> Json {
    json!({"label": label, "name": label, "type": "number", "value": text})
}

fn define_fields(s: &mut Session, id: u32, fields: Json) {
    run(s, "shapedata.define", json!({"id": id, "fields": fields}));
}

fn text_item(field: &str) -> Json {
    json!({"type": "text", "style": "Text callout", "field": field})
}

fn graphic(s: &mut Session, name: &str, items: Json) {
    run(s, "data_graphic.define", json!({"name": name, "items": items}));
}

fn give(s: &mut Session, name: &str, ids: &[u32]) {
    run(s, "data_graphic.apply", json!({"graphic": name, "ids": ids}));
}

/// The members of the shape that draw its data graphic, the first item's first.
fn members(s: &Session, id: u32) -> Vec<Shape> {
    let held = shape(s, id);
    held.children.iter().rev().filter(|c| user_of(c, "visDGCalloutItem").is_some()).map(|c| (**c).clone()).collect()
}

fn member_ids(s: &Session, id: u32) -> Vec<u32> {
    members(s, id).iter().map(|m| m.id).collect()
}

/// What each member shows, the first item's first.
fn shown(s: &Session, id: u32) -> Vec<String> {
    let at = CellAddr::in_row("Property", None, RowKey::name("msvCalloutField"), "Value");
    members(s, id).iter().map(|m| value(s, 1, m.id, &at).map(|v| v.text().to_owned()).unwrap_or_default()).collect()
}

/// A rectangle that holds Cost alone and has a graphic of Cost and Owner, so that one member is drawn.
fn cost_alone(s: &mut Session, x: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    define_fields(s, id, json!([number("Cost", "12")]));
    if !doc(s).masters.iter().any(|m| m.name_u.as_deref() == Some("Both")) {
        graphic(s, "Both", json!([text_item("{Cost}"), text_item("{Owner}")]));
    }
    give(s, "Both", &[id]);
    assert_eq!(shown(s, id), ["12"], "the vector: Owner is drawn on no shape that lacks it");
    id
}

/// The change `how` made of a shape with Cost alone draws Owner beside it in the change's own step, and one undo takes both away.
#[track_caller]
fn owner_comes(s: &mut Session, id: u32, owner: &str, how: impl FnOnce(&mut Session)) {
    let before = doc(s).clone();
    let (was, had) = (member_ids(s, id), steps(s));
    how(s);
    assert_eq!(steps(s), had + 1, "one undo step");
    assert_eq!(shown(s, id), ["12", owner], "Owner is drawn, and Cost still is");
    let now = member_ids(s, id);
    assert_eq!(now[0], was[0], "the member that was there keeps its ID");
    // Both stand at the default place, one under the other, as a graphic given now has them.
    let places = |s: &Session| members(s, id).iter().map(|m| (num(s, m.id, "PinX"), num(s, m.id, "PinY"))).collect::<Vec<_>>();
    let drawn = places(s);
    check_session(s).unwrap();
    run(s, "data_graphic.remove", json!({"ids": [id]}));
    give(s, "Both", &[id]);
    assert_eq!(places(s), drawn);
    for _ in 0..3 {
        run(s, "edit.undo", json!({}));
    }
    assert_eq!(doc(s), &before, "one undo takes the field and its member away");
}

fn data_set(s: &mut Session, columns: &[(&str, ColumnType)], row: &[&str]) -> u32 {
    let new = NewDataSet {
        name: "People".to_owned(),
        source: None,
        columns: columns.iter().map(|(n, kind)| Column::new(*n, format!("_VisDM_{n}")).of_type(*kind)).collect(),
        rows: vec![row.iter().map(|t| Some(Box::from(*t))).collect()],
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

// ---- a field that comes ----------------------------------------------------------------------------------------------------------

#[test]
fn a_field_defined_later_is_drawn_in_the_same_step() {
    let mut s = blank_session();
    let a = cost_alone(&mut s, 4.0);
    owner_comes(&mut s, a, "Ann", |s| {
        define_fields(s, a, json!([{"row": "Cost"}, {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    });
}

#[test]
fn a_field_of_a_shape_data_set_applied_later_is_drawn_in_the_same_step() {
    let mut s = blank_session();
    let pattern = drop_shape(&mut s, "rectangle", 8.0, 8.0);
    define_fields(&mut s, pattern, json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Bo"}]));
    run(&mut s, "shapedata.set_add", json!({"name": "People", "source": "shape", "shape": pattern}));
    let a = cost_alone(&mut s, 4.0);
    owner_comes(&mut s, a, "Bo", |s| {
        run(s, "shapedata.set_apply", json!({"sets": ["People"], "ids": [a]}));
    });
}

/// The set is given to the master of the shape, whose instance takes the field from it.
#[test]
fn a_field_the_shapes_master_gets_is_drawn_on_the_shape() {
    let mut s = blank_session();
    let pattern = drop_shape(&mut s, "ellipse", 8.0, 8.0);
    define_fields(&mut s, pattern, json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Bo"}]));
    run(&mut s, "shapedata.set_add", json!({"name": "People", "source": "shape", "shape": pattern}));
    let a = cost_alone(&mut s, 4.0);
    let master = shape(&s, a).master.expect("a rectangle is an instance");
    owner_comes(&mut s, a, "Bo", |s| {
        run(s, "shapedata.set_apply", json!({"sets": ["People"], "masters": [master]}));
    });
}

#[test]
fn a_field_a_link_gives_the_shape_is_drawn_in_the_same_step() {
    let mut s = blank_session();
    let set = data_set(&mut s, &[("Owner", ColumnType::String)], &["Cy"]);
    let a = cost_alone(&mut s, 4.0);
    owner_comes(&mut s, a, "Cy", |s| {
        run(s, "data.link", json!({"set": set, "row": 1, "shapes": [a]}));
    });
}

#[test]
fn a_column_shown_again_draws_its_item_and_one_hidden_takes_it_away() {
    let mut s = blank_session();
    let set = data_set(&mut s, &[("Owner", ColumnType::String), ("Town", ColumnType::String)], &["Cy", "Ulm"]);
    let a = cost_alone(&mut s, 4.0);
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [a]}));
    assert_eq!(shown(&s, a), ["12", "Cy"]);
    let had = steps(&s);
    run(&mut s, "data.columns", json!({"set": set, "column": "Owner", "visible": false}));
    assert_eq!((shown(&s, a), steps(&s)), (vec!["12".to_owned()], had + 1), "a hidden column's field goes, and its item");
    owner_comes(&mut s, a, "Cy", |s| {
        run(s, "data.columns", json!({"set": set, "column": "Owner", "visible": true}));
    });
}

#[test]
fn a_row_added_in_the_shapesheet_is_drawn_in_the_same_step() {
    let mut s = blank_session();
    let a = cost_alone(&mut s, 4.0);
    // The value of a row added there is 0, as its cells are the catalogue's.
    owner_comes(&mut s, a, "0", |s| {
        run(s, "sheet.add_row", json!({"id": a, "section": "Prop", "name": "Owner"}));
    });
}

#[test]
fn a_colour_an_icon_and_a_second_value_of_a_field_that_comes_later_are_drawn() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    define_fields(&mut s, a, json!([number("Cost", "12")]));
    let colour =
        json!({"type": "color_by_value", "field": "{Load}", "coloring_method": "range", "assignments": [{"from": 0, "to": 50, "fill": RED}]});
    graphic(&mut s, "Heat", json!([colour]));
    give(&mut s, "Heat", &[a]);
    assert_ne!(txt(&s, a, "FillForegnd"), RED);
    define_fields(&mut s, a, json!([{"row": "Cost"}, number("Load", "20")]));
    assert_eq!(txt(&s, a, "FillForegnd"), RED, "the shape is coloured by the field it got");
    define_fields(&mut s, a, json!([{"row": "Cost"}]));
    assert_ne!(txt(&s, a, "FillForegnd"), RED, "and has its own colour again without it");

    let b = drop_shape(&mut s, "rectangle", 8.0, 4.0);
    define_fields(&mut s, b, json!([number("Cost", "12")]));
    let bars = json!({"type": "data_bar", "style": "Multi-bar graph", "field": "{Cost}", "details": {"Field 2": "{Load}"}});
    graphic(&mut s, "Bars", json!([bars]));
    give(&mut s, "Bars", &[b]);
    let parts = |s: &Session| members(s, b)[0].children.iter().filter(|c| !c.del).count();
    let one = parts(&s);
    define_fields(&mut s, b, json!([{"row": "Cost"}, number("Load", "20")]));
    assert!(parts(&s) > one, "the second value has its bar: {one} parts before and {} now", parts(&s));

    let c = drop_shape(&mut s, "rectangle", 4.0, 8.0);
    define_fields(&mut s, c, json!([number("Cost", "12")]));
    let load = json!({"kind": "field", "value": "{Load}"});
    let rules = json!([{"operator": "greater_than", "operands": [load]}, {"operator": "less_than", "operands": [load]},
        {"operator": "not_used"}, {"operator": "not_used"}, {"operator": "not_used"}]);
    graphic(&mut s, "Flag", json!([{"type": "icon_set", "style": "Flags", "field": "{Cost}", "rules": rules}]));
    give(&mut s, "Flag", &[c]);
    define_fields(&mut s, c, json!([{"row": "Cost"}, number("Load", "20")]));
    let icon = members(&s, c)[0].id;
    let at = CellAddr::in_row("User", None, RowKey::name("msvCalloutIconNumber"), "Value");
    assert_eq!(value(&s, 1, icon, &at).and_then(|v| v.number()), Some(1.0), "12 is less than the Load it is compared with: the second rule");
    check_session(&s).unwrap();
}

/// The member that a person moved is still Cost's, and the late one stands at the item's own place.
#[test]
fn a_member_moved_by_hand_keeps_its_place_when_a_field_comes_and_when_one_goes() {
    let mut s = blank_session();
    let a = cost_alone(&mut s, 4.0);
    let cost = member_ids(&s, a)[0];
    run(&mut s, "sheet.set_cell", json!({"id": cost, "cell": "PinX", "formula": "3.25 in"}));
    run(&mut s, "sheet.set_cell", json!({"id": cost, "cell": "PinY", "formula": "2.5 in"}));
    let place = |s: &Session| (num(s, cost, "PinX"), num(s, cost, "PinY"));
    define_fields(&mut s, a, json!([{"row": "Cost"}, {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    assert_eq!((shown(&s, a), member_ids(&s, a)[0], place(&s)), (vec!["12".to_owned(), "Ann".to_owned()], cost, (3.25, 2.5)));
    define_fields(&mut s, a, json!([{"row": "Cost"}]));
    assert_eq!((shown(&s, a), member_ids(&s, a)[0], place(&s)), (vec!["12".to_owned()], cost, (3.25, 2.5)));
}

// ---- a field that goes -----------------------------------------------------------------------------------------------------------

fn both(s: &mut Session) -> u32 {
    let a = cost_alone(s, 4.0);
    define_fields(s, a, json!([{"row": "Cost"}, {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    assert_eq!(shown(s, a), ["12", "Ann"]);
    a
}

#[test]
fn the_item_of_a_field_that_is_deleted_goes_with_it() {
    for how in ["define", "row"] {
        let mut s = blank_session();
        let a = both(&mut s);
        let (was, had) = (member_ids(&s, a), steps(&s));
        let before = doc(&s).clone();
        match how {
            "define" => define_fields(&mut s, a, json!([{"row": "Cost"}])),
            _ => {
                run(&mut s, "sheet.delete_row", json!({"id": a, "section": "Prop", "row": "Owner"}));
            }
        }
        assert_eq!(shown(&s, a), ["12"], "{how}");
        assert_eq!(member_ids(&s, a), was[..1], "{how}: Cost's member stays");
        assert_eq!(steps(&s), had + 1, "{how}: one undo step");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(doc(&s), &before, "{how}");
        check_session(&s).unwrap();
    }
}

#[test]
fn a_label_changed_so_that_it_names_the_items_field_no_more_takes_the_item_away_and_back() {
    let mut s = blank_session();
    let a = both(&mut s);
    define_fields(&mut s, a, json!([{"row": "Cost"}, {"row": "Owner", "label": "Keeper"}]));
    assert_eq!(shown(&s, a), ["12"]);
    define_fields(&mut s, a, json!([{"row": "Cost"}, {"row": "Owner", "label": "owner"}]));
    assert_eq!(shown(&s, a), ["12", "Ann"], "a label is found in any letter case");
    check_session(&s).unwrap();
}

/// The label moved from one row to another: the item reads the row that has it now.
#[test]
fn a_label_that_another_row_takes_is_read_from_that_row() {
    let mut s = blank_session();
    let a = both(&mut s);
    let taken = json!([{"row": "Cost"}, {"row": "Owner", "label": "Keeper"}, {"label": "Owner", "name": "Second", "type": "string", "value": "Bo"}]);
    define_fields(&mut s, a, taken);
    assert_eq!(shown(&s, a), ["12", "Bo"]);
    run(&mut s, "shapedata.set", json!({"id": a, "row": "Second", "value": "Di"}));
    assert_eq!(shown(&s, a), ["12", "Di"], "and follows it");
}

// ---- what does not draw again ------------------------------------------------------------------------------------------------------

#[test]
fn a_value_that_changes_draws_no_member_again() {
    let mut s = blank_session();
    let a = both(&mut s);
    let moved = member_ids(&s, a)[1];
    run(&mut s, "shape.format", json!({"ids": [moved], "line": GREEN}));
    let parts = |s: &Session| members(s, a).iter().flat_map(|m| m.children.iter().map(|c| c.id).collect::<Vec<_>>()).collect::<Vec<u32>>();
    let (was, inside) = (member_ids(&s, a), parts(&s));
    run(&mut s, "shapedata.set", json!({"id": a, "row": "Owner", "value": "Bo"}));
    assert_eq!(shown(&s, a), ["12", "Bo"]);
    assert_eq!((member_ids(&s, a), parts(&s)), (was, inside), "the same members with the same parts");
}

/// A shape on a locked layer is not drawn on, whatever changed its data; nor is one that holds a member a person locked, and the change of the data is kept.
#[test]
fn a_locked_shape_and_one_with_a_member_a_person_locked_stay_as_they_are() {
    let owner = |s: &mut Session, id: u32| {
        s.edit("test: a row", |d| {
            let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
            for (cell, text) in [("Value", "Ann"), ("Label", "Owner")] {
                let addr = CellAddr::in_row("Property", None, RowKey::name("Owner"), cell);
                let edit = CellEdit::Cell(Cell::constant(Value::from_text(text)).with_unit("STR"));
                d.write_cell(&sheet, &addr, edit, WriteOrigin::Drawing).unwrap();
            }
            Ok(())
        })
        .unwrap();
    };
    let mut s = blank_session();
    let (a, b, open) = (cost_alone(&mut s, 2.0), cost_alone(&mut s, 5.0), cost_alone(&mut s, 8.0));
    let member = member_ids(&s, b)[0];
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [a, member], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let was = [a, b].map(|id| member_ids(&s, id));
    for id in [a, b, open] {
        owner(&mut s, id);
    }
    assert_eq!([a, b].map(|id| member_ids(&s, id)), was);
    assert_eq!(shown(&s, open), ["12", "Ann"], "a shape beside them is drawn on");
    let data =
        |s: &Session, id: u32| value(s, 1, id, &CellAddr::in_row("Property", None, RowKey::name("Owner"), "Value")).map(|v| v.text().to_owned());
    assert_eq!([a, b].map(|id| data(&s, id)), [Some("Ann".to_owned()), Some("Ann".to_owned())], "the data are what was written");
    // A member locked against deletion holds its shape too: a field that goes would delete it.
    let c = both(&mut s);
    let ids = member_ids(&s, c);
    run(&mut s, "sheet.set_cell", json!({"id": ids[1], "cell": "LockDelete", "formula": "1"}));
    define_fields(&mut s, c, json!([{"row": "Cost"}]));
    assert_eq!(member_ids(&s, c), ids);
    check_session(&s).unwrap();
}

/// The layer of data graphics itself may be locked: its items are drawn all the same.
#[test]
fn a_locked_data_graphic_layer_does_not_stop_a_late_field() {
    let mut s = blank_session();
    let a = cost_alone(&mut s, 4.0);
    run(&mut s, "layer.set", json!({"layer": "Data Graphic", "lock": true}));
    define_fields(&mut s, a, json!([{"row": "Cost"}, {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    assert_eq!(shown(&s, a), ["12", "Ann"]);
}

/// An `ID` that a late member takes is above every one the page ever had, and no later shape takes it.
#[test]
fn a_late_member_takes_an_id_no_shape_had() {
    let mut s = blank_session();
    let a = cost_alone(&mut s, 4.0);
    let gone = drop_shape(&mut s, "rectangle", 8.0, 8.0);
    run(&mut s, "shape.delete", json!({"ids": [gone]}));
    define_fields(&mut s, a, json!([{"row": "Cost"}, {"label": "Owner", "name": "Owner", "type": "string", "value": "Ann"}]));
    let late = member_ids(&s, a)[1];
    assert!(late > gone, "{late} is above {gone}, which the page had");
    define_fields(&mut s, a, json!([{"row": "Cost"}]));
    let next = drop_shape(&mut s, "rectangle", 8.0, 8.0);
    assert!(next > late, "{next} is above {late}, which the page had");
}

/// `count` rectangles linked to one row, each with Cost and a data graphic of Cost and Owner, get Owner in one step. → how often the page was settled for it.
fn commits_of_a_late_field(count: usize) -> u64 {
    let mut s = blank_session();
    let set = data_set(&mut s, &[("Cost", ColumnType::Number), ("Owner", ColumnType::String)], &["12", "Cy"]);
    run(&mut s, "data_graphic.after_link", json!({"on": false}));
    run(&mut s, "data.columns", json!({"set": set, "column": "Owner", "visible": false}));
    let first = drop_shape(&mut s, "legacy.rectangle", 1.0, 1.0);
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [first]}));
    graphic(&mut s, "Both", json!([text_item("{Cost}"), text_item("{Owner}")]));
    give(&mut s, "Both", &[first]);
    // A copy of a linked shape is linked to the same row, and has the same graphic.
    let mut ids = vec![first];
    while ids.len() < count {
        let more: Vec<u32> = ids.iter().copied().take(count - ids.len()).collect();
        let said = run(&mut s, "shape.duplicate", json!({"ids": more}));
        ids.extend(said["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()));
    }
    let had = steps(&s);
    diacraft_calc::work::reset();
    run(&mut s, "data.columns", json!({"set": set, "column": "Owner", "visible": true}));
    let made = diacraft_calc::work::commits();
    assert_eq!(steps(&s), had + 1, "one undo step");
    let page = doc(&s).page(1).unwrap();
    let both = page.shapes.iter().filter(|host| host.children.iter().filter(|c| user_of(c, "visDGCalloutItem").is_some()).count() == 2).count();
    assert_eq!(both, count, "each shape shows both");
    assert_eq!(shown(&s, ids[ids.len() - 1]), ["12", "Cy"]);
    made
}

/// The page is settled a few times for all of the shapes, and not once for each. Counted, never timed.
#[test]
fn a_thousand_linked_shapes_get_a_late_field_in_one_step() {
    let (few, many) = (commits_of_a_late_field(20), commits_of_a_late_field(1_000));
    assert!(many <= few + 4, "the page was settled {few} times for 20 shapes and {many} times for 1,000");
}

/// A field of a shape inside a group, and of two shapes with two graphics in one call.
#[test]
fn a_late_field_is_drawn_on_a_shape_in_a_group_and_on_shapes_of_two_graphics() {
    let mut s = blank_session();
    let pattern = drop_shape(&mut s, "rectangle", 8.0, 8.0);
    define_fields(&mut s, pattern, json!([{"label": "Owner", "name": "Owner", "type": "string", "value": "Bo"}]));
    run(&mut s, "shapedata.set_add", json!({"name": "People", "source": "shape", "shape": pattern}));
    let (a, b) = (cost_alone(&mut s, 2.0), cost_alone(&mut s, 5.0));
    graphic(&mut s, "Keeper", json!([text_item("{Owner}")]));
    give(&mut s, "Keeper", &[b]);
    assert!(shown(&s, b).is_empty());
    let other = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, other]})));
    run(&mut s, "shapedata.set_apply", json!({"sets": ["People"], "ids": [a, b]}));
    assert_eq!((shown(&s, a), shown(&s, b)), (vec!["12".to_owned(), "Bo".to_owned()], vec!["Bo".to_owned()]), "in group {group} and beside it");
    check_session(&s).unwrap();
}

// ---- an item on the shape's size ---------------------------------------------------------------------------------------------------

/// Color by Value on the shape's Width: green up to 2 inches and red above, with a text colour of its own for the wide ones when `text` says so.
fn by_width(s: &mut Session, text: bool) -> u32 {
    let a = drop_shape(s, "rectangle", 4.0, 4.0);
    run(s, "shape.resize", json!({"id": a, "x": 3.5, "y": 3.5, "width": 1.0, "height": 1.0}));
    let mut wide = json!({"from": 2, "to": 10, "fill": RED});
    if text {
        wide["text_color"] = json!(GREEN);
    }
    let item =
        json!({"type": "color_by_value", "field": "Width", "coloring_method": "range", "assignments": [{"from": 0, "to": 2, "fill": GREEN}, wide]});
    graphic(s, "Wide", json!([item]));
    give(s, "Wide", &[a]);
    assert_eq!(txt(s, a, "FillForegnd"), GREEN, "the vector: one inch wide");
    a
}

fn text_colour(s: &Session, id: u32) -> String {
    let at = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    value(s, 1, id, &at).map(|v| v.text().to_ascii_lowercase()).unwrap_or_default()
}

fn widen(s: &mut Session, id: u32) {
    run(s, "shape.resize", json!({"id": id, "x": 3.5, "y": 3.5, "width": 3.0, "height": 1.0}));
}

#[test]
fn a_shape_coloured_by_its_width_is_coloured_again_when_it_is_sized() {
    let mut s = blank_session();
    let a = by_width(&mut s, false);
    let had = steps(&s);
    widen(&mut s, a);
    assert_eq!(txt(&s, a, "FillForegnd"), RED, "three inches wide");
    assert_eq!(steps(&s), had + 1);
}

#[test]
fn a_text_coloured_by_the_shapes_width_is_coloured_again_when_it_is_sized() {
    let mut s = blank_session();
    let a = by_width(&mut s, true);
    assert_ne!(text_colour(&s, a), GREEN);
    widen(&mut s, a);
    assert_eq!((txt(&s, a, "FillForegnd"), text_colour(&s, a)), (RED.to_owned(), GREEN.to_owned()));
}

/// The colour rows as a file of the reference has them: their formulas call THEME with a colour, which the calculation does not work out, so that they stand by their saved values until the
/// value they read changes, and are written as DiaCraft's then. A file of the reference has no row of DiaCraft's that works the expression out.
#[test]
fn the_saved_colour_rows_of_a_shape_coloured_by_its_width_are_written_again_when_it_is_sized() {
    for own_row in [true, false] {
        let mut s = blank_session();
        let a = by_width(&mut s, false);
        let saved = "IF(AND(Width>=2,Width<=10),THEME(RGB(191,64,64)),THEME(RGB(64,191,64)))";
        s.edit("test: the reference's row", |d| {
            let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), a).unwrap());
            let row = CellAddr::in_row("User", None, RowKey::name("visDGCBVFill"), "Value");
            let cell = Cell::with_formula(saved, Some(Value::from_text(GREEN)));
            d.write_cell(&sheet, &row, CellEdit::Cell(cell), WriteOrigin::Drawing).unwrap();
            Ok(())
        })
        .unwrap();
        if !own_row {
            run(&mut s, "sheet.delete_row", json!({"id": a, "section": "User", "row": "DiaCraftDgValue1"}));
        }
        assert_eq!(txt(&s, a, "FillForegnd"), GREEN, "own row {own_row}: drawn by the saved value");
        // A move changes no size, and leaves the saved rows.
        run(&mut s, "shape.move", json!({"ids": [a], "dx": 0.5, "dy": 0.0}));
        let row = |s: &Session| {
            let held = shape(s, a);
            let user = held.sheet.sections.iter().find(|sec| sec.name.as_str() == "User").unwrap();
            let cell = user.rows.iter().find(|r| r.name.as_deref() == Some("visDGCBVFill")).and_then(|r| r.cells.get("Value").cloned());
            cell.and_then(|c| c.formula.text().map(str::to_owned)).unwrap_or_default()
        };
        assert_eq!(row(&s), saved, "own row {own_row}: a move leaves it");
        widen(&mut s, a);
        assert_eq!(txt(&s, a, "FillForegnd"), RED, "own row {own_row}: three inches wide");
        assert!(!row(&s).contains("THEME("), "own row {own_row}: DiaCraft's row: {}", row(&s));
    }
}
