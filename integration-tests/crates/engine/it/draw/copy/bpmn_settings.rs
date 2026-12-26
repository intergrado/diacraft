//! A cut or copied step keeps the settings of other programs: into the same drawing and into another, with the copy
//! that a web page reads holding none of them, and from a hostile clipboard without a fault.

use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::xml::{parse, write_element};
use diacraft_container::zip::Archive;
use diacraft_doc::{Cell, CellAddr, Document, RawElement, RawNode, RowKey, SectionKey, Sheet, Value};
use diacraft_engine::{ClipboardOffer, Session, native_fragment};
use diacraft_sheetxml::passthrough::{raw_element, to_tree};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run};

const ROW: &str = "bpmn_settings";

/// What a setting of the tests says that nobody else may read.
const SECRET: &str = "s3cret";

/// The page of [`blank_session`] and of an opened BPMN file.
const PAGE: u32 = 1;

const NOTE_ONE: &str = "The settings of another program on 1 shape did not come along.";

/// A file of two tasks, `T` with a setting that holds [`SECRET`] and `U` with an attribute, and with settings on the whole drawing and on its page.
const FILE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL" xmlns:bpmndi="http://www.omg.org/spec/BPMN/20100524/DI" xmlns:dc="http://www.omg.org/spec/DD/20100524/DC" xmlns:di="http://www.omg.org/spec/DD/20100524/DI" xmlns:acme="urn:example:acme" id="Defs" targetNamespace="http://example.com/pay" acme:platform="Engine 8">
  <bpmn:process id="Proc" acme:history="30">
    <bpmn:task id="T" name="Pay"><bpmn:extensionElements><acme:input name="token">s3cret</acme:input></bpmn:extensionElements></bpmn:task>
    <bpmn:task id="U" name="Ship" acme:topic="ship"/>
  </bpmn:process>
  <bpmndi:BPMNDiagram id="Dia">
    <bpmndi:BPMNPlane id="Pla" bpmnElement="Proc">
      <bpmndi:BPMNShape id="T_1" bpmnElement="T"><dc:Bounds x="100" y="100" width="100" height="80"/></bpmndi:BPMNShape>
      <bpmndi:BPMNShape id="U_1" bpmnElement="U"><dc:Bounds x="300" y="100" width="100" height="80"/></bpmndi:BPMNShape>
    </bpmndi:BPMNPlane>
  </bpmndi:BPMNDiagram>
</bpmn:definitions>
"#;

/// The drawing of [`FILE`], and the numbers of its tasks `T` and `U`.
fn opened() -> (Session, u32, u32) {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.write("m.bpmn", FILE.as_bytes())}));
    let [t, u] = ["T", "U"].map(|wanted| {
        let shapes = &doc(&s).page(PAGE).unwrap().shapes;
        let is_it = |sheet: &Sheet| value_of(sheet, "Property", "BpmnId").as_deref() == Some(wanted);
        shapes.iter().find(|shape| is_it(&shape.sheet)).unwrap_or_else(|| panic!("no {wanted}")).id
    });
    (s, t, u)
}

fn value_of(sheet: &Sheet, section: &str, row: &str) -> Option<String> {
    let section = sheet.section(&SectionKey::new(section, None))?;
    Some(section.row(&RowKey::name(row))?.cells.get("Value")?.value.as_ref()?.text().to_owned())
}

/// The sheet of the shape `id`, a member of a group too.
fn sheet_of(doc: &Document, id: u32) -> &Sheet {
    let shapes = &doc.page(PAGE).unwrap().shapes;
    &shapes.walk().find(|(shape, _)| shape.id == id).unwrap_or_else(|| panic!("no shape {id}")).0.sheet
}

/// What the row of the shape `id` says of an entry.
fn key(doc: &Document, id: u32) -> Option<String> {
    value_of(sheet_of(doc, id), "User", ROW)
}

