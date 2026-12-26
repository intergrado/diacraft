//! A process step that leads to a page of its own: Create New, Link to Existing and the answer that says which shape leads where.
//!
//! The vectors are named after their rules. Unless a test says otherwise the page is US Letter, upright and unscaled, with the processes A, B, C and D of the basic flowchart shapes,
//! 1 by 0.75 in, with their pins at (1.5, 8), (3.5, 8), (5.5, 8) and (7.5, 8) in and their letter as text, and connectors c1, c2 and c3 from A to B, B to C and C to D.

mod keeps_lanes;
mod move_files;
mod move_out;
mod stand_in;

use diacraft_engine::draw::shown_text_view;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{Snapshot, bad_params_msg, blank_session, check_session, run, snapshot};

/// The drawing every test starts from.
struct Drawing {
    s: Session,
    shapes: [u32; 4],
    connectors: [u32; 3],
}

/// The words of a refusal of `id` with `params`, whether it is for the parameters or for the drawing as it is.
fn refused(s: &mut Session, id: &str, params: Json) -> String {
    let before = snapshot(s);
    let e = s.execute(id, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "a refusal changes nothing and makes no undo step");
    match &e {
        EngineError::BadParams { .. } => bad_params_msg(&e).to_owned(),
        EngineError::Failed { msg, .. } => msg.clone(),
        other => panic!("{id} {params}: {other}"),
    }
}

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

fn drawing() -> Drawing {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 8.5, "height": 11}));
    let shapes = [("A", 1.5), ("B", 3.5), ("C", 5.5), ("D", 7.5)].map(|(letter, x)| {
        let id = drop_shape(&mut s, "process", x, 8.0);
        run(&mut s, "shape.set_text", json!({"id": id, "text": letter}));
        id
    });
    let connectors = [(0, 1), (1, 2), (2, 3)]
        .map(|(from, to)| number(&run(&mut s, "connector.add", json!({"from": {"id": shapes[from]}, "to": {"id": shapes[to]}}))["id"]));
    Drawing { s, shapes, connectors }
}

/// The names of the pages, in the order of the tabs.
fn pages(s: &Session) -> Vec<String> {
    doc(s).numbered_pages().map(|p| p.name.to_string()).collect()
}

fn page_add(s: &mut Session, params: Json) -> u32 {
    number(&run(s, "page.add", params)["id"])
}

fn text(s: &Session, page: u32, id: u32) -> String {
    shown_text_view(doc(s), page, id).map(|view| view.chars).unwrap_or_default()
}

fn links(s: &mut Session, id: u32) -> Vec<Json> {
    run(s, "hyperlink.list", json!({"id": id}))["links"].as_array().unwrap().clone()
}

/// The entries `process.subprocesses` lists, and the whole answer.
fn answer(s: &mut Session, params: Json) -> Json {
    run(s, "process.subprocesses", params)
}

fn listed(answer: &Json) -> Vec<(u32, String, Json)> {
    answer["shapes"].as_array().unwrap().iter().map(|e| (number(&e["id"]), e["state"].as_str().unwrap().to_owned(), e["target"].clone())).collect()
}

