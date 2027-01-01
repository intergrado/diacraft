//! The Behavior dialog's Connector tab as cells: what `shape.behavior` reads of a
//! connector, what `shape.set_behavior` writes for each list, each as one cell of its own, and that the choices are read back from all three file types.

use diacraft_doc::{Document, Owner};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{bad_params_msg, blank_session, run, snapshot};

/// The five cells of the Connector tab, in the order the test reads them.
const CELLS: [&str; 5] = ["ShapeRouteStyle", "ConLineRouteExt", "ConFixedCode", "ConLineJumpCode", "ConLineJumpStyle"];

/// Two boxes and the connector between them: `(connector, box, box)`.
fn joined(s: &mut Session) -> (u32, u32, u32) {
    let a = box_at(s, 2.0, 6.0);
    let b = box_at(s, 6.0, 3.0);
    let c = id_of(&run(s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    (c, a, b)
}

fn read(s: &mut Session, id: u32) -> Json {
    run(s, "shape.behavior", json!({"ids": [id]}))["shapes"][0].clone()
}

fn set(s: &mut Session, id: u32, mut params: Json) -> Json {
    params["ids"] = json!([id]);
    run(s, "shape.set_behavior", params)
}

fn refused(s: &mut Session, id: u32, mut params: Json) -> String {
    params["ids"] = json!([id]);
    let before = snapshot(s);
    let e = s.execute("shape.set_behavior", &params).expect_err("the call is refused");
    let now = snapshot(s);
    assert_eq!((now.document, now.undo_steps), (before.document, before.undo_steps), "a refusal changes nothing");
    bad_params_msg(&e).to_owned()
}

/// The number each of the five cells of the shape's own holds, `None` where it holds none.
fn own(d: &Document, id: u32) -> [Option<f64>; 5] {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).expect("the shape")).expect("the shape");
    CELLS.map(|name| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
}

#[test]
fn a_new_connector_reads_the_page_default_of_each_list_and_a_box_has_no_connector() {
    let mut s = blank_session();
    let (c, a, _) = joined(&mut s);
    assert_eq!(
        read(&mut s, c)["connector"],
        json!({"route_style": "page_default", "direction": null, "appearance": "page_default", "reroute": "freely", "jump_add": "as_page", "jump_style": "page_default"})
    );
    assert_eq!(read(&mut s, a)["connector"], Json::Null, "a box has no connector lists");
}

#[test]
fn each_list_writes_its_own_cell_and_no_other() {
    let mut s = blank_session();
    let (c, ..) = joined(&mut s);
    for (params, cell, want) in [
        (json!({"route_style": "org_chart"}), 0, 3.0),
        (json!({"route_style": "org_chart", "direction": "left_to_right"}), 0, 4.0),
        (json!({"route_style": "flowchart", "direction": "bottom_to_top"}), 0, 12.0),
        (json!({"route_style": "centre_to_centre"}), 0, 16.0),
        (json!({"route_style": "simple_vertical_horizontal"}), 0, 22.0),
        (json!({"route_style": "page_default"}), 0, 0.0),
        (json!({"appearance": "curved"}), 1, 2.0),
        (json!({"appearance": "straight"}), 1, 1.0),
        (json!({"appearance": "page_default"}), 1, 0.0),
        (json!({"reroute": "on_crossover"}), 2, 3.0),
        (json!({"reroute": "never"}), 2, 2.0),
        (json!({"jump_add": "neither"}), 3, 4.0),
        (json!({"jump_add": "never"}), 3, 1.0),
        (json!({"jump_style": "sides2"}), 4, 4.0),
        (json!({"jump_style": "square"}), 4, 3.0),
        (json!({"jump_style": "page_default"}), 4, 0.0),
    ] {
        let before = own(doc(&s), c);
        assert_eq!(set(&mut s, c, params.clone())["changed"], json!(1), "{params}");
        let after = own(doc(&s), c);
        assert_eq!(after[cell], Some(want), "{params}: {}", CELLS[cell]);
        for other in (0..CELLS.len()).filter(|i| *i != cell) {
            assert_eq!(after[other], before[other], "{params}: {} is not written", CELLS[other]);
        }
        let steps = snapshot(&s).undo_steps;
        assert_eq!(set(&mut s, c, params.clone())["changed"], json!(0), "the same again: {params}");
        assert_eq!(snapshot(&s).undo_steps, steps, "{params}");
    }
}

#[test]
fn a_direction_reads_back_with_its_style() {
    let mut s = blank_session();
    let (c, ..) = joined(&mut s);
    set(&mut s, c, json!({"route_style": "tree", "direction": "right_to_left"}));
    let got = read(&mut s, c)["connector"].clone();
    assert_eq!((got["route_style"].as_str(), got["direction"].as_str()), (Some("tree"), Some("right_to_left")), "{got}");
    set(&mut s, c, json!({"direction": "top_to_bottom"}));
    assert_eq!(read(&mut s, c)["connector"]["direction"], json!("top_to_bottom"), "a direction alone turns the style the connector has");
}

#[test]
fn a_connector_list_is_refused_for_a_box_and_for_a_word_it_has_not() {
    let mut s = blank_session();
    let (c, a, _) = joined(&mut s);
    assert!(refused(&mut s, a, json!({"reroute": "never"})).contains("not a connector"));
    assert!(refused(&mut s, c, json!({"route_style": "squiggle"})).contains("route_style"));
    assert!(refused(&mut s, c, json!({"route_style": "straight", "direction": "left_to_right"})).contains("direction"));
    assert!(refused(&mut s, c, json!({"direction": "left_to_right"})).contains("direction"), "a style that takes none");
    assert!(refused(&mut s, c, json!({"appearance": "wavy"})).contains("appearance"));
    assert!(refused(&mut s, c, json!({"jump_add": "sometimes"})).contains("jump_add"));
}

/// One call with lists of the Connector tab and a box of the Behavior tab is one step, and one Undo takes all of it back.
#[test]
fn one_call_over_several_lists_is_one_undo_step() {
    let mut s = blank_session();
    let (c, ..) = joined(&mut s);
    let before = own(doc(&s), c);
    let steps = snapshot(&s).undo_steps;
    let params = json!({"route_style": "network", "appearance": "curved", "reroute": "as_needed", "jump_add": "always", "jump_style": "gap", "non_printing": true});
    assert_eq!(set(&mut s, c, params)["changed"], json!(1));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    assert_eq!(s.history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(), Some("Behavior Properties"));
    assert_eq!(own(doc(&s), c), [Some(9.0), Some(2.0), Some(1.0), Some(2.0), Some(2.0)]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(own(doc(&s), c), before);
}

#[test]
fn the_lists_are_read_back_from_all_three_file_types() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let (c, ..) = joined(&mut s);
        let params = json!({"route_style": "flowchart", "direction": "left_to_right", "appearance": "curved", "reroute": "never", "jump_add": "always", "jump_style": "sides3"});
        set(&mut s, c, params.clone());
        let path = dir.path(&format!("connector.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let connector = doc(&again)
            .pages
            .get(0)
            .expect("the page")
            .shapes
            .iter()
            .find(|shape| shape.sheet.cell("BeginX").is_some())
            .map(|shape| shape.id)
            .unwrap_or_else(|| panic!("{extension}: no connector"));
        let got = read(&mut again, connector)["connector"].clone();
        for (key, value) in params.as_object().expect("a map") {
            assert_eq!(&got[key], value, "{extension}: {key}: {got}");
        }
    }
}

/// The same choices read back do not write a new cell, so a `shape.set_behavior` of what `shape.behavior` answers changes nothing.
#[test]
fn what_the_query_answers_for_a_connector_writes_nothing_when_sent_back() {
    let mut s = blank_session();
    let (c, ..) = joined(&mut s);
    set(&mut s, c, json!({"route_style": "tree", "jump_add": "other"}));
    let mut params = read(&mut s, c)["connector"].clone();
    params.as_object_mut().expect("a map").retain(|_, v| !v.is_null());
    let before = snapshot(&s);
    assert_eq!(set(&mut s, c, params)["changed"], json!(0));
    let now = snapshot(&s);
    assert_eq!((now.document, now.undo_steps), (before.document, before.undo_steps));
}

#[test]
fn an_error_of_the_engine_is_words() {
    let mut s = blank_session();
    let (c, ..) = joined(&mut s);
    let e: EngineError = s.execute("shape.set_behavior", &json!({"ids": [c, 99], "reroute": "never"})).unwrap_err();
    assert!(e.to_string().contains("no shape 99"), "{e}");
}