/// The key and the text of each entry of `doc`, in their order.
fn entries(doc: &Document) -> Vec<(String, String)> {
    let held = doc.diacraft_child_as_given(ROW).into_iter().flat_map(|element| element.children.iter());
    let entries = held.filter_map(|node| if let RawNode::Element(entry) = node { Some(entry) } else { None });
    entries.map(|entry| (entry.attrs.get("key").unwrap_or_default().to_owned(), text_of(entry))).collect()
}

fn keys(doc: &Document) -> Vec<String> {
    entries(doc).into_iter().map(|(key, _)| key).collect()
}

fn text_of(el: &RawElement) -> String {
    let mut out = Vec::new();
    write_element(&mut out, &to_tree(el)).unwrap();
    String::from_utf8(out).unwrap()
}

/// An entry under `key` whose setting on the element is an attribute `acme:topic` of `topic`, followed by what `more` says.
fn entry(key: &str, topic: &str, more: &str) -> String {
    format!(
        r#"<entry xmlns="urn:app.diacraft:extension" key="{key}"><part of="element"><attributes xmlns:acme="urn:example:acme" acme:topic="{topic}"/></part>{more}</entry>"#
    )
}

/// The children of a `bpmn_settings` element that holds `inside`.
fn settings_nodes(inside: &str) -> Vec<RawNode> {
    let data = format!(r#"<dc:Data xmlns:dc="urn:app.diacraft:extension" dc:version="1"><dc:bpmn_settings>{inside}</dc:bpmn_settings></dc:Data>"#);
    let data = raw_element(&parse(data.as_bytes()).unwrap());
    let Some(RawNode::Element(settings)) = data.children.into_iter().next() else { panic!("no element") };
    settings.children
}

/// Makes the entries `inside` what the drawing of `s` holds, in a step of its own.
fn hold(s: &mut Session, inside: &str) {
    let nodes = settings_nodes(inside);
    s.edit("test: entries", |doc| {
        assert!(doc.set_diacraft_child_as_given(ROW, Some(nodes)));
        Ok(())
    })
    .unwrap();
}

/// Puts the row that names `key` on `sheet`.
fn put(sheet: &mut Arc<Sheet>, key: &str) {
    let addr = CellAddr::in_row("User", None, RowKey::name(ROW), "Value");
    Arc::make_mut(sheet).set_cell(&addr, Cell::constant(Value::from_text(key)).with_unit("STR")).unwrap();
}

/// Gives the shape `id`, which is directly on the page, the row that names `key`, in a step of its own.
fn name(s: &mut Session, id: u32, key: &str) {
    s.edit("test: a row", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        put(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet, key);
        Ok(())
    })
    .unwrap();
}

/// The bytes of a copy of `ids`.
fn copy(from: &mut Session, ids: &[u32]) -> Vec<u8> {
    run(from, "edit.copy", json!({"ids": ids}));
    from.clipboard_fragment().unwrap().unwrap().fragment
}

/// Puts `bytes` on the clipboard of `to` and pastes them. → the answer.
fn paste(to: &mut Session, bytes: &[u8]) -> Json {
    to.receive_clipboard(ClipboardOffer::Shapes(bytes)).unwrap();
    run(to, "edit.paste", json!({}))
}

/// `bytes` changed by `edit`.
fn changed(bytes: &[u8], edit: impl FnOnce(&mut native_fragment::Fragment)) -> Vec<u8> {
    let mut fragment = native_fragment::decode(bytes, &native_fragment::limits()).unwrap();
    edit(&mut fragment);
    native_fragment::encode(&fragment).unwrap()
}

fn decoded(bytes: &[u8]) -> native_fragment::Fragment {
    native_fragment::decode(bytes, &native_fragment::limits()).unwrap()
}