fn create(s: &mut Session, id: u32) -> Json {
    run(s, "process.create_subprocess", json!({"id": id}))
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

fn next_undo(s: &Session) -> Option<&str> {
    s.history().unwrap().next_undo_label()
}

#[test]
fn spp_v1_create_new_makes_the_page_and_the_link_in_one_step() {
    let mut d = drawing();
    let b = d.shapes[1];
    let before = steps(&d.s);
    let made = create(&mut d.s, b);
    let flags = (made["replaced"].as_bool(), made["converted"].as_bool(), made["text_added"].as_bool());
    assert_eq!(flags, (Some(false), Some(false), Some(false)), "{made}");
    assert_eq!((made["name"].as_str(), made["page"].as_u64(), made["id"].as_u64()), (Some("B"), Some(1), Some(u64::from(b))), "{made}");
    let target = number(&made["target"]);
    assert_eq!(pages(&d.s), ["Page-1", "B"]);
    assert_eq!(doc(&d.s).page(target).unwrap().shapes.len(), 0, "the new page is empty");
    let setup = run(&mut d.s, "page.setup", json!({"page": target}));
    assert_eq!((setup["width"].as_f64(), setup["height"].as_f64()), (Some(8.5), Some(11.0)), "{setup}");
    let found = links(&mut d.s, b);
    assert_eq!((found.len(), found[0]["kind"].as_str(), found[0]["sub_address"].as_str()), (1, Some("page"), Some("B")), "{found:?}");
    assert_eq!(made["link"], found[0]["name"]);
    assert_eq!((steps(&d.s), next_undo(&d.s)), (before + 1, Some("New Sub-Process")));
    check_session(&d.s).unwrap();
    run(&mut d.s, "edit.undo", json!({}));
    assert_eq!(pages(&d.s), ["Page-1"]);
    assert!(links(&mut d.s, b).is_empty());
}

#[test]
fn spp_v2_the_name_comes_from_the_whole_text() {
    let whole = "x".repeat(42);
    let long = "x".repeat(300);
    let cut = "x".repeat(255);
    // A letter and the mark drawn over it are one character a person sees: it goes whole or not at all.
    let marked = format!("{}e\u{301}x", "x".repeat(254));
    let short = "x".repeat(254);
    for (shown, expected) in [
        ("Check\nthe order", "Check the order"),
        ("  Pick \t up ", "Pick up"),
        ("\n  \nSecond", "Second"),
        ("Line\u{2028}two", "Line two"),
        ("Para\u{2029}two", "Para two"),
        ("Pi\u{200b}ck", "Pick"),
        (whole.as_str(), whole.as_str()),
        (long.as_str(), cut.as_str()),
        (marked.as_str(), short.as_str()),
        ("page7", "Page-2"),
        ("", "Page-2"),
        ("pAGE-1", "pAGE-1-2"),
        ("Pick / pack", "Pick _ pack"),
    ] {
        let mut d = drawing();
        run(&mut d.s, "shape.set_text", json!({"id": d.shapes[1], "text": shown}));
        let made = create(&mut d.s, d.shapes[1]);
        assert_eq!(made["name"].as_str(), Some(expected), "{shown:?}: {made}");
        assert_eq!(pages(&d.s), ["Page-1".to_owned(), expected.to_owned()], "{shown:?}");
        if shown.contains(['/', '\n']) && !shown.contains("  ") {
            assert_eq!(text(&d.s, 1, d.shapes[1]), shown, "the shape keeps its slash and its lines");
        }
        assert_eq!(listed(&answer(&mut d.s, json!({}))).len(), 1, "{shown:?}: the link finds the page");
    }
}

#[test]
fn spp_v2_a_taken_name_is_numbered_and_cut_to_fit() {
    let name = "abcde".repeat(51);
    let mut d = drawing();
    let b = d.shapes[1];
    run(&mut d.s, "shape.set_text", json!({"id": b, "text": name}));
    let mut made = create(&mut d.s, b);
    assert_eq!(made["name"].as_str(), Some(name.as_str()), "{made}");
    for n in 2..=10 {
        made = create(&mut d.s, b);
        let kept = 255 - format!("-{n}").len();
        assert_eq!(made["name"].as_str(), Some(format!("{}-{n}", &name[..kept]).as_str()), "{made}");
    }
}

#[test]
fn spp_v2_a_long_name_comes_back_from_each_file() {
    let name = "abcde ".repeat(7);
    let mut d = drawing();
    let b = d.shapes[1];
    run(&mut d.s, "shape.set_text", json!({"id": b, "text": name}));
    let made = create(&mut d.s, b);
    assert_eq!(made["name"].as_str(), Some(name.trim_end()), "{made}");
    let dir = Dir::new();
    for file in ["long.vsdx", "long.diacraft", "long.odg"] {
        run(&mut d.s, "file.save_as", json!({"path": dir.path(file)}));
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": dir.path(file)}));
        let got = answer(&mut reopened, json!({}));
        assert_eq!((got["shapes"][0]["state"].as_str(), got["shapes"][0]["name"].as_str()), (Some("page"), Some(name.trim_end())), "{file}: {got}");
    }
}

#[test]
fn spp_r14_a_name_a_program_gives_is_used_or_refused() {
    let mut d = drawing();
    let b = d.shapes[1];
    page_add(&mut d.s, json!({"name": "Taken"}));
    for name in ["page7", "taken", ""] {
        refused(&mut d.s, "process.create_subprocess", json!({"id": b, "name": name}));
    }
    refused(&mut d.s, "process.create_subprocess", json!({"id": b, "name": "n".repeat(32)}));
    let made = run(&mut d.s, "process.create_subprocess", json!({"id": b, "name": "Ship it"}));
    assert_eq!(made["name"].as_str(), Some("Ship it"), "{made}");
    assert_eq!(links(&mut d.s, b)[0]["sub_address"].as_str(), Some("Ship it"));
}

#[test]
fn spp_v3_a_shape_that_shows_no_text_takes_the_name_of_its_page() {
    let mut d = drawing();
    let plain = drop_shape(&mut d.s, "process", 1.5, 5.0);
    let made = create(&mut d.s, plain);
    assert_eq!((made["name"].as_str(), made["text_added"].as_bool()), (Some("Page-2"), Some(true)), "{made}");
    assert_eq!(text(&d.s, 1, plain), "Page-2");
    let target = number(&made["target"]);
    run(&mut d.s, "page.rename", json!({"id": target, "name": "Pay"}));
    assert_eq!(text(&d.s, 1, plain), "Page-2", "the text is plain and no field");
    assert_eq!(links(&mut d.s, plain)[0]["sub_address"].as_str(), Some("Pay"), "the link follows the page");
    assert_eq!(listed(&answer(&mut d.s, json!({"page": 1}))), [(plain, "page".to_owned(), json!(target))]);
}

#[test]
fn spp_r15_a_shape_whose_text_is_locked_keeps_none() {
    let mut d = drawing();
    let plain = drop_shape(&mut d.s, "process", 1.5, 5.0);
    run(&mut d.s, "sheet.set_cell", json!({"id": plain, "cell": "LockTextEdit", "formula": "1"}));
    let made = create(&mut d.s, plain);
    assert_eq!((made["replaced"].as_bool(), made["text_added"].as_bool()), (Some(false), Some(false)), "{made}");
    assert_eq!(text(&d.s, 1, plain), "");
}

#[test]
fn spp_v4_a_second_create_new_makes_another_page_and_turns_the_link() {
    let mut d = drawing();
    let b = d.shapes[1];
    run(&mut d.s, "hyperlink.add", json!({"ids": [b], "links": [{"address": "https://example.com/"}]}));
    let web = links(&mut d.s, b)[0].clone();
    let first = create(&mut d.s, b);
    let old = number(&first["target"]);
    let kept = number(&run(&mut d.s, "shape.drop", json!({"master": "process", "page": old, "x": 2, "y": 5}))["id"]);
    let row = links(&mut d.s, b)[1]["name"].clone();
    let before = steps(&d.s);
    let second = create(&mut d.s, b);
    let got = (second["replaced"].as_bool(), second["name"].as_str(), second["link"].clone(), second["converted"].as_bool());
    assert_eq!(got, (Some(true), Some("B-2"), row, Some(false)), "{second}");
    let new = number(&second["target"]);
    assert_eq!(pages(&d.s), ["Page-1", "B", "B-2"]);
    assert_eq!(doc(&d.s).page(old).unwrap().shapes.iter().map(|shape| shape.id).collect::<Vec<_>>(), [kept], "the old page stays with what is on it");
    let found = links(&mut d.s, b);
    assert_eq!((found.len(), &found[0], found[1]["sub_address"].as_str()), (2, &web, Some("B-2")), "{found:?}");
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [(b, "page".to_owned(), json!(new))]);
    assert_eq!(steps(&d.s), before + 1);
    run(&mut d.s, "edit.undo", json!({}));
    assert_eq!(pages(&d.s), ["Page-1", "B"], "one Undo takes the whole step back");
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [(b, "page".to_owned(), json!(old))]);
    run(&mut d.s, "edit.undo", json!({}));
    run(&mut d.s, "edit.undo", json!({}));
    assert_eq!(pages(&d.s), ["Page-1"]);
    assert_eq!(links(&mut d.s, b), [web], "the web address alone");
}

