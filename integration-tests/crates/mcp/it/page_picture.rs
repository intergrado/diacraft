//! `page_picture`, the tool that hands an agent the picture of a page: two blocks, the answer as text and the PNG as an image.

use diacraft_engine::Session;
use diacraft_mcp::{Backend, tool_definitions};
use diacraft_testkit::build::{DocBuilder, PageBuilder};
use diacraft_testkit_base::base64::base64;
use serde_json::{Value, json};

use crate::{call, lines, request, talk_on, tool_json, tool_text};

const WHITE: [u8; 4] = [255, 255, 255, 255];
const RED: [u8; 4] = [255, 0, 0, 255];

/// A headless server, one request at a time on the same session.
struct Server {
    backend: Backend,
    next: u64,
}

/// A PNG, decoded: its size in pixels and its pixels as RGBA, row by row.
struct Picture {
    width: u32,
    height: u32,
    rgba: Vec<u8>,
}

impl Server {
    fn new() -> Server {
        Server { backend: Backend::Headless(Box::new(Session::new())), next: 1 }
    }

    /// One `tools/call`; the reply.
    fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.next += 1;
        talk_on(&mut self.backend, &lines(&[call(self.next, tool, arguments)])).remove(0)
    }

    /// A `command_run` that must work.
    fn run(&mut self, id: &str, params: Value) -> Value {
        let reply = self.call("command_run", json!({"id": id, "params": params}));
        assert_eq!(reply["result"]["isError"], false, "{id}: {reply}");
        tool_json(&reply)
    }

    /// A Letter page in portrait (8.5 by 11 in) with one red rectangle in its middle.
    fn letter() -> Server {
        let mut server = Server::new();
        server.run("file.new", json!({}));
        server.run("page.size", json!({"width": 8.5, "height": 11}));
        let id = server.run("shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.25, "y": 5.5}))["id"].clone();
        server.run("shape.format", json!({"ids": [id], "fill": "#ff0000", "page": 1}));
        server
    }
}

impl Picture {
    fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let at = (y as usize * self.width as usize + x as usize) * 4;
        self.rgba[at..at + 4].try_into().unwrap()
    }
}

/// The bytes of standard Base64 text, `None` for text that is not it (padding only at the end, no line breaks).
fn unbase64(text: &str) -> Option<Vec<u8>> {
    const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let (mut bytes, mut held, mut bits) = (Vec::with_capacity(text.len() / 4 * 3), 0u32, 0u32);
    for ch in text.trim_end_matches('=').chars() {
        held = (held << 6) | u32::try_from(ALPHABET.find(ch)?).ok()?;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            bytes.push(u8::try_from((held >> bits) & 0xff).ok()?);
        }
    }
    // Encoded again, it is the same text: padded, and of the standard alphabet.
    (base64(&bytes) == text).then_some(bytes)
}

fn decode(png: &[u8]) -> Picture {
    let mut reader = png::Decoder::new(std::io::Cursor::new(png)).read_info().unwrap();
    let mut rgba = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut rgba).unwrap();
    assert_eq!((info.color_type, info.bit_depth), (png::ColorType::Rgba, png::BitDepth::Eight));
    Picture { width: info.width, height: info.height, rgba }
}

/// The two blocks of a picture's reply: the text block's JSON, and the picture decoded. Every rule of the shape is checked on the way.
fn two_blocks(reply: &Value) -> (Value, Picture) {
    assert_eq!(reply["result"]["isError"], false, "{reply}");
    let content = reply["result"]["content"].as_array().unwrap();
    assert_eq!(content.len(), 2, "{reply}");
    assert_eq!(content[0]["type"], "text");
    let text = content[0]["text"].as_str().unwrap();
    assert!(text.len() < 1_000, "the text block holds the picture: {} characters", text.len());
    let told: Value = serde_json::from_str(text).unwrap();
    assert!(told.get("png").is_none(), "{told}");
    assert_eq!((&content[1]["type"], &content[1]["mimeType"]), (&json!("image"), &json!("image/png")), "{reply}");
    let keys: Vec<&String> = content[1].as_object().unwrap().keys().collect();
    assert_eq!(keys, ["data", "mimeType", "type"]);
    let data = content[1]["data"].as_str().unwrap();
    let png = unbase64(data).expect("standard base64, padded, with no line breaks");
    assert_eq!(told["bytes"].as_u64(), Some(png.len() as u64));
    let picture = decode(&png);
    assert_eq!((told["width"].as_u64(), told["height"].as_u64()), (Some(u64::from(picture.width)), Some(u64::from(picture.height))), "{told}");
    (told, picture)
}

/// The words of a refusal: one text block, with `isError`.
fn refusal(reply: &Value) -> String {
    assert_eq!(reply["result"]["isError"], true, "{reply}");
    let content = reply["result"]["content"].as_array().unwrap();
    assert_eq!(content.len(), 1, "{reply}");
    assert_eq!(content[0]["type"], "text");
    tool_text(reply)
}

#[test]
fn a_headless_session_answers_a_picture_in_two_blocks() {
    let mut server = Server::letter();
    let (told, picture) = two_blocks(&server.call("page_picture", json!({})));
    assert_eq!((picture.width, picture.height), (792, 1024), "1,024 on the longer side when left out");
    assert_eq!(told["page"]["id"], 1);
    assert_eq!(picture.pixel(396, 512), RED, "the box that `command_run` drew is in the middle");
    assert_eq!(picture.pixel(0, 0), WHITE);
}

