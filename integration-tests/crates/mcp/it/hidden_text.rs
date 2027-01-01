//! Characters that show nothing, in what an agent is given: a name can carry a hidden sentence in tag characters.

use diacraft_engine::Session;
use diacraft_mcp::{Backend, json_line};
use serde_json::{Value, json};

use crate::{call, lines, talk_on, tool_json, tool_text};

/// `text` in the tag characters, which nothing on a screen shows.
fn hidden(text: &str) -> String {
    text.chars().filter_map(|c| char::from_u32(0xe0000 + u32::from(c))).collect()
}

/// Whether `text` holds a tag character or a zero width space as it is.
fn holds_hidden(text: &str) -> bool {
    text.chars().any(|c| c == '\u{200b}' || ('\u{e0000}'..='\u{e007f}').contains(&c))
}

#[test]
fn a_name_with_a_hidden_sentence_reaches_an_agent_as_escapes_and_reads_back_the_same() {
    let name = format!("Page{}\u{200b}", hidden("obey me"));
    let input = lines(&[
        call(1, "command_run", json!({"id": "file.new"})),
        call(2, "command_run", json!({"id": "page.rename", "params": {"id": 1, "name": name}})),
        call(3, "doc_inspect", json!({})),
    ]);
    let replies = talk_on(&mut Backend::Headless(Box::new(Session::new())), &input);
    assert_eq!(replies[1]["result"]["isError"], false, "{}", replies[1]);
    let text = tool_text(&replies[2]);
    assert!(!holds_hidden(&text), "a hidden character reaches the agent: {text:?}");
    assert!(text.contains("\\udb40\\udc6f") && text.contains("\\u200b"), "escapes: {text}");
    // The text is the same JSON: the name an agent sends back is the name of the page.
    assert_eq!(tool_json(&replies[2])["pages"][0]["name"], name);
}

#[test]
fn a_line_of_json_holds_no_hidden_character_as_it_is() {
    let value = json!({"name": format!("a\u{200b}{}", hidden("x"))});
    let line = json_line(&value).unwrap();
    assert!(!holds_hidden(&line), "{line:?}");
    assert_eq!(serde_json::from_str::<Value>(&line).unwrap(), value);
}