#[test]
fn spp_r13_the_new_page_stands_last_with_the_overviews_size_and_background_and_no_layers() {
    let mut d = drawing();
    let back = page_add(&mut d.s, json!({"name": "Back", "background": true}));
    run(&mut d.s, "page.background", json!({"page": 1, "background": back}));
    page_add(&mut d.s, json!({"name": "Later"}));
    run(&mut d.s, "page.size", json!({"page": 1, "width": 8, "height": 10}));
    run(&mut d.s, "layer.add", json!({"page": 1, "name": "Kept"}));
    let layers = run(&mut d.s, "layer.list", json!({"page": 1}))["layers"].clone();
    let made = create(&mut d.s, d.shapes[1]);
    let target = number(&made["target"]);
    assert_eq!(pages(&d.s), ["Page-1", "Later", "B", "Back"]);
    assert_eq!(doc(&d.s).page(target).unwrap().back_page, Some(back));
    let setup = run(&mut d.s, "page.setup", json!({"page": target}));
    assert_eq!((setup["width"].as_f64(), setup["height"].as_f64()), (Some(8.0), Some(10.0)), "{setup}");
    assert_eq!(run(&mut d.s, "layer.list", json!({"page": target}))["layers"], json!([]));
    assert_eq!(run(&mut d.s, "layer.list", json!({"page": 1}))["layers"], layers, "the overview keeps its layers");
}

