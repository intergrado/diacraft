//! What the integration tests cannot reach: the nets under the tools and under the protocol code, tried with
//! closures that panic. No tool or message panics today, so only a closure can make one.

use diacraft_engine::Session;
use serde_json::{Map, Value, json};

use crate::backend::{Backend, Refused};
use crate::protocol::guarded as protocol_guarded;
use crate::tools::guarded as tool_guarded;
use crate::tools::{self, Image, ToolResult};

#[test]
fn a_panic_in_a_tool_is_an_iserror_result_that_says_so() {
    let result = tool_guarded("command_run", || -> Result<Value, Refused> { panic!("boom\u{1b}[2J") });
    assert!(result.is_error);
    assert!(
        result.text.contains("internal error in `command_run`") && result.text.contains("boom") && result.text.contains("please report"),
        "{}",
        result.text
    );
    // The panic's message is a client's text, in effect: it does not reach the reply as a terminal escape.
    assert!(!result.text.contains('\u{1b}'), "{:?}", result.text);
    // Nothing is left behind: the next call is an ordinary one.
    let fine = tool_guarded("command_run", || Ok(json!({"a": 1})));
    assert_eq!((fine.text.as_str(), fine.is_error), ("{\"a\":1}", false));
    let failed = tool_guarded("command_run", || Err("no document open".to_owned().into()));
    assert_eq!((failed.text.as_str(), failed.is_error), ("no document open", true));
}

#[test]
fn a_panic_in_the_protocol_code_is_an_internal_error_for_that_message() {
    let reply = protocol_guarded(Some(json!(7)), || panic!("boom")).expect("a request is answered");
    assert_eq!(reply["id"], 7);
    assert_eq!(reply["error"]["code"], -32603);
    assert!(reply["error"]["message"].as_str().is_some_and(|m| m.contains("boom") && m.contains("please report")), "{reply}");
    // A notification has nobody to tell.
    assert_eq!(protocol_guarded(None, || panic!("boom")), None);
    // And nothing is changed for a handler that does not panic.
    assert_eq!(protocol_guarded(Some(json!(1)), || Some(json!(5))), Some(json!(5)));
    assert_eq!(protocol_guarded(Some(json!(1)), || None), None);
}

#[test]
fn a_hidden_character_in_a_tools_answer_or_error_is_written_as_an_escape() {
    let ok = tool_guarded("command_run", || Ok(json!({"name": "a\u{200b}b"})));
    assert_eq!((ok.text.as_str(), ok.is_error), ("{\"name\":\"a\\u200bb\"}", false));
    let failed = tool_guarded("command_run", || Err("no page called a\u{200b}b".to_owned().into()));
    assert_eq!((failed.text.as_str(), failed.is_error), ("no page called a\\u200bb", true));
}

/// A result with no picture is the text block alone, to the byte as before there was a picture; one with a picture has the image block after the text.
#[test]
fn a_result_has_an_image_block_only_when_it_has_a_picture() {
    let plain = ToolResult { text: "{\"a\":1}".to_owned(), is_error: false, image: None, fields: None };
    let line = serde_json::to_string(&plain.to_value()).unwrap();
    assert_eq!(line, r#"{"content":[{"text":"{\"a\":1}","type":"text"}],"isError":false}"#);
    let failed = ToolResult { text: "no".to_owned(), is_error: true, image: None, fields: None };
    assert_eq!(failed.to_value(), json!({"content": [{"type": "text", "text": "no"}], "isError": true}));
    let image = Some(Image { data: "UE5H".to_owned(), mime: "image/png" });
    let pictured = ToolResult { text: "{}".to_owned(), is_error: false, image, fields: None };
    let blocks = json!([{"type": "text", "text": "{}"}, {"type": "image", "data": "UE5H", "mimeType": "image/png"}]);
    assert_eq!(pictured.to_value(), json!({"content": blocks, "isError": false}));
}

/// What an error says to a program beside its words follows them, as the structured answer and, for a client that reads none, as a text of its own.
#[test]
fn an_error_with_fields_gives_them_after_its_words() {
    let fields = Map::from_iter([("reason".to_owned(), json!("into_start"))]);
    let failed = tool_guarded("command_run", || Err(Refused { words: "no".to_owned(), fields: Some(fields) }));
    let blocks = json!([{"type": "text", "text": "no"}, {"type": "text", "text": "{\"reason\":\"into_start\"}"}]);
    assert_eq!(failed.to_value(), json!({"content": blocks, "structuredContent": {"reason": "into_start"}, "isError": true}));
}

/// The six tools that give no picture answer with the text block alone, whether the call works or not.
#[test]
fn every_tool_but_page_picture_answers_with_no_picture() {
    let mut backend = Backend::Headless(Box::new(Session::new()));
    let others: Vec<&str> = tools::names().into_iter().filter(|name| *name != "page_picture").collect();
    assert_eq!(others.len(), 6);
    for name in others {
        let result = tools::call(&mut backend, tools::find(name).unwrap(), Map::new());
        assert_eq!(result.image, None, "{name}: {}", result.text);
    }
    let run = Map::from_iter([("id".to_owned(), json!("file.new"))]);
    let made = tools::call(&mut backend, tools::find("command_run").unwrap(), run);
    assert_eq!((made.is_error, made.image), (false, None), "{}", made.text);
}
