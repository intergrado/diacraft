//! The Behavior dialog writes nothing that a person did not change: for one shape of every built-in stencil, what `shape.behavior` answers, sent back
//! to `shape.set_behavior`, changes no cell and makes no undo step, so a formula the tabs do not understand is never lost.

use std::collections::BTreeMap;

use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, all_masters};
use serde_json::{Map, Value as Json, json};

use crate::{blank_session, run, snapshot};

/// The masters of each built-in stencil, by the stencil its id names.
fn by_stencil() -> BTreeMap<&'static str, Vec<&'static MasterSpec>> {
    let mut out: BTreeMap<&'static str, Vec<&'static MasterSpec>> = BTreeMap::new();
    for master in all_masters() {
        out.entry(master.id.split_once('.').map_or(master.id, |(stencil, _)| stencil)).or_default().push(master);
    }
    out
}

/// Drops the first master of `masters` that a plain drop takes, and gives the shapes it made. Parts and patterns take no drop alone.
fn drop_one(s: &mut Session, stencil: &str, masters: &[&'static MasterSpec]) -> Vec<u32> {
    let before: Vec<u32> = shapes_of(s);
    let taken = masters
        .iter()
        .any(|master| s.execute("shape.drop", &json!({"master": master.id, "stencil": stencil, "page": 1, "x": 4.0, "y": 5.0})).is_ok());
    if taken { shapes_of(s).into_iter().filter(|id| !before.contains(id)).collect() } else { Vec::new() }
}

/// The ids of the top-level shapes of page 1.
fn shapes_of(s: &Session) -> Vec<u32> {
    s.document().and_then(|d| d.page(1)).map(|p| p.shapes.iter().map(|shape| shape.id).collect()).unwrap_or_default()
}

/// What `shape.behavior` said of `shape`, as parameters of `shape.set_behavior`: each value that can be written, of the boxes that fit.
fn sent_back(shape: &Json) -> Map<String, Json> {
    let mut out = Map::new();
    let fits: Vec<&str> = shape["fits"].as_array().map_or_else(Vec::new, |a| a.iter().filter_map(Json::as_str).collect());
    for key in fits {
        out.insert(key.to_owned(), shape[key].clone());
    }
    if shape["placement_fits"] == json!(true) {
        for key in ["placement", "route_through_x", "route_through_y", "do_not_move", "no_move_on_drop", "allow_on_top", "plow"] {
            out.insert(key.to_owned(), shape[key].clone());
        }
    }
    if let Some(choice @ ("default" | "nothing" | "text" | "group_window" | "sheet" | "help" | "page")) = shape["double_click"].as_str() {
        out.insert("double_click".to_owned(), json!(choice));
        for key in ["help_text", "goto_page", "new_window"] {
            if !shape[key].is_null() {
                out.insert(key.to_owned(), shape[key].clone());
            }
        }
    }
    if !shape["interaction"].is_null() {
        out.insert("interaction".to_owned(), shape["interaction"].clone());
    }
    if let Some(connector) = shape["connector"].as_object() {
        out.extend(connector.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), v.clone())));
    }
    out
}

#[test]
fn a_shape_of_every_stencil_keeps_its_cells_when_its_own_values_are_sent_back() {
    let mut wrong = Vec::new();
    let mut looked_at = 0;
    for (stencil, masters) in by_stencil() {
        let mut s = blank_session();
        for id in drop_one(&mut s, stencil, &masters) {
            let answer = run(&mut s, "shape.behavior", json!({"ids": [id], "page": 1}));
            let mut params = sent_back(&answer["shapes"][0]);
            if params.is_empty() {
                continue;
            }
            params.insert("ids".to_owned(), json!([id]));
            params.insert("page".to_owned(), json!(1));
            let before = snapshot(&s);
            let done = s.execute("shape.set_behavior", &Json::Object(params.clone()));
            looked_at += 1;
            match done {
                Ok(done) if done["changed"] == json!(0) && snapshot(&s).document == before.document => {}
                other => wrong.push(format!("{stencil}: shape {id}: {other:?} for {params:?}")),
            }
        }
    }
    assert!(looked_at > 40, "the loop looked at {looked_at} shapes");
    assert!(wrong.is_empty(), "{} shapes changed or were refused:\n{}", wrong.len(), wrong.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
}