#[test]
fn spp_v31_the_page_of_create_new_is_set_up_as_a_scaled_overview_and_has_no_layers() {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11, "height": 8.5}));
    run(&mut s, "page.scale", json!({"paper": 1, "paper_unit": "in", "drawing": 10, "drawing_unit": "in"}));
    page_add(&mut s, json!({"name": "Page-2"}));
    page_add(&mut s, json!({"name": "Page-3"}));
    let back = page_add(&mut s, json!({"name": "Back", "background": true}));
    run(&mut s, "page.background", json!({"page": 1, "background": back}));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Alpha"}));
    run(&mut s, "layer.add", json!({"page": 1, "name": "Beta"}));
    let [p1, p2] = [("P1", 20.0), ("P2", 40.0)].map(|(name, x)| {
        let id = drop_shape(&mut s, "process", x, 40.0);
        run(&mut s, "shape.set_text", json!({"id": id, "text": name}));
        id
    });
    run(&mut s, "layer.assign", json!({"page": 1, "ids": [p1, p2], "layers": ["Alpha"]}));
    let layers = run(&mut s, "layer.list", json!({"page": 1}))["layers"].clone();
    let target = number(&create(&mut s, p1)["target"]);
    assert_eq!(pages(&s), ["Page-1", "Page-2", "Page-3", "P1", "Back"]);
    let overview = run(&mut s, "page.setup", json!({"page": 1}));
    let made = run(&mut s, "page.setup", json!({"page": target}));
    assert_eq!((made["width"].as_f64(), made["height"].as_f64()), (Some(11.0), Some(8.5)), "{made}");
    for held in ["drawing", "scale", "paper"] {
        assert_eq!(made[held], overview[held], "{held}");
    }
    assert_eq!(made["drawing"]["width"].as_f64(), Some(110.0), "1 in to 10 in: {made}");
    assert_eq!(doc(&s).page(target).unwrap().back_page, Some(back));
    assert_eq!(run(&mut s, "layer.list", json!({"page": target}))["layers"], json!([]));
    assert_eq!(run(&mut s, "layer.list", json!({"page": 1}))["layers"], layers, "the overview keeps its layers");
}

#[test]
fn spp_r12_a_shape_inside_a_group_stands_for_its_outermost_group() {
    let mut d = drawing();
    let [a, b, ..] = d.shapes;
    let group = number(&run(&mut d.s, "shape.group", json!({"ids": [a, b]}))["id"]);
    let made = create(&mut d.s, b);
    assert_eq!(made["id"].as_u64(), Some(u64::from(group)), "{made}");
    assert_eq!(links(&mut d.s, group).len(), 1);
    assert!(links(&mut d.s, b).is_empty());
}

#[test]
fn spp_v5_a_default_web_link_and_a_page_link_give_a_page_and_a_click_goes_to_the_web() {
    let mut d = drawing();
    let b = d.shapes[1];
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    run(&mut d.s, "hyperlink.add", json!({"ids": [b], "links": [{"address": "https://example.com/", "default": true}, {"sub_address": "Two"}]}));
    let got = answer(&mut d.s, json!({"page": 1}));
    assert_eq!(listed(&got), [(b, "page".to_owned(), json!(two))], "{got}");
    assert_eq!((got["shapes"][0]["name"].as_str(), got["shapes"][0]["kind"].clone()), (Some("Two"), Json::Null), "{got}");
    assert_eq!(got["shapes"][0]["link"].as_str(), links(&mut d.s, b)[1]["name"].as_str());
    assert_eq!(run(&mut d.s, "hyperlink.follow", json!({"id": b}))["kind"].as_str(), Some("web"));
}

#[test]
fn spp_v6_a_link_back_to_the_overview_is_not_listed_and_led_from_says_who_leads_here() {
    let mut d = drawing();
    let b = d.shapes[1];
    let made = create(&mut d.s, b);
    let target = number(&made["target"]);
    let x = number(&run(&mut d.s, "shape.drop", json!({"master": "process", "page": target, "x": 2, "y": 5}))["id"]);
    run(&mut d.s, "hyperlink.add", json!({"page": target, "ids": [x], "links": [{"sub_address": "Page-1"}]}));
    let top = answer(&mut d.s, json!({"page": 1}));
    assert_eq!(listed(&top), [(b, "page".to_owned(), json!(target))], "{top}");
    assert!(top.get("led_from").is_none(), "not asked: {top}");
    let below = answer(&mut d.s, json!({"page": target, "led_from": true}));
    assert_eq!(listed(&below), [], "{below}");
    assert_eq!(below["led_from"], json!([{"page": 1, "id": b}]), "{below}");
    assert_eq!(below["more"], false);
}

