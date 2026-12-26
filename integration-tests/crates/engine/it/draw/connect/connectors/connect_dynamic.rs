//! The text and the layer of the Dynamic connector: what the connector of the Connector tool holds, the one `connector.autoconnect` makes holds too.

use diacraft_doc::{CellAddr, Owner, Resolver, RowKey, SheetRef, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::layers::{read_layers, shape_layers};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

/// A blank drawing with a rectangle of Basic Shapes at (4, 4). → the session and the rectangle.
fn blank_drawing() -> (Session, u32) {
    let mut s = blank_session();
    let from = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    (s, from)
}

/// A drawing made from Basic Flowchart with a Process at (4, 4). → the session and the Process.
fn flowchart() -> (Session, u32) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "basic_flowchart", "units": "us"}));
    let made = run(&mut s, "shape.drop", json!({"master": "process", "stencil": "flowchart", "page": 1, "x": 4.0, "y": 4.0}));
    let from = id_of(&made);
    (s, from)
}

/// The names of the layers the shape `id` is on, in name order.
pub(crate) fn layers_of(s: &Session, id: u32) -> Vec<String> {
    let d = doc(s);
    let table = read_layers(d, 1).unwrap();
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let mut names: Vec<String> =
        shape_layers(d.shape(&at).unwrap()).iter().map(|ix| table.iter().find(|l| l.ix == *ix).unwrap().name.clone()).collect();
    names.sort();
    names
}

/// The number the cell at `addr` of the shape `id` holds (inches for a length), and the formula it goes by, if there is one: its own, or the one it inherits.
fn held(s: &Session, id: u32, addr: &CellAddr) -> (Option<f64>, Option<String>) {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), addr);
    let value = found.as_ref().and_then(|f| f.value.cell).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let formula = found.as_ref().and_then(|f| f.formula.cell).and_then(|c| c.formula.text()).map(str::to_owned);
    (value, formula)
}

/// The text of the connector `id`: its size in points to two places, the formula of the size, and its alignment across and down.
fn text_of(s: &Session, id: u32) -> (Option<f64>, Option<String>, Option<f64>, Option<f64>) {
    let (size, formula) = held(s, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"));
    let (across, _) = held(s, id, &CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign"));
    let (down, _) = held(s, id, &CellAddr::direct("VerticalAlign"));
    (size.map(|inches| (inches * 72.0 * 100.0).round() / 100.0), formula, across, down)
}

/// 8 pt centred text, the size a plain number, on the layer Connector and no other.
fn assert_dynamic(s: &Session, connector: u32, what: &str) {
    assert_eq!(text_of(s, connector), (Some(8.0), None, Some(1.0), Some(1.0)), "{what}");
    assert_eq!(layers_of(s, connector), ["Connector"], "{what}");
}

fn connector_of(answer: &Json) -> u32 {
    u32::try_from(answer["connector"].as_u64().unwrap()).unwrap()
}

#[test]
fn a_shape_added_by_each_arrow_is_joined_with_8_pt_text_on_the_layer_connector() {
    for (kind, (mut s, from)) in [("blank", blank_drawing()), ("flowchart", flowchart())] {
        for direction in ["right", "left", "up", "down"] {
            let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": direction}));
            assert_dynamic(&s, connector_of(&made), &format!("{kind} {direction}"));
            assert_eq!(made.get("notes"), None, "{kind} {direction}: {made}");
        }
        assert_eq!(check_session(&s), Ok(()), "{kind}");
    }
}

#[test]
fn a_master_of_quick_shapes_is_joined_with_the_same_connector() {
    for (kind, (mut s, from), master) in [
        ("blank", blank_drawing(), json!({"master": "rectangle"})),
        ("flowchart", flowchart(), json!({"master": "decision", "stencil": "flowchart"})),
    ] {
        let mut params = master;
        params["from"] = json!(from);
        params["direction"] = json!("right");
        let made = run(&mut s, "connector.autoconnect", params);
        assert_dynamic(&s, connector_of(&made), kind);
        assert_eq!(check_session(&s), Ok(()), "{kind}");
    }
}

#[test]
fn a_join_with_a_neighbour_and_a_drag_onto_a_shape_make_the_same_connector() {
    for (kind, (mut s, from)) in [("blank", blank_drawing()), ("flowchart", flowchart())] {
        let neighbour = drop_shape(&mut s, "rectangle", 7.0, 4.0);
        let above = drop_shape(&mut s, "rectangle", 4.0, 8.0);
        let joined = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right", "existing": true}));
        assert_eq!((joined["created"].clone(), joined["id"].clone()), (json!(false), json!(neighbour)), "{kind}: {joined}");
        assert_dynamic(&s, connector_of(&joined), &format!("{kind} existing"));
        let dragged = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "up", "to": above}));
        assert_eq!(dragged["created"], json!(false), "{kind}: {dragged}");
        assert_dynamic(&s, connector_of(&dragged), &format!("{kind} to"));
        assert_eq!(check_session(&s), Ok(()), "{kind}");
    }
}

