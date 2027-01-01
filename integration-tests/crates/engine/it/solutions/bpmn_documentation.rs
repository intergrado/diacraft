//! `bpmn.documentation`: which row holds the documentation of a shape, a flow, a lane and a page, and what a program is told of it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Lookup, RowKey, Value};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

/// The text.
const CHECK: &str = "Check the **total**.\nThen:\n\n- sign\n- file";

fn number(value: &Json) -> u32 {
    u32::try_from(value.as_u64().unwrap_or_else(|| panic!("not a number: {value}"))).unwrap()
}

fn task(s: &mut Session, text: &str) -> u32 {
    let id = drop_shape(s, "bpmn.task", 3.0, 6.0);
    document(s, id, "BpmnDocumentation", text);
    id
}

fn document(s: &mut Session, id: u32, row: &str, text: &str) {
    run(s, "shapedata.set", json!({"id": id, "row": row, "value": text}));
}

/// Adds the row `name` to the section `section` of the sheet that `sheet` names, which gets the section first where it has none.
fn add_row(s: &mut Session, sheet: &Json, section: &str, name: &str) {
    let with = |more: Json| {
        let mut params = sheet.clone();
        params.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        params
    };
    let offered = run(s, "sheet.sections", sheet.clone());
    if offered["can_add"].as_array().unwrap().iter().any(|offer| offer["section"] == section) {
        run(s, "sheet.add_section", with(json!({"section": section})));
    }
    run(s, "sheet.add_row", with(json!({"section": section, "name": name})));
}

/// Puts `text` in the documentation row of the shape `id` as a file may hold it: past the most characters that a person can type.
pub(crate) fn hold_documentation(s: &mut Session, id: u32, text: &str) {
    document(s, id, "BpmnDocumentation", "typed");
    let at = CellAddr::in_row("Property", None, RowKey::name("BpmnDocumentation"), "Value");
    s.edit("Test edit", |doc| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let k = page.shapes.iter().position(|shape| shape.id == id).unwrap();
        let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(k).unwrap()).sheet);
        let Lookup::Found(typed) = sheet.lookup(&at) else { panic!("the row that was typed in") };
        let long = Cell { unit: typed.unit.clone(), ..Cell::constant(Value::from_text(text)) };
        sheet.set_cell(&at, long).unwrap();
        Ok(())
    })
    .unwrap();
}

/// The answer for `params`, which changes nothing and makes no undo step.
fn asked(s: &mut Session, params: Json) -> Json {
    let before = snapshot(s);
    let answer = run(s, "bpmn.documentation", params);
    assert_eq!(snapshot(s), before);
    answer
}

fn refused(s: &mut Session, params: Json) -> String {
    let before = snapshot(s);
    let e = s.execute("bpmn.documentation", &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before);
    match e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => panic!("{params}: {other}"),
    }
}

fn paragraph(text: &str) -> Json {
    json!([{"kind": "paragraph", "runs": [{"text": text}]}])
}

/// The value the Shape Data window shows of `row`.
fn listed(s: &mut Session, id: u32, row: &str) -> Json {
    let fields = run(s, "shapedata.list", json!({"id": id, "hidden": true}));
    fields["fields"].as_array().unwrap().iter().find(|field| field["row"] == row).unwrap_or_else(|| panic!("no {row}: {fields}"))["value"].clone()
}

#[test]
fn bm_v48_the_documentation_of_a_task_is_told_as_blocks_and_as_typed() {
    let mut s = blank_session();
    let id = task(&mut s, CHECK);
    let expected = json!({
        "id": id,
        "page": 1,
        "text": CHECK,
        "blocks": [
            {"kind": "paragraph", "runs": [{"text": "Check the "}, {"text": "total", "bold": true}, {"text": ".\nThen:"}]},
            {"kind": "list_item", "level": 0, "runs": [{"text": "sign"}]},
            {"kind": "list_item", "level": 0, "runs": [{"text": "file"}]},
        ],
        "plain": false,
        "links_dropped": 0,
        "pictures": 0,
    });
    assert_eq!(asked(&mut s, json!({"id": id})), expected);
    assert_eq!(listed(&mut s, id, "BpmnDocumentation"), CHECK);
    check_session(&s).unwrap();
}