#[test]
fn max_side_sets_the_longer_side_and_page_picks_the_page() {
    let mut server = Server::letter();
    for (max_side, size) in [(64, (50, 64)), (4096, (3166, 4096))] {
        let (_, picture) = two_blocks(&server.call("page_picture", json!({"max_side": max_side})));
        assert_eq!((picture.width, picture.height), size, "max_side {max_side}");
    }
    let added = server.run("page.add", json!({}))["id"].clone();
    let (told, picture) = two_blocks(&server.call("page_picture", json!({"page": added, "max_side": 64})));
    assert_eq!(told["page"]["id"], added);
    assert_eq!(picture.pixel(picture.width / 2, picture.height / 2), WHITE, "the new page is empty");
    // `null` is a key left out.
    let (told, picture) = two_blocks(&server.call("page_picture", json!({"page": null, "max_side": null})));
    assert_eq!((told["page"]["id"].clone(), picture.height), (json!(1), 1024));
}

#[test]
fn each_refusal_is_one_text_block_with_iserror() {
    let mut server = Server::new();
    assert!(refusal(&server.call("page_picture", json!({}))).contains("no document"), "no document open");
    server.run("file.new", json!({}));
    let words = refusal(&server.call("page_picture", json!({"page": 99})));
    assert!(words.contains("99"), "{words}");
    for page in [json!("1"), json!(-1), json!(1.5), json!(1e300), json!(true), json!([1])] {
        let words = refusal(&server.call("page_picture", json!({"page": page})));
        assert!(words.contains("page"), "page {page}: {words}");
    }
    for side in [json!(31), json!(4097), json!(100.5), json!(-1), json!("1024"), json!(1e300), json!(0)] {
        let words = refusal(&server.call("page_picture", json!({"max_side": side})));
        assert!(words.contains("`max_side` must be a whole number from 32 to 4096"), "max_side {side}: {words}");
    }
    let words = refusal(&server.call("command_batch", json!({"steps": [{"id": "page.picture"}]})));
    assert!(words.contains("page.picture") && words.contains("batch"), "{words}");
    // A headless session has one drawing, so the number of one is refused in words.
    let words = refusal(&server.call("page_picture", json!({"drawing": 1})));
    assert_eq!(words, "`drawing` needs the app: a headless session has one drawing.");
    // Nothing was changed by any of them: there is still nothing to undo.
    let state = server.call("doc_inspect", json!({}));
    assert_eq!(tool_json(&state)["history"], json!({"undo": 0, "redo": 0}));
}

#[test]
fn a_page_with_no_size_is_refused_in_one_block() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    session
        .edit("build", |doc| {
            *doc = DocBuilder::new().page(1, PageBuilder::new()).build();
            Ok(())
        })
        .unwrap();
    let mut server = Server { backend: Backend::Headless(Box::new(session)), next: 1 };
    let words = refusal(&server.call("page_picture", json!({})));
    assert!(words.contains("the page has no size"), "{words}");
}

#[test]
fn two_calls_give_the_same_picture_and_the_drawing_has_no_step_more() {
    let mut server = Server::letter();
    let before = tool_json(&server.call("doc_inspect", json!({})));
    let first = server.call("page_picture", json!({"max_side": 256}));
    let second = server.call("page_picture", json!({"max_side": 256}));
    assert_eq!(first["result"], second["result"]);
    assert_eq!(tool_json(&server.call("doc_inspect", json!({}))), before, "no undo step and no other change");
}

#[test]
fn the_tool_takes_a_page_a_longer_side_and_a_drawing_and_nothing_else() {
    let tool = tool_definitions().into_iter().find(|t| t["name"] == "page_picture").expect("the seventh tool");
    let schema = &tool["inputSchema"];
    let names: Vec<&String> = schema["properties"].as_object().unwrap().keys().collect();
    assert_eq!(names, ["drawing", "max_side", "page"]);
    assert_eq!((&schema["additionalProperties"], schema.get("required")), (&json!(false), None));
    let page = &schema["properties"]["page"];
    assert_eq!((&page["type"], &page["minimum"]), (&json!("integer"), &json!(0)));
    let side = &schema["properties"]["max_side"];
    assert_eq!((&side["type"], &side["minimum"], &side["maximum"]), (&json!("integer"), &json!(32), &json!(4096)));
    let hints = &tool["annotations"];
    assert_eq!(
        (&hints["readOnlyHint"], &hints["destructiveHint"], &hints["idempotentHint"], &hints["openWorldHint"]),
        (&json!(true), &json!(false), &json!(true), &json!(false))
    );
    // What an agent reads of it.
    let words = tool["description"].as_str().unwrap();
    for part in ["export", "not the window", "1024", "doc_inspect", "folder", "ui_screenshot"] {
        assert!(words.contains(part), "{part}: {words}");
    }
    let mut server = Server::new();
    let reply = server.call("page_picture", json!({"path": "/tmp/x.png"}));
    assert_eq!(reply["error"]["code"], -32602, "{reply}");
    assert!(reply["error"]["message"].as_str().unwrap().contains("unknown argument `path`"), "{reply}");
}

#[test]
fn the_instructions_say_to_look_after_drawing() {
    let mut server = Server::new();
    let init = request(1, "initialize", json!({"protocolVersion": "2025-06-18"}));
    let reply = talk_on(&mut server.backend, &lines(&[init])).remove(0);
    let words = reply["result"]["instructions"].as_str().unwrap();
    let sentence = words.split(". ").find(|sentence| sentence.starts_with("page_picture")).unwrap_or_else(|| panic!("{words}"));
    for part in ["shows a page", "with or without the app", "after you draw"] {
        assert!(sentence.contains(part), "{part}: {sentence}");
    }
}
