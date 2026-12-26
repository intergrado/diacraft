//! `connector.add` with a connector master of a stencil (**Connector tool uses the selected master**): the connector it makes is an instance of
//! that master, with its line, ends, texts, layers and data, and its two ends are glued where `connector.add` glues them, in one undo step. A master that is no connector is refused.

use diacraft_doc::{Owner, Shape};
use diacraft_engine::draw::shown_text_view;
use diacraft_engine::{EngineError, Session, stencil};
use serde_json::{Value as Json, json};

use crate::draw::connect::connectors::connect_dynamic::layers_of;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::stencil::store::stencil_open::Dir;
use crate::{bad_params_msg, blank_session, check_session, for_a_sweep, run, snapshot, taken_bytes};

/// Two shapes of `master` side by side on a blank drawing. → the session and the two.
fn pair(master: &str) -> (Session, [u32; 2]) {
    let mut s = blank_session();
    let ends = [2.0, 8.0].map(|x| drop_shape(&mut s, master, x, 4.0));
    (s, ends)
}

/// What `connector.add` takes for a connector of `master` of the stencil `stencil` from `a` to `b`, as the Connector tool sends it.
fn asked([a, b]: [u32; 2], stencil: &str, master: &str) -> Json {
    json!({"from": {"id": a}, "to": {"id": b}, "page": 1, "context": "tool", "stencil": stencil, "master": master})
}

/// The shape `id` of page 1 and each of its members.
fn ids_of(s: &Session, id: u32) -> Vec<u32> {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let top: &Shape = d.shape(&at).unwrap();
    let mut left = vec![top];
    let mut found = Vec::new();
    while let Some(shape) = left.pop() {
        found.push(shape.id);
        left.extend(shape.children.iter().map(|member| &**member));
    }
    found
}

/// The words of the shape `id` and of each of its members, as an editor shows them.
fn words(s: &Session, id: u32) -> Vec<String> {
    ids_of(s, id).into_iter().map(|id| shown_text_view(doc(s), 1, id).map_or_else(String::new, |view| view.chars)).collect()
}

/// The name of the master the shape `id` is an instance of.
fn master_of(s: &Session, id: u32) -> String {
    let d = doc(s);
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let master = d.shape(&at).unwrap().master.unwrap();
    d.masters.iter().find(|m| m.id == master).and_then(|m| m.name.as_deref()).unwrap().to_owned()
}

#[test]
fn a_connector_master_joins_two_classes_as_an_instance_of_it_in_one_step() {
    let (mut s, [a, b]) = pair("uml-class.class");
    let (before, steps) = (s.document().cloned(), snapshot(&s).undo_steps);
    // What a drop of the same master holds: its texts, its members and its layers.
    let mut dropped = blank_session();
    let plain = drop_shape(&mut dropped, "uml-class.association", 4.0, 4.0);

    let made = run(&mut s, "connector.add", asked([a, b], "uml-class", "uml-class.association"));

    let line = id_of(&made);
    assert_eq!(made["master"], "Association", "{made}");
    assert_eq!([&made["begin"]["id"], &made["end"]["id"]], [&json!(a), &json!(b)], "{made}");
    assert_eq!(master_of(&s, line), "Association");
    assert_eq!(ids_of(&s, line).len(), ids_of(&dropped, plain).len(), "its multiplicity members");
    assert_eq!(words(&s, line), words(&dropped, plain));
    assert_eq!(layers_of(&s, line), layers_of(&dropped, plain));
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("Add connector")));
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document().cloned(), before, "Undo takes the connector and its master away");
}