/// The rows added and the rows written anew that an answer of `process.link_subprocess` counts.
fn counts(answer: &Json) -> (Option<u64>, Option<u64>) {
    (answer["added"].as_u64(), answer["replaced"].as_u64())
}

#[test]
fn spp_v7_a_second_link_replaces_the_link_and_every_other_row_stays() {
    let mut d = drawing();
    let b = d.shapes[1];
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    let three = page_add(&mut d.s, json!({"name": "Three"}));
    run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": two}));
    run(&mut d.s, "hyperlink.add", json!({"ids": [b], "links": [{"address": "https://example.com/"}]}));
    let held = links(&mut d.s, b);
    let before = steps(&d.s);
    let moved = run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": three}));
    assert_eq!((counts(&moved), moved["ids"].clone()), ((Some(0), Some(1)), json!([b])), "{moved}");
    assert_eq!((moved["target"].as_u64(), moved["name"].as_str()), (Some(u64::from(three)), Some("Three")), "{moved}");
    assert_eq!(next_undo(&d.s), Some("Link to Sub-Process"));
    let again = run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": three}));
    assert_eq!((counts(&again), again["ids"].clone(), again["skipped"].clone()), ((Some(0), Some(0)), json!([]), json!([])), "{again}");
    assert_eq!(steps(&d.s), before + 1, "one step for the two calls");
    let now = links(&mut d.s, b);
    assert_eq!((now.len(), now[0]["name"].clone(), now[0]["sub_address"].as_str()), (2, held[0]["name"].clone(), Some("Three")), "{now:?}");
    assert_eq!(now[1], held[1], "the web address is as it was");
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [(b, "page".to_owned(), json!(three))]);
    run(&mut d.s, "edit.undo", json!({}));
    assert_eq!(links(&mut d.s, b), held, "one Undo gives back the row to Two");
    assert_eq!(pages(&d.s), ["Page-1", "Two", "Three"]);
}

#[test]
fn spp_r22_a_replaced_row_keeps_its_name_its_place_and_its_default() {
    let mut d = drawing();
    let b = d.shapes[1];
    page_add(&mut d.s, json!({"name": "Two"}));
    let three = page_add(&mut d.s, json!({"name": "Three"}));
    let added = json!([{"address": "https://example.com/"}, {"sub_address": "Two", "description": "Next", "default": true}]);
    run(&mut d.s, "hyperlink.add", json!({"ids": [b], "links": added}));
    let held = links(&mut d.s, b);
    let got = run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": three}));
    assert_eq!(counts(&got), (Some(0), Some(1)), "{got}");
    let now = links(&mut d.s, b);
    assert_eq!(now.len(), 2, "{now:?}");
    assert_eq!(now[0], held[0], "the web row, which stands first, is as it was");
    let row = &now[1];
    assert_eq!(
        (row["name"].clone(), row["sub_address"].as_str(), row["default"].as_bool()),
        (held[1]["name"].clone(), Some("Three"), Some(true)),
        "{row}"
    );
    assert_eq!((row["address"].as_str(), row["description"].as_str()), (Some(""), Some("")), "{row}");
}

#[test]
fn spp_r22_the_own_page_as_the_choice_replaces_the_link_and_the_same_choice_changes_nothing() {
    let mut d = drawing();
    let b = d.shapes[1];
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": two}));
    let own = run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": 1}));
    assert_eq!((counts(&own), own["converted"].clone()), ((Some(0), Some(1)), json!([])), "{own}");
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [], "the shape has no sub-process page");
    let found = links(&mut d.s, b);
    assert_eq!((found.len(), found[0]["sub_address"].as_str()), (1, Some("Page-1")), "{found:?}");
    let before = snapshot(&d.s);
    let again = run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": 1}));
    assert_eq!(counts(&again), (Some(0), Some(0)), "{again}");
    // The call is in the journal, as every call that succeeds is; nothing else moves.
    assert_eq!(Snapshot { journal: before.journal.clone(), ..snapshot(&d.s) }, before);
}

#[test]
fn spp_r52_rows_added_and_rows_replaced_are_counted_apart() {
    let mut d = drawing();
    let [a, _, c, _] = d.shapes;
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    let three = page_add(&mut d.s, json!({"name": "Three"}));
    run(&mut d.s, "process.link_subprocess", json!({"ids": [a], "to": two}));
    let got = run(&mut d.s, "process.link_subprocess", json!({"ids": [c, a], "to": three}));
    assert_eq!((counts(&got), got["ids"].clone()), ((Some(1), Some(1)), json!([c, a])), "{got}");
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [(a, "page".to_owned(), json!(three)), (c, "page".to_owned(), json!(three))]);
}