#[test]
fn the_connector_has_8_pt_text_beside_a_shape_whose_text_has_another_size() {
    let (mut s, from) = blank_drawing();
    run(&mut s, "text.format", json!({"ids": [from], "size": 10}));
    assert_eq!(text_of(&s, from).0, Some(10.0));
    let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
    assert_dynamic(&s, connector_of(&made), "beside 10 pt");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_page_with_a_theme_gives_the_connector_its_look_and_no_text_size() {
    let (mut s, from) = blank_drawing();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
    let connector = connector_of(&made);
    // The theme reached it: the colour of its text is the theme's.
    let colour = held(&s, connector, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"));
    assert_eq!(colour.1.as_deref(), Some("THEMEVAL()"), "{colour:?}");
    assert_dynamic(&s, connector, "themed");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn one_undo_takes_the_shape_the_connector_and_the_layer_made_away() {
    let (mut s, from) = blank_drawing();
    let before = doc(&s).clone();
    run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
    assert_eq!(read_layers(doc(&s), 1).unwrap().len(), 1, "the layer Connector was made");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before);
    assert_eq!(check_session(&s), Ok(()));
}

/// A drawing with a rectangle and the active layer `L1`, and the layer `Connector` with `connector`'s settings when there are any.
fn with_active_layer(connector: Option<Json>) -> (Session, u32) {
    let (mut s, from) = blank_drawing();
    run(&mut s, "layer.add", json!({"name": "L1"}));
    run(&mut s, "layer.set", json!({"layer": "L1", "active": true}));
    if let Some(mut settings) = connector {
        settings["name"] = json!("Connector");
        run(&mut s, "layer.add", settings);
    }
    (s, from)
}

/// The connector the Connector tool makes from `from`. → its `ID` and the answer.
fn by_tool(s: &mut Session, from: u32) -> (u32, Json) {
    let answer = run(s, "connector.add", json!({"from": {"id": from}, "to": {"x": 8.0, "y": 6.0}, "context": "tool"}));
    (id_of(&answer), answer)
}

#[test]
fn an_active_layer_takes_the_new_shape_and_not_the_connector() {
    let (mut s, from) = with_active_layer(None);
    for params in [json!({"from": from, "direction": "right"}), json!({"from": from, "direction": "down", "master": "rectangle"})] {
        let made = run(&mut s, "connector.autoconnect", params);
        assert_eq!(layers_of(&s, u32::try_from(made["id"].as_u64().unwrap()).unwrap()), ["L1"], "{made}");
        assert_dynamic(&s, connector_of(&made), "AutoConnect");
    }
    let neighbour = drop_shape(&mut s, "rectangle", 1.0, 4.0);
    let joined = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "left", "existing": true}));
    assert_eq!(joined["id"], json!(neighbour), "{joined}");
    assert_dynamic(&s, connector_of(&joined), "join");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_active_layer_takes_no_connector_of_the_connector_tool_and_takes_one_with_no_context() {
    let (mut s, from) = with_active_layer(None);
    let (tool, _) = by_tool(&mut s, from);
    assert_dynamic(&s, tool, "the Connector tool");
    let plain = id_of(&run(&mut s, "connector.add", json!({"from": {"id": from}, "to": {"x": 8.0, "y": 2.0}})));
    assert_eq!(layers_of(&s, plain), ["L1"]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_locked_layer_connector_is_passed_over_and_said_as_the_connector_tool_says_it() {
    let said = |id: u32| format!("layer \"Connector\" is locked, and a locked layer takes no new shape: shape {id} is not on it");
    let (mut s, from) = with_active_layer(Some(json!({"lock": true})));
    let (tool, answer) = by_tool(&mut s, from);
    assert_eq!(answer["notes"], json!([said(tool)]), "{answer}");
    assert_eq!(layers_of(&s, tool), ["L1"]);
    let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
    let connector = connector_of(&made);
    assert_eq!(made["notes"], json!([said(connector)]), "{made}");
    assert_eq!(layers_of(&s, connector), ["L1"]);
    assert_eq!(text_of(&s, connector).0, Some(8.0), "the text is the Dynamic connector's on whatever layer it is");
    drop_shape(&mut s, "rectangle", 1.0, 4.0);
    let joined = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "left", "existing": true}));
    assert_eq!(joined["notes"], json!([said(connector_of(&joined))]), "{joined}");
    assert_eq!(layers_of(&s, connector_of(&joined)), ["L1"]);
    assert_eq!(check_session(&s), Ok(()));
}

/// A dropped master whose own layer is locked has its note too, before the connector's.
#[test]
fn the_note_of_the_dropped_master_and_the_note_of_the_connector_are_both_said() {
    let (mut s, from) = blank_drawing();
    for name in ["Flowchart", "Connector"] {
        run(&mut s, "layer.add", json!({"name": name, "lock": true}));
    }
    let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right", "master": "decision", "stencil": "flowchart"}));
    let notes: Vec<&str> = made["notes"].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
    assert_eq!(notes.len(), 2, "{made}");
    assert!(notes[0].contains("\"Flowchart\"") && notes[1].contains("\"Connector\""), "{notes:?}");
    assert_eq!(check_session(&s), Ok(()));
}

/// A layer Connector that is hidden or whose Glue box is off is joined as any other: the glue a connector needs is that of the shapes it is glued to.
#[test]
fn a_hidden_layer_connector_or_one_that_allows_no_glue_takes_the_connector_all_the_same() {
    for settings in [json!({"visible": false}), json!({"glue": false})] {
        let (mut s, from) = with_active_layer(Some(settings.clone()));
        let (tool, answer) = by_tool(&mut s, from);
        assert_eq!(answer.get("notes"), None, "{settings}: {answer}");
        assert_dynamic(&s, tool, &settings.to_string());
        let made = run(&mut s, "connector.autoconnect", json!({"from": from, "direction": "right"}));
        assert_eq!(made.get("notes"), None, "{settings}: {made}");
        assert_eq!(made["end"]["id"], made["id"], "glued: {made}");
        assert_dynamic(&s, connector_of(&made), &settings.to_string());
        assert_eq!(check_session(&s), Ok(()), "{settings}");
    }
}