/// The fragment with the entries `inside` in place of its own, and the rows of its top shapes naming `keys` in their order.
fn with_entries(bytes: &[u8], inside: &str, keys: &[&str]) -> Vec<u8> {
    let nodes = settings_nodes(inside);
    changed(bytes, |fragment| {
        assert!(fragment.document.set_diacraft_child_as_given(ROW, Some(nodes)));
        let page = Arc::make_mut(fragment.document.pages.get_mut(0).unwrap());
        for (at, key) in keys.iter().enumerate() {
            put(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet, key);
        }
    })
}

fn ids(answer: &Json) -> Vec<u32> {
    answer["ids"].as_array().unwrap_or_else(|| panic!("{answer}")).iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect()
}

fn notes(answer: &Json) -> Vec<String> {
    answer["notes"].as_array().map(|notes| notes.iter().map(|note| note.as_str().unwrap().to_owned()).collect()).unwrap_or_default()
}

/// Whether `bytes`, or the unpacked package of the fragment in them, holds `text`.
fn holds(bytes: &[u8], text: &str) -> bool {
    let has = |data: &[u8]| data.windows(text.len()).any(|window| window == text.as_bytes());
    let meta = usize::try_from(u32::from_le_bytes(bytes[12..16].try_into().unwrap())).unwrap();
    let mut archive = Archive::read(&bytes[native_fragment::HEADER_BYTES + meta..], &diacraft_container::Limits::default()).unwrap();
    let count = archive.entries().len();
    has(bytes) || (0..count).any(|at| has(&archive.inflate(at, &mut Work::default()).unwrap()))
}

#[test]
fn bpmnkeep_v4_a_copy_pasted_twice_into_a_new_drawing_has_one_entry_and_its_key_on_both() {
    let (mut from, t, _) = opened();
    let key_of_t = key(doc(&from), t).unwrap();
    let of_t = entries(doc(&from)).into_iter().find(|(key, _)| *key == key_of_t).unwrap();
    assert!(entries(doc(&from)).len() > 2, "the drawing holds settings of its page and itself too");
    let bytes = copy(&mut from, &[t]);
    assert_eq!(
        entries(&decoded(&bytes).document),
        std::slice::from_ref(&of_t),
        "the fragment holds that one entry and none of the page's or the drawing's"
    );
    let mut to = blank_session();
    let first = paste(&mut to, &bytes);
    let second = paste(&mut to, &bytes);
    assert_eq!((notes(&first), notes(&second)), (Vec::new(), Vec::new()));
    assert_eq!(entries(doc(&to)), [of_t]);
    for id in [ids(&first)[0], ids(&second)[0]] {
        assert_eq!(key(doc(&to), id), Some(key_of_t.clone()));
    }
    check_session(&to).unwrap();
}

#[test]
fn bpmnkeep_v4_a_paste_where_the_key_has_other_content_gets_a_key_of_its_own() {
    let (mut from, t, _) = opened();
    let key_of_t = key(doc(&from), t).unwrap();
    let bytes = copy(&mut from, &[t]);
    let mut to = blank_session();
    let there = ids(&paste(&mut to, &bytes))[0];
    hold(&mut to, &entry(&key_of_t, "other", ""));
    let pasted = paste(&mut to, &bytes);
    let new = ids(&pasted)[0];
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(key(doc(&to), new), Some(format!("{key_of_t}-2")));
    assert_eq!(key(doc(&to), there), Some(key_of_t.clone()), "the shape that was there keeps its settings");
    let held = entries(doc(&to));
    assert_eq!(keys(doc(&to)), [key_of_t.clone(), format!("{key_of_t}-2")]);
    assert!(held[0].1.contains("other") && !held[0].1.contains(SECRET), "{held:?}");
    assert!(held[1].1.contains(SECRET), "{held:?}");
    let third = paste(&mut to, &bytes);
    assert_eq!(key(doc(&to), ids(&third)[0]), Some(format!("{key_of_t}-2")), "the same content is not added again");
    assert_eq!(entries(doc(&to)).len(), 2);
    check_session(&to).unwrap();
}

