//! `layer.apply`: the changes the layer dialogs send as one command and one undo step, with no cap of a batch on how many layers they change.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::blank_session;

/// A drawing with one page and `count` layers named `L000` on.
fn with_layers(count: usize) -> Session {
    let mut s = blank_session();
    for n in 0..count {
        s.execute("layer.add", &json!({"name": format!("L{n:03}")})).unwrap();
    }
    s
}

fn layers(s: &mut Session) -> Vec<Value> {
    s.execute("layer.list", &json!({})).unwrap()["layers"].as_array().unwrap().clone()
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

#[test]
fn three_hundred_layers_are_hidden_in_one_step() {
    let mut s = with_layers(300);
    let before = steps(&s);
    let set: Vec<Value> = (0..300).map(|n| json!({"layer": format!("L{n:03}"), "visible": false})).collect();
    let answer = s.execute("layer.apply", &json!({"set": set})).unwrap();
    assert_eq!(answer["set"], 300);
    assert!(layers(&mut s).iter().all(|l| l["visible"] == false));
    assert_eq!(steps(&s), before + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Layer Properties"));
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(layers(&mut s).iter().all(|l| l["visible"] == true));
}

#[test]
fn the_parts_run_as_removals_then_changes_then_new_layers_then_the_unreferenced() {
    let mut s = with_layers(3);
    let before = steps(&s);
    // `L000` goes, `L001` takes the name the removed layer had, a new `L001` is made under the freed name, and the layers no shape is on go after all
    // of that.
    let answer = s
        .execute(
            "layer.apply",
            &json!({
                "delete": [{"layer": "L000"}],
                "set": [{"layer": "L001", "name": "L000"}],
                "add": [{"name": "L001"}],
                "label": "Changes",
            }),
        )
        .unwrap();
    assert_eq!((answer["removed"].clone(), answer["set"].clone(), answer["added"].clone()), (json!(1), json!(1), json!([2])));
    let names: Vec<String> = layers(&mut s).iter().map(|l| l["name"].as_str().unwrap().to_owned()).collect();
    assert_eq!(names, ["L000", "L002", "L001"]);
    assert_eq!(steps(&s), before + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Changes"));
    let answer = s.execute("layer.apply", &json!({"unreferenced": true})).unwrap();
    assert_eq!(answer["removed"], 3);
    assert!(layers(&mut s).is_empty());
}

#[test]
fn a_refusal_in_the_middle_changes_nothing_and_names_the_entry() {
    let mut s = with_layers(3);
    s.execute("layer.set", &json!({"layer": "L002", "lock": true})).unwrap();
    let before = steps(&s);
    let set = json!([{"layer": "L000", "visible": false}, {"layer": "L002", "active": true}, {"layer": "L001", "visible": false}]);
    let refused = s.execute("layer.apply", &json!({"set": set})).unwrap_err().to_string();
    assert!(refused.contains("`set` entry 1") && refused.contains("locked"), "{refused}");
    assert!(layers(&mut s).iter().all(|l| l["visible"] == true), "no entry has an effect");
    assert_eq!(steps(&s), before);
}

#[test]
fn a_batch_holds_it_as_one_of_its_steps() {
    let mut s = with_layers(1);
    let before = steps(&s);
    let commands = json!([
        {"command": "layer.apply", "params": {"add": [{"name": "New"}]}},
        {"command": "layer.apply", "params": {"set": [{"layer": "New", "visible": false}]}},
    ]);
    s.execute("command.batch", &json!({"commands": commands, "label": "Both"})).unwrap();
    assert_eq!(layers(&mut s).len(), 2);
    assert_eq!(steps(&s), before + 1);
}

#[test]
fn each_array_holds_at_most_the_layers_of_a_page_and_no_entry_names_a_page() {
    let mut s = with_layers(1);
    let many: Vec<Value> = (0..4097).map(|n| json!({"name": format!("N{n}")})).collect();
    let refused = s.execute("layer.apply", &json!({"add": many})).unwrap_err().to_string();
    assert!(refused.contains("at most 4096"), "{refused}");
    let refused = s.execute("layer.apply", &json!({"set": [{"layer": 0, "page": 1}]})).unwrap_err().to_string();
    assert!(refused.contains("`set` entry 0") && refused.contains("page"), "{refused}");
    let refused = s.execute("layer.apply", &json!({"add": [7]})).unwrap_err().to_string();
    assert!(refused.contains("`add` entry 0"), "{refused}");
    assert_eq!(layers(&mut s).len(), 1);
}