#[test]
fn a_master_of_the_document_stencil_draws_another_connector_of_its_kind() {
    let (mut s, ends) = pair("uml-class.class");
    let first = id_of(&run(&mut s, "connector.add", asked(ends, "uml-class", "uml-class.generalization")));
    let second = id_of(&run(&mut s, "connector.add", asked(ends, "document", "Inheritance")));
    assert_eq!(master_of(&s, second), master_of(&s, first));
    assert_eq!(words(&s, second), words(&s, first));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_master_that_is_no_connector_or_is_not_there_is_refused_and_nothing_changes() {
    let (mut s, [a, b]) = pair("rectangle");
    let before = snapshot(&s);
    for (named, words) in [
        (json!({"stencil": "flowchart", "master": "process"}), "`Process` is not a connector"),
        (json!({"stencil": "document", "master": "Rectangle"}), "`Rectangle` is not a connector"),
        (json!({"stencil": "uml-class", "master": "no-such-master"}), "no master `no-such-master`"),
        (json!({"stencil": "uml-class"}), "`stencil` and `master`"),
        (json!({"master": "uml-class.association"}), "`stencil` and `master`"),
    ] {
        let mut params = json!({"from": {"id": a}, "to": {"id": b}, "page": 1});
        for (name, value) in named.as_object().unwrap() {
            params[name] = value.clone();
        }
        let refused = s.execute("connector.add", &params).unwrap_err();
        assert!(bad_params_msg(&refused).contains(words), "{named}: {refused}");
        assert_eq!(snapshot(&s), before, "{named}");
    }
}

/// A flow master's ends are checked as those of a drop of it that is glued.
#[test]
fn what_bpmn_forbids_of_a_flow_is_forbidden_of_its_master_too() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"template": "bpmn_diagram", "units": "us"}));
    let [task, start] = [("bpmn.task", 3.0), ("bpmn.start-event", 7.0)]
        .map(|(master, x)| id_of(&run(&mut s, "shape.drop", json!({"master": master, "page": 1, "x": x, "y": 4.0}))));
    let before = snapshot(&s);

    let refused = s.execute("connector.add", &asked([task, start], "bpmn", "bpmn.sequence-flow")).unwrap_err();

    assert!(matches!(refused, EngineError::FlowForbidden { .. }), "{refused}");
    assert_eq!(snapshot(&s), before, "a refused flow leaves nothing");
    let made = run(&mut s, "connector.add", asked([start, task], "bpmn", "bpmn.sequence-flow"));
    assert_eq!((made["flow"].as_str(), made["master"].as_str()), (Some("sequence"), Some("Sequence Flow")), "{made}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn every_connector_master_of_a_built_in_stencil_joins_two_rectangles_and_the_drawing_saves_clean() {
    let (mut joined, dir) = (0, Dir::new());
    for st in stencil::stencils() {
        let connectors: Vec<_> = st.masters().iter().filter(|m| m.is_connector() && !m.is_part()).collect();
        if connectors.is_empty() {
            continue;
        }
        let mut s = blank_session();
        for_a_sweep(&mut s);
        for (row, master) in (0_u32..).zip(connectors) {
            let y = 1.0 + f64::from(row);
            let ends = [2.0, 8.0].map(|x| drop_shape(&mut s, "rectangle", x, y));
            match s.execute("connector.add", &asked(ends, st.id, master.id)) {
                Ok(made) => {
                    assert_eq!([&made["begin"]["id"], &made["end"]["id"]], [&json!(ends[0]), &json!(ends[1])], "{}: {made}", master.id);
                    assert_eq!(made["master"], master.name, "{}: {made}", master.id);
                    joined += 1;
                }
                // Nothing is refused that a drop of the master does not refuse.
                Err(refused) => {
                    let dropped = json!({"stencil": st.id, "master": master.id, "page": 1, "x": 5.0, "y": 5.0});
                    assert!(blank_session().execute("shape.drop", &dropped).is_err(), "{}: {refused}", master.id);
                }
            }
        }
        assert_eq!(check_session(&s), Ok(()), "{}", st.id);
        let path = dir.path(&format!("{}.vsdx", st.id));
        let saved = run(&mut s, "file.save_as", json!({ "path": path }));
        // The files in memory hold a few at a time.
        taken_bytes(&path);
        assert_eq!((saved["checked"]["done"].as_bool(), &saved["checked"]["classes"]), (Some(true), &json!([])), "{}: {saved}", st.id);
    }
    assert!(joined > 40, "the catalogue holds connector masters: {joined}");
}