#[test]
fn bm_r61_every_kind_of_block_and_every_mark_has_its_word() {
    let mut s = blank_session();
    let id = task(
        &mut s,
        "## a\n\n> b\n\n    c\n\n***\n\n3. d\n\n   e\n\n|f|g|h|\n|-|:-:|-:|\n|*i*||~~j~~|\n\n[`k`](https://x.y) [l](javascript:x) ![m](n)",
    );
    let answer = asked(&mut s, json!({"id": id, "page": 1}));
    let expected = json!([
        {"kind": "heading", "level": 2, "runs": [{"text": "a"}]},
        {"kind": "quote", "runs": [{"text": "b"}]},
        {"kind": "code", "runs": [{"text": "c"}]},
        {"kind": "rule", "runs": []},
        {"kind": "list_item", "level": 0, "number": 3, "runs": [{"text": "d"}]},
        {"kind": "paragraph", "level": 0, "runs": [{"text": "e"}]},
        {
            "kind": "table",
            "align": ["left", "center", "right"],
            "header": [[{"text": "f"}], [{"text": "g"}], [{"text": "h"}]],
            "rows": [[[{"text": "i", "italic": true}], [], [{"text": "j", "strike": true}]]],
        },
        {"kind": "paragraph", "runs": [{"text": "k", "code": true, "link": "https://x.y"}, {"text": " l m"}]},
    ]);
    assert_eq!(answer["blocks"], expected, "{answer}");
    assert_eq!((&answer["links_dropped"], &answer["pictures"]), (&json!(1), &json!(1)));
}

#[test]
fn bm_r54_a_flow_a_lane_and_a_page_have_a_documentation_of_their_own() {
    let mut s = blank_session();
    let flow = drop_shape(&mut s, "bpmn.sequence-flow", 3.0, 2.0);
    document(&mut s, flow, "BpmnDocumentation", "*flow*");
    let pool = drop_shape(&mut s, "bpmn.pool", 5.0, 5.0);
    let lane = number(&run(&mut s, "swimlane.info", json!({}))["structures"][0]["lanes"][0]["id"]);
    assert_ne!(pool, lane);
    document(&mut s, pool, "BpmnDocumentation", "*frame*");
    document(&mut s, lane, "BpmnPoolDocumentation", "*pool*");
    document(&mut s, lane, "BpmnDocumentation", "*lane*");
    let mut italic = |params: Json, expected: &str| {
        let answer = asked(&mut s, params.clone());
        assert_eq!(answer["blocks"], json!([{"kind": "paragraph", "runs": [{"text": expected, "italic": true}]}]), "{params}: {answer}");
    };
    italic(json!({"id": flow}), "flow");
    italic(json!({"id": pool}), "frame");
    italic(json!({"id": lane}), "pool");
    // The page's own row stands on its sheet, and a page without one has no documentation.
    assert_eq!(asked(&mut s, json!({}))["blocks"], json!([]));
    add_row(&mut s, &json!({"page": 1}), "Prop", "BpmnDocumentation");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "cell": "Prop.BpmnDocumentation", "formula": "\"*page*\""}));
    let answer = asked(&mut s, json!({}));
    assert_eq!((&answer["id"], &answer["page"], &answer["text"]), (&Json::Null, &json!(1), &json!("*page*")));
    assert_eq!(answer["blocks"], json!([{"kind": "paragraph", "runs": [{"text": "page", "italic": true}]}]));
}

#[test]
fn bm_r54_a_hidden_row_is_read_and_a_row_of_that_name_on_another_shape_is_not() {
    let mut s = blank_session();
    let id = task(&mut s, "**a**");
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Prop.BpmnDocumentation.Invisible", "formula": "TRUE"}));
    assert_eq!(asked(&mut s, json!({"id": id}))["blocks"][0]["runs"], json!([{"text": "a", "bold": true}]));

    let plain = drop_shape(&mut s, "rectangle", 6.0, 6.0);
    add_row(&mut s, &json!({"id": plain}), "Prop", "BpmnDocumentation");
    run(&mut s, "sheet.set_cell", json!({"id": plain, "cell": "Prop.BpmnDocumentation", "formula": "\"**a**\""}));
    let nothing = |id: u32| json!({"id": id, "page": 1, "text": "", "blocks": [], "plain": false, "links_dropped": 0, "pictures": 0});
    assert_eq!(asked(&mut s, json!({"id": plain})), nothing(plain));
    // With the row of a BPMN element but no BPMN category it is still none.
    add_row(&mut s, &json!({"id": plain}), "Prop", "BpmnElementType");
    run(&mut s, "sheet.set_cell", json!({"id": plain, "cell": "Prop.BpmnElementType", "formula": "\"Activity\""}));
    assert_eq!(asked(&mut s, json!({"id": plain})), nothing(plain));
    // The category is what was missing.
    add_row(&mut s, &json!({"id": plain}), "User", "msvShapeCategories");
    run(&mut s, "sheet.set_cell", json!({"id": plain, "cell": "User.msvShapeCategories", "formula": "\"task\""}));
    assert_eq!(asked(&mut s, json!({"id": plain}))["text"], "**a**");
}