#[test]
fn a_cut_and_a_paste_in_one_drawing_keep_the_settings_and_add_no_entry() {
    let (mut s, t, _) = opened();
    let (held, key_of_t) = (entries(doc(&s)), key(doc(&s), t));
    run(&mut s, "edit.cut", json!({"ids": [t]}));
    let pasted = run(&mut s, "edit.paste", json!({}));
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(key(doc(&s), ids(&pasted)[0]), key_of_t);
    assert_eq!(entries(doc(&s)), held);
    check_session(&s).unwrap();
}

#[test]
fn bpmnkeep_v4_a_duplicate_has_the_key_of_its_original_and_no_entry_is_added() {
    let (mut s, t, _) = opened();
    let held = entries(doc(&s));
    let duplicate = run(&mut s, "shape.duplicate", json!({"ids": [t]}));
    assert_eq!(key(doc(&s), ids(&duplicate)[0]), key(doc(&s), t));
    assert_eq!(entries(doc(&s)), held);
}

#[test]
fn a_group_of_two_tasks_takes_the_entries_of_both_to_another_drawing() {
    let (mut from, t, u) = opened();
    let (key_of_t, key_of_u) = (key(doc(&from), t).unwrap(), key(doc(&from), u).unwrap());
    let group = u32::try_from(run(&mut from, "shape.group", json!({"ids": [t, u]}))["id"].as_u64().unwrap()).unwrap();
    let bytes = copy(&mut from, &[group]);
    let mut to = blank_session();
    let pasted = paste(&mut to, &bytes);
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    let mut held = keys(doc(&to));
    held.sort();
    let mut wanted = vec![key_of_t.clone(), key_of_u.clone()];
    wanted.sort();
    assert_eq!(held, wanted);
    let members = doc(&to).page(PAGE).unwrap().shapes.iter().next().unwrap().children.iter().map(|member| member.id).collect::<Vec<_>>();
    let rows: Vec<_> = members.iter().filter_map(|id| key(doc(&to), *id)).collect();
    assert_eq!(rows.len(), 2, "{rows:?}");
    check_session(&to).unwrap();
}

#[test]
fn a_pool_takes_the_entries_of_its_members_and_its_own() {
    let mut s = blank_session();
    let pool = drop_shape(&mut s, "bpmn.pool", 5.0, 5.0);
    let task = drop_shape(&mut s, "bpmn.task", 5.0, 5.0);
    hold(&mut s, &(entry("p", "pool", "") + &entry("t", "task", "")));
    name(&mut s, pool, "p");
    name(&mut s, task, "t");
    let bytes = copy(&mut s, &[pool]);
    assert_eq!(keys(&decoded(&bytes).document), ["p", "t"]);
    let mut to = blank_session();
    let pasted = paste(&mut to, &bytes);
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(keys(doc(&to)), ["p", "t"]);
}

#[test]
fn a_paste_into_a_master_s_window_takes_no_settings_and_says_nothing() {
    let mut s = blank_session();
    let task = drop_shape(&mut s, "bpmn.task", 3.0, 4.0);
    hold(&mut s, &entry("t", "task", ""));
    name(&mut s, task, "t");
    let master = doc(&s).page(PAGE).unwrap().shapes.iter().find(|shape| shape.id == task).unwrap().master.unwrap();
    let before = entries(doc(&s));
    run(&mut s, "edit.copy", json!({"ids": [task]}));
    run(&mut s, "master.edit", json!({"master": master}));
    let pasted = run(&mut s, "edit.paste", json!({}));
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(entries(doc(&s)), Vec::<(String, String)>::new(), "a master's window takes no entry");
    run(&mut s, "master.close", json!({"update": false}));
    assert_eq!(entries(doc(&s)), before);
}