#[test]
fn spp_v8_connectors_are_passed_over_and_counted() {
    let mut d = drawing();
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    let (a, c, c1) = (d.shapes[0], d.shapes[2], d.connectors[0]);
    let got = run(&mut d.s, "process.link_subprocess", json!({"ids": [a, c1, c], "to": two}));
    assert_eq!((got["added"].as_u64(), got["ids"].clone(), got["converted"].clone()), (Some(2), json!([a, c]), json!([])), "{got}");
    let skipped = got["skipped"].as_array().unwrap();
    assert_eq!((skipped.len(), number(&skipped[0]["id"])), (1, c1), "{got}");
    assert!(skipped[0]["why"].as_str().is_some_and(|why| !why.is_empty()), "{got}");
    assert!(links(&mut d.s, c1).is_empty());
}

#[test]
fn spp_r19_a_shape_on_a_locked_layer_is_passed_over() {
    let mut d = drawing();
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    let [a, b, ..] = d.shapes;
    run(&mut d.s, "layer.add", json!({"page": 1, "name": "Fixed"}));
    run(&mut d.s, "layer.assign", json!({"page": 1, "ids": [b], "layers": ["Fixed"]}));
    run(&mut d.s, "layer.set", json!({"page": 1, "layer": "Fixed", "lock": true}));
    let got = run(&mut d.s, "process.link_subprocess", json!({"ids": [a, b], "to": two}));
    assert_eq!((got["added"].as_u64(), got["ids"].clone()), (Some(1), json!([a])), "{got}");
    assert_eq!(number(&got["skipped"][0]["id"]), b, "{got}");
    let all = refused(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": two}));
    assert!(all.contains("Fixed"), "the words of a locked layer: {all}");
    let one = refused(&mut d.s, "process.create_subprocess", json!({"id": b}));
    assert!(one.contains("Fixed"), "{one}");
    // The button stays live: the lock is told when the command runs.
    let asked = answer(&mut d.s, json!({"ids": [b]}));
    assert_eq!(asked["can"], json!({"create": null, "link": null, "move": "Select two or more shapes, or a container."}), "{asked}");
}

#[test]
fn spp_r21_the_own_page_may_be_chosen_and_a_background_page_may_not() {
    let mut d = drawing();
    let b = d.shapes[1];
    let back = page_add(&mut d.s, json!({"name": "Back", "background": true}));
    assert_eq!(refused(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": back})), "A background page cannot be a sub-process page.");
    let own = run(&mut d.s, "process.link_subprocess", json!({"ids": [b], "to": 1}));
    assert_eq!((own["added"].as_u64(), own["converted"].clone()), (Some(1), json!([])), "{own}");
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [], "a link to the own page gives no marker");
}

#[test]
fn spp_r51_refusals_say_what_is_wrong_in_the_words_of_the_spec() {
    let mut d = drawing();
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    let back = page_add(&mut d.s, json!({"name": "Back", "background": true}));
    let (b, c1) = (d.shapes[1], d.connectors[0]);
    let c2 = d.connectors[1];
    let on_back = number(&run(&mut d.s, "shape.drop", json!({"master": "process", "page": back, "x": 2, "y": 2}))["id"]);
    let line = "A connector or a line has no sub-process page. Select a shape.";
    for (id, params, words) in [
        ("process.create_subprocess", json!({"id": c1}), line),
        ("process.link_subprocess", json!({"ids": [c1, c2], "to": two}), line),
        ("process.link_subprocess", json!({"ids": [], "to": two}), "Select a shape first."),
        ("process.create_subprocess", json!({"id": on_back, "page": back}), "A background page has no sub-process pages."),
        ("process.link_subprocess", json!({"ids": [on_back], "to": two, "page": back}), "A background page has no sub-process pages."),
    ] {
        assert_eq!(refused(&mut d.s, id, params.clone()), words, "{id} {params}");
    }
    let got = answer(&mut d.s, json!({"ids": [b, d.shapes[2]]}));
    assert_eq!(got["can"]["create"].as_str(), Some("Create New works on one shape. Select one."), "{got}");
    assert_eq!(got["can"]["link"], Json::Null, "{got}");
    let empty = answer(&mut d.s, json!({"ids": []}));
    assert_eq!((empty["can"]["create"].as_str(), empty["can"]["link"].as_str()), (Some("Select a shape first."), Some("Select a shape first.")));
    let lines = answer(&mut d.s, json!({"ids": [c1]}));
    assert_eq!((lines["can"]["create"].as_str(), lines["can"]["link"].as_str()), (Some(line), Some(line)), "{lines}");
    assert!(answer(&mut d.s, json!({})).get("can").is_none());
}

#[test]
fn spp_v22_a_deleted_page_leaves_the_link_missing_and_undo_brings_it_back() {
    let mut d = drawing();
    let b = d.shapes[1];
    let target = number(&create(&mut d.s, b)["target"]);
    run(&mut d.s, "page.delete", json!({"id": target}));
    assert_eq!(links(&mut d.s, b)[0]["kind"].as_str(), Some("missing"));
    let got = answer(&mut d.s, json!({}));
    assert_eq!(listed(&got), [(b, "missing".to_owned(), Json::Null)], "{got}");
    assert_eq!(got["shapes"][0]["name"].as_str(), Some("B"), "{got}");
    run(&mut d.s, "edit.undo", json!({}));
    assert_eq!(listed(&answer(&mut d.s, json!({}))), [(b, "page".to_owned(), json!(target))]);
}

#[test]
fn spp_v23_a_duplicate_leads_to_the_same_page_and_deleting_both_keeps_it() {
    let mut d = drawing();
    let b = d.shapes[1];
    let target = number(&create(&mut d.s, b)["target"]);
    let copy = number(&run(&mut d.s, "shape.duplicate", json!({"ids": [b]}))["ids"][0]);
    let got = answer(&mut d.s, json!({"page": target, "led_from": true}));
    assert_eq!(got["led_from"], json!([{"page": 1, "id": b}, {"page": 1, "id": copy}]), "{got}");
    run(&mut d.s, "shape.delete", json!({"ids": [b, copy]}));
    assert_eq!(pages(&d.s), ["Page-1", "B"]);
}

#[test]
fn spp_v26_the_answer_is_the_same_after_a_save_and_an_open() {
    let mut d = drawing();
    let [a, b, ..] = d.shapes;
    create(&mut d.s, b);
    let two = page_add(&mut d.s, json!({"name": "Two"}));
    run(&mut d.s, "process.link_subprocess", json!({"ids": [a], "to": two}));
    let held = answer(&mut d.s, json!({}));
    let shapes = |answer: &Json| -> Vec<(Json, Json, Json, Json)> {
        answer["shapes"].as_array().unwrap().iter().map(|e| (e["id"].clone(), e["state"].clone(), e["name"].clone(), e["kind"].clone())).collect()
    };
    let dir = Dir::new();
    for name in ["sub.vsdx", "sub.diacraft", "sub.odg"] {
        run(&mut d.s, "file.save_as", json!({"path": dir.path(name)}));
        let mut reopened = Session::isolated();
        run(&mut reopened, "file.open", json!({"path": dir.path(name)}));
        let got = answer(&mut reopened, json!({}));
        assert_eq!(shapes(&got), shapes(&held), "{name}: {got}");
    }
}

/// The value of a cell as a number, a truth value or text reads.
fn cell(s: &mut Session, page: u32, id: u32, name: &str) -> Json {
    run(s, "sheet.cell", json!({"id": id, "page": page, "cell": name}))["value"].clone()
}

fn truth(value: &Json) -> bool {
    value.as_bool().unwrap_or_else(|| value.as_f64().is_some_and(|n| n != 0.0) || value.as_str() == Some("TRUE"))
}

fn is_task(s: &mut Session, id: u32) -> bool {
    cell(s, 1, id, "Prop.BpmnActivityType").as_str() == Some("Task") && !truth(&cell(s, 1, id, "Prop.BpmnIsCollapsed"))
}

fn is_collapsed_sub_process(s: &mut Session, id: u32) -> bool {
    cell(s, 1, id, "Prop.BpmnActivityType").as_str() == Some("Sub-Process") && truth(&cell(s, 1, id, "Prop.BpmnIsCollapsed"))
}

#[test]
fn spp_v20_create_new_turns_a_task_in_a_pool_into_a_collapsed_sub_process() {
    let mut s = blank_session();
    drop_shape(&mut s, "bpmn.pool", 5.0, 4.0);
    let task = drop_shape(&mut s, "bpmn.task", 5.0, 4.0);
    run(&mut s, "shape.set_text", json!({"id": task, "text": "Pay"}));
    let before = steps(&s);
    let made = create(&mut s, task);
    assert_eq!((made["converted"].as_bool(), made["name"].as_str()), (Some(true), Some("Pay")), "{made}");
    assert!(is_collapsed_sub_process(&mut s, task));
    assert_eq!(doc(&s).page(number(&made["target"])).unwrap().shapes.len(), 0, "no pool on the new page");
    assert_eq!(steps(&s), before + 1);
    assert_eq!(answer(&mut s, json!({}))["shapes"][0]["kind"].as_str(), Some("embedded"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(pages(&s), ["Page-1"]);
    assert!(is_task(&mut s, task));
    assert!(links(&mut s, task).is_empty());
}

#[test]
fn spp_v29_link_to_existing_turns_the_tasks_it_gives_a_page() {
    let mut s = blank_session();
    let [t1, t2, t3, t4] = [2.0, 4.0, 6.0, 8.0].map(|x| drop_shape(&mut s, "bpmn.task", x, 6.0));
    let gateway = drop_shape(&mut s, "bpmn.gateway", 5.0, 3.0);
    let two = page_add(&mut s, json!({"name": "Two"}));
    run(&mut s, "sheet.set_cell", json!({"id": t3, "cell": "LockCustProp", "formula": "1"}));
    run(&mut s, "hyperlink.add", json!({"ids": [t4], "links": [{"sub_address": "Two"}]}));
    let ids = json!([t1, t2, t3, t4, gateway]);
    let before = steps(&s);
    let got = run(&mut s, "process.link_subprocess", json!({"ids": ids, "to": two}));
    assert_eq!((counts(&got), got["converted"].clone()), ((Some(4), Some(0)), json!([t1, t2])), "{got}");
    for id in [t1, t2] {
        assert!(is_collapsed_sub_process(&mut s, id), "shape {id}");
    }
    for id in [t3, t4] {
        assert!(is_task(&mut s, id), "shape {id}");
    }
    assert_eq!(listed(&answer(&mut s, json!({}))).len(), 5, "all five lead to a page");
    let again = run(&mut s, "process.link_subprocess", json!({"ids": ids, "to": two}));
    assert_eq!((again["added"].as_u64(), again["converted"].clone()), (Some(0), json!([])), "{again}");
    assert_eq!(steps(&s), before + 1);
    run(&mut s, "edit.undo", json!({}));
    assert!(is_task(&mut s, t1) && is_task(&mut s, t2));
    assert!(links(&mut s, t1).is_empty() && links(&mut s, gateway).is_empty());
    assert_eq!(links(&mut s, t4).len(), 1, "the link that was there stays");
}

#[test]
fn spp_r39_a_task_whose_link_is_replaced_is_turned() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    page_add(&mut s, json!({"name": "Two"}));
    let three = page_add(&mut s, json!({"name": "Three"}));
    run(&mut s, "hyperlink.add", json!({"ids": [task], "links": [{"sub_address": "Two"}]}));
    assert!(is_task(&mut s, task), "a link from the Hyperlinks dialog turns nothing");
    let got = run(&mut s, "process.link_subprocess", json!({"ids": [task], "to": three}));
    assert_eq!((counts(&got), got["converted"].clone()), ((Some(0), Some(1)), json!([task])), "{got}");
    assert!(is_collapsed_sub_process(&mut s, task));
}

#[test]
fn spp_e11_a_converted_task_keeps_its_task_type_and_a_guarded_row_stops_the_turn() {
    let mut s = blank_session();
    let user = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    let guarded = drop_shape(&mut s, "bpmn.task", 6.0, 6.0);
    run(&mut s, "sheet.set_cell", json!({"id": user, "cell": "Prop.BpmnTaskType", "formula": "\"User\""}));
    run(&mut s, "sheet.set_cell", json!({"id": guarded, "cell": "Prop.BpmnIsCollapsed", "formula": "GUARD(FALSE)"}));
    let made = create(&mut s, user);
    assert_eq!(made["converted"].as_bool(), Some(true), "{made}");
    assert_eq!(cell(&mut s, 1, user, "Prop.BpmnTaskType").as_str(), Some("User"));
    let left = create(&mut s, guarded);
    assert_eq!((left["replaced"].as_bool(), left["converted"].as_bool()), (Some(false), Some(false)), "{left}");
    assert!(is_task(&mut s, guarded));
}

#[test]
fn spp_r55_a_link_to_its_own_page_or_to_a_page_that_is_gone_does_no_harm() {
    let mut d = drawing();
    let [a, b, c, _] = d.shapes;
    run(&mut d.s, "hyperlink.add", json!({"ids": [a], "links": [{"sub_address": "Page-1"}]}));
    run(&mut d.s, "hyperlink.add", json!({"ids": [b], "links": [{"sub_address": "Nowhere"}]}));
    run(&mut d.s, "hyperlink.add", json!({"ids": [c], "links": [{"address": "plans/other.vsdx"}]}));
    let got = answer(&mut d.s, json!({"led_from": true}));
    assert_eq!(listed(&got), [(b, "missing".to_owned(), Json::Null), (c, "document".to_owned(), Json::Null)], "{got}");
    assert_eq!(got["led_from"], json!([]), "{got}");
    // A second sub-process page is made for a shape whose link names a page that is not there.
    let made = create(&mut d.s, b);
    assert_eq!(made["replaced"].as_bool(), Some(false), "{made}");
}