#[test]
fn e13_a_shape_without_a_documentation_answers_an_empty_text() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "bpmn.task", 3.0, 6.0);
    let answer = asked(&mut s, json!({"id": id}));
    assert_eq!((&answer["text"], &answer["blocks"], &answer["plain"]), (&json!(""), &json!([]), &json!(false)));
    run(&mut s, "sheet.delete_row", json!({"id": id, "section": "Prop", "row": "BpmnDocumentation"}));
    assert_eq!(asked(&mut s, json!({"id": id})), answer);
}

#[test]
fn bm_r61_a_shape_or_a_page_that_is_not_there_is_refused() {
    let mut s = blank_session();
    let id = task(&mut s, "a");
    assert_eq!(refused(&mut s, json!({"id": 999})), "page 1 has no shape 999");
    assert_eq!(refused(&mut s, json!({"page": 7})), "there is no page 7");
    assert_eq!(refused(&mut s, json!({"id": id, "page": 7})), "there is no page 7");
}

#[test]
fn bm_v51_a_text_of_70_000_characters_from_a_file_is_whole_and_plain() {
    let dir = Dir::new();
    let text = "**ab** cd ".repeat(7_000);
    for name in ["long.vsdx", "long.diacraft"] {
        let mut made = blank_session();
        let id = drop_shape(&mut made, "bpmn.task", 3.0, 6.0);
        hold_documentation(&mut made, id, text.trim());
        run(&mut made, "file.save_as", json!({"path": dir.path(name)}));
        let mut s = Session::isolated();
        run(&mut s, "file.open", json!({"path": dir.path(name)}));
        let answer = asked(&mut s, json!({"id": id}));
        let stored = answer["text"].as_str().unwrap();
        assert_eq!(stored, text.trim(), "{name}");
        assert_eq!((&answer["plain"], &answer["blocks"]), (&json!(true), &paragraph(stored)), "{name}");
    }
}

/// A BPMN model gives an element 32,768 characters at most, the most that a person can type: such a text is formatted, and the open says that it was cut.
#[test]
fn the_documentation_of_a_bpmn_model_is_cut_at_what_a_person_can_type_and_formatted() {
    let dir = Dir::new();
    let path = dir.path("long.bpmn");
    let text = "**ab** cd ".repeat(7_000);
    let xml = format!(
        r#"<definitions xmlns="http://www.omg.org/spec/BPMN/20100524/MODEL"><process id="p"><task id="t"><documentation>{text}</documentation></task></process></definitions>"#
    );
    std::fs::write(&path, xml).unwrap();
    let mut s = Session::isolated();
    let opened = run(&mut s, "file.open", json!({"path": path}));
    let cut = opened["imported"]["notes"].as_array().unwrap().iter().find(|note| note["class"] == "bpmn_text_cut");
    assert_eq!(cut.map(|note| &note["count"]), Some(&json!(1)), "{}", opened["imported"]);
    let id = doc(&s).page(1).unwrap().shapes.get(0).unwrap().id;
    let answer = asked(&mut s, json!({"id": id}));
    assert_eq!(answer["text"].as_str(), text.get(..32_768));
    assert_eq!((&answer["plain"], &answer["blocks"][0]["runs"][0]), (&json!(false), &json!({"text": "ab", "bold": true})));
}

#[test]
fn bm_v50_a_text_field_and_a_copy_hold_the_typed_characters() {
    let mut s = blank_session();
    let id = task(&mut s, CHECK);
    run(&mut s, "text.insert_field", json!({"id": id, "category": "shape_data", "field": "BpmnDocumentation"}));
    let holder = diacraft_engine::draw::typing_target(doc(&s), 1, id);
    let shown = diacraft_engine::draw::shown_text_view(doc(&s), 1, holder).unwrap();
    assert_eq!(shown.fields.iter().map(|field| field.text.as_str()).collect::<Vec<_>>(), [CHECK]);
    let copy = number(&run(&mut s, "shape.duplicate", json!({"ids": [id]}))["ids"][0]);
    assert_eq!(listed(&mut s, copy, "BpmnDocumentation"), CHECK);
}
