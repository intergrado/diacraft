//! `command_run` of a command that draws a flow which BPMN forbids: what an agent reads of the refusal (`docs/mcp.md`, `docs/commands/connectors.md`).

use serde_json::{Value, json};

use crate::{call, talk, tool_text};

/// A flow drawn from an end event to an empty place.
fn draw() -> Value {
    json!({"from": {"id": 1}, "to": {"x": 6, "y": 4}, "page": 1, "context": "tool"})
}

/// The replies to a new drawing with an end event, to the flow with `params`, and to a look at the drawing.
fn replies(params: Value) -> Vec<Value> {
    let put = json!({"master": "bpmn.end-event", "stencil": "bpmn", "page": 1, "x": 2, "y": 4});
    talk(&[
        call(1, "command_run", json!({"id": "file.new"})),
        call(2, "command_run", json!({"id": "shape.drop", "params": put})),
        call(3, "command_run", json!({"id": "connector.add", "params": params})),
        call(4, "command_run", json!({"id": "document.inspect"})),
    ])
}

/// The words are the first text. The fields are the structured answer, and a second text for a client that reads none.
#[test]
fn an_agent_reads_the_fields_of_a_flow_that_bpmn_forbids() {
    let replies = replies(draw());
    assert_eq!(replies[1]["result"]["isError"], false, "{}", replies[1]);
    let result = &replies[2]["result"];
    assert_eq!(result["isError"], true, "{result}");
    assert!(tool_text(&replies[2]).contains("No sequence flow leaves an end event."), "{result}");
    let fields = json!({"reason": "out_of_end", "kind": "sequence", "from": 1, "to": null});
    assert_eq!(result["structuredContent"], fields);
    let blocks = result["content"].as_array().unwrap();
    assert_eq!(blocks.len(), 2, "{result}");
    assert_eq!(serde_json::from_str::<Value>(blocks[1]["text"].as_str().unwrap()).unwrap(), fields);
    assert_eq!(crate::tool_json(&replies[3])["history"]["undo"], 1, "the drop is the one undo step");
}

/// An error that is its words alone has no structured answer.
#[test]
fn an_error_that_is_words_alone_has_one_text() {
    let mut nowhere = draw();
    nowhere["from"] = json!({"id": 99});
    let replies = replies(nowhere);
    let result = &replies[2]["result"];
    assert_eq!(result["isError"], true, "{result}");
    assert_eq!(result["content"].as_array().map(Vec::len), Some(1), "{result}");
    assert!(result.get("structuredContent").is_none(), "{result}");
}