/// The copy that the browser's custom format map holds has no element, no key and no secret, and a paste from it takes the row away and says so. The same copy from the system's own
/// clipboard has its settings.
#[test]
fn bpmnkeep_v20_the_copy_that_a_web_page_reads_holds_no_entry_no_key_and_no_secret() {
    let (mut from, t, _) = opened();
    let key_of_t = key(doc(&from), t).unwrap();
    let bytes = copy(&mut from, &[t]);
    assert!(holds(&bytes, SECRET) && holds(&bytes, &key_of_t), "the search finds what is there");
    let web = native_fragment::for_web_page(&bytes).unwrap();
    for text in [SECRET, key_of_t.as_str(), "urn:example:acme"] {
        assert!(!holds(&web, text), "{text}");
    }
    let safe = decoded(&web);
    assert!(safe.document.diacraft.is_none(), "no element");
    assert_eq!(safe.source, None);
    let mut to = blank_session();
    let pasted = paste(&mut to, &web);
    assert_eq!(notes(&pasted), [NOTE_ONE]);
    let new = ids(&pasted)[0];
    assert_eq!(key(doc(&to), new), None, "the row goes");
    assert!(entries(doc(&to)).is_empty());
    let mut own = blank_session();
    let pasted = paste(&mut own, &bytes);
    assert_eq!(notes(&pasted), Vec::<String>::new());
    assert_eq!(key(doc(&own), ids(&pasted)[0]), Some(key_of_t));
}

#[test]
fn the_web_page_copy_of_a_master_holds_no_key_either() {
    let mut from = blank_session();
    let task = drop_shape(&mut from, "bpmn.task", 3.0, 4.0);
    let bytes = copy(&mut from, &[task]);
    let with_a_master_row = changed(&bytes, |fragment| {
        let master = Arc::make_mut(fragment.document.masters.get_mut(0).unwrap());
        put(&mut Arc::make_mut(master.shapes.get_mut(0).unwrap()).sheet, "feedfacecafebeef");
    });
    assert!(holds(&with_a_master_row, "feedfacecafebeef"));
    let web = native_fragment::for_web_page(&with_a_master_row).unwrap();
    assert!(!holds(&web, "feedfacecafebeef"));
}

#[test]
fn a_row_that_is_empty_or_names_nothing_goes_and_each_shape_is_counted_once() {
    let (mut from, t, u) = opened();
    let bytes = copy(&mut from, &[t, u]);
    let hostile = with_entries(&bytes, "", &["", "nothing-has-this"]);
    let mut to = blank_session();
    let pasted = paste(&mut to, &hostile);
    assert_eq!(notes(&pasted), ["The settings of other programs on 2 shapes did not come along."]);
    for id in ids(&pasted) {
        assert_eq!(key(doc(&to), id), None);
    }
    check_session(&to).unwrap();
}

/// A text of more than 40 characters is no key: nothing is said of it, and the row stays.
#[test]
fn a_row_that_can_be_no_key_is_left_as_it_is() {
    let (mut from, t, _) = opened();
    let long = "x".repeat(41);
    let bytes = with_entries(&copy(&mut from, &[t]), "", &[&long]);
    let mut to = blank_session();
    let pasted = paste(&mut to, &bytes);
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    assert_eq!(key(doc(&to), ids(&pasted)[0]), Some(long));
}

