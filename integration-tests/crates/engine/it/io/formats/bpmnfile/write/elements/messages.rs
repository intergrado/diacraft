//! The messages of a drawing in the file: the envelope on a message flow, and a message with a shape of its own.

use super::*;

/// Two tasks in two pools with the message flow "asks" between them. → the tasks and the flow.
fn exchange() -> (Drawing, [u32; 2], u32) {
    let mut d = Drawing::new();
    let (_, desk) = d.pool(1, "Shop", 16.0);
    let (_, till) = d.pool(1, "Bank", 6.0);
    let tasks = [d.put(1, desk, "task", "T"), d.put(1, till, "task", "U")];
    let flow = d.flow(1, "message-flow", "asks", tasks);
    (d, tasks, flow)
}

fn message_id(shape: u32) -> String {
    format!("message_1_{shape}")
}

/// The envelope on a flow has no shape, and a message beside it has.
#[test]
fn v12_a_message_on_a_flow_is_its_envelope() {
    let (mut d, _, flow) = exchange();
    let [on_flow, alone] = ["Invoice", "Alone"].map(|text| d.drop(1, "message", text));
    d.pin(1, on_flow, flow);
    d.set(1, on_flow, "BpmnInitiating", false);
    let out = d.export();
    let messages = out.all("message");
    assert_eq!(messages.iter().map(|message| name(message)).collect::<Vec<_>>(), ["Invoice", "Alone"]);
    assert!(messages.iter().all(|message| out.holder(message.attr("id").unwrap()).is("definitions")));
    let id = format!("flow_1_{flow}");
    assert_eq!(out.with_id(&id).attr("messageRef"), Some(message_id(on_flow).as_str()));
    assert_eq!(out.edge(&id).attr("messageVisibleKind"), Some("non_initiating"));
    let shown = out.shown();
    assert!(shown.contains(&message_id(alone).as_str()) && !shown.contains(&message_id(on_flow).as_str()), "{shown:?}");
    assert_eq!(out.classes(), [""; 0]);

    // Opened, the envelope is on its flow, and written again it still is.
    let again = out.opened().export();
    assert_eq!(again.all("messageFlow").iter().map(|flow| flow.attr("messageRef")).collect::<Vec<_>>(), [Some(message_id(on_flow).as_str())]);
    assert_eq!(again.all("message").len(), 2);
}

/// A page that grows at the bottom carries the envelope with its flow (`page.md`), so that it is the flow's still.
#[test]
fn a_message_on_a_flow_is_its_envelope_after_the_page_grew() {
    let (mut d, _, flow) = exchange();
    let message = d.drop(1, "message", "Invoice");
    d.pin(1, message, flow);
    run(&mut d.s, "page.auto_size", json!({"page": 1, "on": true}));
    let height = |d: &mut Drawing| run(&mut d.s, "page.setup", json!({"page": 1}))["height"].as_f64().unwrap();
    let before = height(&mut d);
    d.drop_at(1, "task", "Below", [5.0, -3.0]);
    assert!(height(&mut d) > before, "the page grew");
    let out = d.export();
    assert_eq!(out.with_id(&format!("flow_1_{flow}")).attr("messageRef"), Some(message_id(message).as_str()));
    assert!(!out.shown().contains(&message_id(message).as_str()));
}

/// A flow has one envelope, the first in drawing order, and a message that a connector ends on is drawn.
#[test]
fn a_second_message_on_a_flow_and_one_with_a_line_have_shapes() {
    let (mut d, tasks, flow) = exchange();
    let [noted, first, second] = ["Noted", "First", "Second"].map(|text| d.drop(1, "message", text));
    for message in [noted, first, second] {
        d.pin(1, message, flow);
        d.set(1, message, "BpmnInitiating", true);
    }
    d.flow(1, "association", "", [noted, tasks[0]]);
    let out = d.export();
    let id = format!("flow_1_{flow}");
    assert_eq!(out.with_id(&id).attr("messageRef"), Some(message_id(first).as_str()));
    assert_eq!(out.edge(&id).attr("messageVisibleKind"), Some("initiating"));
    let shown = out.shown();
    assert_eq!([noted, first, second].map(|message| shown.contains(&message_id(message).as_str())), [true, false, true]);
}

/// A message on a sequence flow or on an association is no envelope.
#[test]
fn e11_a_message_on_another_kind_of_flow_has_a_shape_of_its_own() {
    for master in ["sequence-flow", "association"] {
        let mut d = Drawing::new();
        let tasks = ["T", "U"].map(|name| d.drop(1, "task", name));
        let flow = d.flow(1, master, "", tasks);
        let message = d.drop(1, "message", "Invoice");
        d.pin(1, message, flow);
        let out = d.export();
        assert_eq!(out.all("message").len(), 1, "{master}");
        assert!(out.shown().contains(&message_id(message).as_str()), "{master}");
        assert_eq!(out.with_id(&format!("flow_1_{flow}")).attr("messageRef"), None, "{master}");
    }
}

/// An envelope that a person took off its flow after the file was opened has a shape of its own, whatever the page was found to hold when it was opened.
#[test]
fn an_envelope_that_was_moved_away_is_none() {
    let (mut d, _, flow) = exchange();
    let message = d.drop(1, "message", "Invoice");
    d.pin(1, message, flow);
    let mut again = d.export().opened();
    let shape = id_at(&again.told(1, "Invoice"), "shape");
    for cell in ["PinX", "PinY"] {
        run(&mut again.s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": cell, "formula": "3 in"}));
    }
    let out = again.export();
    assert!(out.shown().contains(&message_id(message).as_str()));
    assert!(out.all("messageFlow").iter().all(|flow| flow.attr("messageRef").is_none()));
}