#[test]
fn each_name_that_led_to_an_entry_follows_the_key_it_gets() {
    let (mut from, t, _) = opened();
    let leads = r#"<names id="b" entry="B"/>"#;
    let held = entry("A", "from", leads) + &entry("B", "far", "") + &entry("C", "unnamed", "");
    let bytes = with_entries(&copy(&mut from, &[t]), &held, &["A"]);
    let mut to = blank_session();
    hold(&mut to, &entry("B", "already there", ""));
    let pasted = paste(&mut to, &bytes);
    assert_eq!(notes(&pasted), Vec::<String>::new(), "{pasted}");
    let held = entries(doc(&to));
    let keys: Vec<&str> = held.iter().map(|(key, _)| key.as_str()).collect();
    assert_eq!(keys.len(), 3, "the one there, the other content of B, and A: {keys:?}");
    assert!(!keys.contains(&"C"), "an entry that nobody names does not come");
    let far = held.iter().find(|(_, text)| text.contains("\"far\"")).unwrap();
    assert!(far.0.ends_with("-2") || far.0 != "B", "{far:?}");
    let a = held.iter().find(|(key, _)| key == "A").unwrap();
    assert!(a.1.contains(&format!(r#"entry="{}""#, far.0)), "{a:?}");
    assert_eq!(key(doc(&to), ids(&pasted)[0]).as_deref(), Some("A"));
}

#[test]
fn of_two_entries_with_one_key_the_first_counts() {
    let (mut from, t, _) = opened();
    let held = entry("K", "first", "") + &entry("K", "second", "");
    let bytes = with_entries(&copy(&mut from, &[t]), &held, &["K"]);
    let mut to = blank_session();
    paste(&mut to, &bytes);
    let held = entries(doc(&to));
    assert_eq!(held.len(), 1);
    assert!(held[0].1.contains("first"), "{held:?}");
}

#[test]
fn an_entry_of_2_mib_is_left_out_with_one_note_and_the_shape_is_pasted() {
    let (mut from, t, u) = opened();
    // One element of three attributes of 700,000 bytes: each is one the XML reader takes, and the setting is past 1 MiB. Digits that count do not compress past what a package may.
    let part = |letter: char| (0..100_000).map(|n| format!("{n:06}{letter}")).collect::<String>();
    let (a, b, c) = (part('a'), part('b'), part('c'));
    let big = format!(
        r#"<entry xmlns="urn:app.diacraft:extension" key="big"><part of="element"><content><acme:input xmlns:acme="urn:example:acme" a="{a}" b="{b}" c="{c}"/></content></part></entry>"#
    );
    let held = big + &entry("small", "s", "");
    let bytes = with_entries(&copy(&mut from, &[t, u]), &held, &["big", "small"]);
    let mut to = blank_session();
    let pasted = paste(&mut to, &bytes);
    assert_eq!(ids(&pasted).len(), 2);
    assert_eq!(notes(&pasted), [NOTE_ONE]);
    assert_eq!(keys(doc(&to)), ["small"]);
    assert_eq!(key(doc(&to), ids(&pasted)[0]), None);
    assert_eq!(key(doc(&to), ids(&pasted)[1]).as_deref(), Some("small"));
    check_session(&to).unwrap();
}

#[test]
fn entries_past_20_000_are_left_out_with_one_note() {
    let (mut from, t, _) = opened();
    let names: String = (1..=20_000).map(|n| format!(r#"<names id="i{n}" entry="e{n}"/>"#)).collect();
    let held: String = std::iter::once(entry("e0", "first", &names)).chain((1..=20_000).map(|n| entry(&format!("e{n}"), "n", ""))).collect();
    let bytes = with_entries(&copy(&mut from, &[t]), &held, &["e0"]);
    let mut to = blank_session();
    let pasted = paste(&mut to, &bytes);
    assert_eq!(notes(&pasted), [NOTE_ONE], "what the shape's entry leads to did not all come");
    assert_eq!(keys(doc(&to)).len(), 20_000);
    assert_eq!(key(doc(&to), ids(&pasted)[0]).as_deref(), Some("e0"));
}

#[test]
fn a_paste_is_one_step_that_undo_takes_back_and_redo_gives_again() {
    let (mut from, t, _) = opened();
    let bytes = copy(&mut from, &[t]);
    let mut to = blank_session();
    let before = doc(&to).clone();
    let steps = to.history().unwrap().undo_len();
    paste(&mut to, &bytes);
    let after = doc(&to).clone();
    assert_eq!(to.history().unwrap().undo_len(), steps + 1);
    run(&mut to, "edit.undo", json!({}));
    assert_eq!(*doc(&to), before);
    run(&mut to, "edit.redo", json!({}));
    assert_eq!(*doc(&to), after);
    check_session(&to).unwrap();
}
