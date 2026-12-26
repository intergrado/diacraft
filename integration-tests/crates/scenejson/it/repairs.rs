//! A damaged or unusual scene opens the way the source editor opens it: each repair is made and counted, and a file is refused only for what the editor cannot open either.
use super::support::*;
use diacraft_doc::Document;
use diacraft_scenejson::{Form, Limits, Read, inspect, read};
use serde_json::{Value, json};
use std::collections::BTreeSet;

const WHOLE: &str = r#"{"id":"whole","type":"rectangle","x":400,"y":300,"width":96,"height":48}"#;

fn opened(elements: &[Value]) -> Read {
    read(&encoded(elements), &Limits::default()).unwrap()
}

fn counted(r: &Read, class: &str) -> u64 {
    r.report.notes.get(&format!("scenejson_{class}")).map_or(0, |n| n.count)
}

fn shapes(r: &Read) -> usize {
    r.doc.pages.get(0).unwrap().shapes.len()
}

fn scene_with(version: Value) -> Vec<u8> {
    serde_json::to_vec(&json!({"type":"excalidraw","version":version,"elements":[rect("a", 0., 0., 96., 48.)]})).unwrap()
}

#[test]
fn any_scene_version_or_none_opens() {
    for version in [json!(3), json!(99), json!(0), json!(-1), json!(1.5), json!("2.0"), json!(null)] {
        let bytes = scene_with(version.clone());
        assert_eq!(inspect(&bytes, &Limits::default()).unwrap(), Form::Scene, "{version}");
        assert_eq!(shapes(&read(&bytes, &Limits::default()).unwrap()), 1, "{version}");
    }
    let none = br#"{"type":"excalidraw","elements":[{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":48}]}"#;
    assert_eq!(shapes(&read(none, &Limits::default()).unwrap()), 1);
}

#[test]
fn a_scene_without_elements_is_an_empty_drawing() {
    for bytes in [br#"{"type":"excalidraw"}"#.as_slice(), br#"{"type":"excalidraw","version":2,"elements":null}"#] {
        let r = read(bytes, &Limits::default()).unwrap();
        assert_eq!(r.doc, Document::new_blank());
        assert_eq!(counted(&r, "elements_missing"), 1);
    }
    for bytes in [
        br#"{"type":"excalidraw","version":2,"elements":5}"#.as_slice(),
        br#"{"type":"excalidraw","version":2,"elements":{}}"#,
        br#"{"type":"excalidraw","version":2,"elements":"none"}"#,
    ] {
        assert_eq!(read(bytes, &Limits::default()).unwrap_err().class, "scenejson_malformed");
    }
}

#[test]
fn a_repeated_id_gets_a_new_one() {
    let first = rect("r", 0., 0., 96., 48.);
    let second = rect("r", 200., 100., 96., 48.);
    let r = opened(&[first.clone(), second.clone()]);
    assert_eq!(shapes(&r), 2);
    assert_eq!(counted(&r, "id_repaired"), 1);
    let mut renamed = second;
    renamed["id"] = json!("another");
    let other = opened(&[first, renamed]);
    // The id an element came with is kept with its shape, and an id the reader made up is not.
    assert_eq!((kept_ids(&r), kept_ids(&other)), (vec![Some("r".into()), None], vec![Some("r".into()), Some("another".into())]));
    let drawn = |r: &Read| r.doc.pages.get(0).unwrap().shapes.iter().map(|s| (s.id, s.sheet.cells.clone(), s.children.clone())).collect::<Vec<_>>();
    assert_eq!(drawn(&r), drawn(&other), "the second element is drawn as if it had its own id");
}

/// The id of its element that each shape of the first page keeps.
fn kept_ids(r: &Read) -> Vec<Option<String>> {
    let id = |s: &diacraft_doc::Shape| {
        let user = s.sheet.sections.iter().find(|x| x.name.as_str() == "User")?;
        let row = user.rows.iter().find(|x| x.name.as_deref() == Some("excalidraw_id"))?;
        Some(row.cells.get("Value")?.value.as_ref()?.text().to_owned())
    };
    r.doc.pages.get(0).unwrap().shapes.iter().map(|s| id(s)).collect()
}

#[test]
fn a_reference_to_a_repeated_id_goes_to_the_first_holder() {
    let mut label = rect("t", 10., 10., 20., 20.);
    label["type"] = json!("text");
    label["text"] = json!("x");
    label["containerId"] = json!("r");
    let r = opened(&[rect("r", 0., 0., 96., 96.), rect("r", 300., 0., 96., 96.), label]);
    let text = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 3).unwrap();
    assert!(text.sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("Sheet.1!"));
}

#[test]
fn a_new_id_is_never_the_id_of_a_later_element() {
    // The second `r` needs a new id; `~1` is the id of the third element, which is no repeat, so it keeps it, and the text that names `~1` follows it.
    let mut label = rect("t", 310., 10., 20., 20.);
    label["type"] = json!("text");
    label["text"] = json!("x");
    label["containerId"] = json!("~1");
    let r = opened(&[rect("r", 0., 0., 96., 96.), rect("r", 150., 0., 96., 96.), rect("~1", 300., 0., 96., 96.), label]);
    assert_eq!(shapes(&r), 4);
    assert_eq!(counted(&r, "id_repaired"), 1, "only the repeated id is repaired");
    let text = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 4).unwrap();
    assert!(
        text.sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("Sheet.3!"),
        "the label follows the element whose own id it names"
    );
}

#[test]
fn an_element_without_an_id_gets_one() {
    let mut anonymous = rect("x", 0., 0., 96., 48.);
    anonymous.as_object_mut().unwrap().remove("id");
    let mut empty = rect("", 200., 0., 96., 48.);
    empty["id"] = json!("");
    let r = opened(&[anonymous, empty]);
    assert_eq!(shapes(&r), 2);
    assert_eq!(counted(&r, "id_repaired"), 2);
}

#[test]
fn many_repeated_ids_stay_within_the_budgets() {
    let many: Vec<Value> = (0..5_000).map(|i| rect("same", f64::from(i), 0., 10., 10.)).collect();
    let r = opened(&many);
    assert_eq!(shapes(&r), 5_000);
    assert_eq!(counted(&r, "id_repaired"), 4_999);
    // A file that already uses the spelling of a new id does not make the repair loop.
    let tricky: Vec<Value> = ["~1", "~1", "~2", "~2", "~3", "~1"].iter().map(|id| rect(id, 0., 0., 10., 10.)).collect();
    let r = opened(&tricky);
    assert_eq!(shapes(&r), 6);
    let tight = Limits { max_work: 2_000, ..Default::default() };
    assert!(read(&encoded(&many), &tight).unwrap_err().words.contains("limit"));
}

#[test]
fn a_repeated_id_of_a_deleted_element_does_not_draw_it() {
    let mut gone = rect("r", 0., 0., 96., 48.);
    gone["isDeleted"] = true.into();
    let r = opened(&[rect("r", 0., 0., 96., 48.), gone]);
    assert_eq!(shapes(&r), 1);
}

#[test]
fn a_missing_position_or_size_is_zero() {
    let mut no_position = rect("a", 50., 70., 96., 48.);
    let object = no_position.as_object_mut().unwrap();
    object.remove("x");
    object.insert("y".to_owned(), Value::Null);
    let r = opened(&[no_position, rect("b", 200., 200., 96., 48.)]);
    assert_eq!(counted(&r, "geometry_defaulted"), 1);
    assert_eq!(r.doc, opened(&[rect("a", 0., 0., 96., 48.), rect("b", 200., 200., 96., 48.)]).doc);
    let mut no_height = rect("c", 0., 0., 96., 48.);
    no_height.as_object_mut().unwrap().remove("height");
    let r = opened(&[no_height]);
    assert_eq!(counted(&r, "geometry_defaulted"), 1);
    assert_eq!(counted(&r, "degenerate_shape"), 1);
    assert!((number(&r.doc, 1, "Width") - 1.0).abs() < 1e-9);
}

#[test]
fn negative_sizes_are_turned_positive() {
    let flipped = rect("b", 300., 100., -100., -50.);
    let plain = rect("b", 200., 50., 100., 50.);
    let r = opened(&[rect("a", 0., 0., 96., 48.), flipped]);
    assert_eq!(counted(&r, "size_repaired"), 1);
    assert_eq!(r.doc, opened(&[rect("a", 0., 0., 96., 48.), plain]).doc);
}

#[test]
fn a_negative_size_does_not_move_the_points_of_a_line() {
    // The points of a line or arrow are measured from `x` and `y`, and its size is worked out from them: a size of the wrong sign moves nothing.
    for kind in ["line", "arrow"] {
        let drawn = |width: f64, height: f64| {
            let mut e = rect("l", 300., 200., width, height);
            e["type"] = json!(kind);
            e["points"] = json!([[0, 0], [-100, -50]]);
            let r = opened(&[rect("a", 0., 0., 96., 48.), e]);
            let line = r.doc.pages.get(0).unwrap().shapes.get(1).unwrap().sheet.clone();
            ["BeginX", "BeginY", "EndX", "EndY"].map(|name| cell(&line, name))
        };
        assert_eq!(drawn(-100., -50.), drawn(100., 50.), "{kind}");
    }
}

#[test]
fn a_line_with_fewer_than_two_points_gets_two_default_points() {
    let with_points = |kind: &str, points: Value| {
        let mut e = rect("l", 0., 0., 96., 48.);
        e["type"] = json!(kind);
        e["points"] = points;
        e
    };
    let default_points = json!([[0, 0], [96, 48]]);
    for kind in ["line", "arrow"] {
        let expected = opened(&[with_points(kind, default_points.clone())]);
        for points in [json!([]), json!([[5, 5]])] {
            let r = opened(&[with_points(kind, points.clone())]);
            assert_eq!(counted(&r, "path_repaired"), 1, "{kind} {points}");
            assert_eq!(r.doc, expected.doc, "{kind} {points}");
        }
        let mut absent = with_points(kind, json!([]));
        absent.as_object_mut().unwrap().remove("points");
        assert_eq!(opened(&[absent]).doc, expected.doc, "{kind} without a points field");
    }
}

#[test]
fn a_freehand_stroke_with_no_points_is_left_out() {
    let mut stroke = rect("s", 0., 0., 96., 48.);
    stroke["type"] = json!("freedraw");
    stroke["points"] = json!([]);
    let r = opened(&[stroke, rect("a", 0., 0., 96., 48.)]);
    assert_eq!(shapes(&r), 1);
    assert_eq!(counted(&r, "stroke_dropped"), 1);
}

#[test]
fn a_label_position_outside_zero_to_one_is_held_within_it() {
    let arrow = || {
        let mut a = rect("owner", 0., 0., 96., 96.);
        a["type"] = json!("arrow");
        a["points"] = json!([[0, 0], [96, 0], [96, 96]]);
        a
    };
    let label = |position: f64| {
        let mut t = rect("label", 84., 36., 24., 24.);
        t["type"] = json!("text");
        t["text"] = json!("λ");
        t["containerId"] = json!("owner");
        t["labelPosition"] = json!(position);
        t
    };
    for (given, held) in [(1.5, 1.0), (-3.0, 0.0), (1e9, 1.0)] {
        let r = opened(&[label(given), arrow()]);
        assert_eq!(counted(&r, "label_position_clamped"), 1, "{given}");
        assert_eq!(r.doc, opened(&[label(held), arrow()]).doc, "{given}");
    }
    assert_eq!(counted(&opened(&[label(0.5), arrow()]), "label_position_clamped"), 0);
}

#[test]
fn a_text_listed_by_two_owners_keeps_the_owner_it_names() {
    let mut a = rect("a", 0., 0., 96., 96.);
    let mut b = rect("b", 300., 0., 96., 96.);
    for owner in [&mut a, &mut b] {
        owner["boundElements"] = json!([{"id":"label","type":"text"}]);
    }
    let mut label = rect("label", 336., 36., 24., 24.);
    label["type"] = json!("text");
    label["text"] = json!("λ");
    label["containerId"] = json!("b");
    let r = opened(&[label, a, b]);
    assert_eq!(counted(&r, "label_owner_conflict"), 1);
    let text = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 1).unwrap();
    assert!(text.sheet.cells.get("PinX").unwrap().formula.text().unwrap().contains("Sheet.3!"), "the label follows b, the owner it names");
}

#[test]
fn an_unknown_element_type_is_dropped_and_counted() {
    let mut strange = rect("h", 5000., 5000., 500., 500.);
    strange["type"] = json!("hexagon");
    strange["text"] = json!("never drawn");
    let mut typeless = rect("t", 6000., 6000., 500., 500.);
    typeless.as_object_mut().unwrap().remove("type");
    let r = opened(&[rect("a", 0., 0., 96., 48.), strange, typeless]);
    assert_eq!(shapes(&r), 1);
    assert_eq!(counted(&r, "element_dropped"), 2);
    assert_eq!(counted(&r, "element_approximated"), 0);
    let plain = opened(&[rect("a", 0., 0., 96., 48.)]);
    for key in ["PageWidth", "PageHeight"] {
        assert_eq!(page_number(&r.doc, key), page_number(&plain.doc, key), "a dropped element does not change the page");
    }
}

#[test]
fn a_legacy_draw_element_is_read_as_a_line() {
    let make = |kind: &str| {
        let mut e = rect("d", 0., 0., 10., 0.);
        e["type"] = json!(kind);
        e["points"] = json!([[0, 0], [10, 0]]);
        e
    };
    let r = opened(&[make("draw")]);
    assert_eq!(shapes(&r), 1);
    assert_eq!(r.doc, opened(&[make("line")]).doc);
    assert_eq!(counted(&r, "element_dropped"), 0);
}

#[test]
fn a_sticky_note_is_a_filled_rectangle_and_its_label_stays_free() {
    let mut note = rect("s", 0., 0., 96., 96.);
    note["type"] = json!("stickynote");
    note["backgroundColor"] = json!("#ffec99");
    let mut label = rect("t", 10., 40., 70., 20.);
    label["type"] = json!("text");
    label["text"] = json!("remember");
    label["containerId"] = json!("s");
    let r = opened(&[note, label]);
    assert_eq!(shapes(&r), 2);
    let sticky = r.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.id == 1).unwrap();
    assert!(sticky.text.is_none(), "the note carries no type name");
    assert_eq!(number(&r.doc, 1, "FillPattern"), 1.);
    assert_eq!(sticky.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap().rows.len(), 5);
    assert_eq!(counted(&r, "sticky_approximated"), 1);
    assert_eq!(counted(&r, "label_detached"), 1);
    assert_eq!(counted(&r, "element_approximated"), 0);
}

#[test]
fn a_locked_element_gets_every_lock_and_the_selection_lock() {
    let mut e = rect("a", 0., 0., 96., 48.);
    e["locked"] = json!(true);
    let r = opened(&[e]);
    for name in ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"] {
        assert_eq!(number(&r.doc, 1, name), 1., "{name}");
    }
    assert_eq!(counted(&r, "lock_approximated"), 0);
    let free = opened(&[rect("a", 0., 0., 96., 48.)]);
    assert!(!free.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.cells.contains_key("LockSelect"));
}

#[test]
fn the_repairs_and_the_refusals_are_distinct() {
    // Not JSON, not an object, and coordinates beyond DiaCraft's own range are still refused.
    for bytes in
        [b"not json".as_slice(), b"[]", br#"{"type":"excalidraw","elements":[{"id":"a","type":"rectangle","x":1e12,"y":0,"width":1,"height":1}]}"#]
    {
        assert!(read(bytes, &Limits::default()).is_err());
    }
    let ids: BTreeSet<u32> =
        opened(&[rect("a", 0., 0., 1., 1.), rect("a", 0., 0., 1., 1.)]).doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect();
    assert_eq!(ids.len(), 2);
}

#[test]
fn a_path_with_points_or_an_attach_place_that_is_not_a_number_counts_one_repair_for_each_element() {
    let mut line = rect("l", 0., 0., 96., 48.);
    line["type"] = json!("line");
    line["points"] = json!([[0, 0], [null, 4], [96, 0], null]);
    let mut arrow = rect("a", 0., 100., 96., 48.);
    arrow["type"] = json!("arrow");
    arrow["points"] = json!([[0, 0], [96, 0]]);
    arrow["startBinding"] = json!({"elementId":"elsewhere","fixedPoint":[null, 0.5]});
    let r = opened(&[line, arrow]);
    assert_eq!(counted(&r, "path_repaired"), 2);
}

#[test]
fn a_pressure_or_a_flip_that_is_not_a_number_does_not_refuse_the_scene() {
    let mut stroke = rect("s", 0., 100., 96., 48.);
    stroke["type"] = json!("freedraw");
    stroke["points"] = json!([[0, 0], [48, 24]]);
    stroke["pressures"] = json!([null, 0.5]);
    let mut picture = rect("p", 0., 0., 96., 48.);
    picture["type"] = json!("image");
    picture["scale"] = json!([null, -1]);
    let r = opened(&[stroke, picture]);
    assert_eq!(shapes(&r), 2);
}

/// The element that must arrive whole beside the one a test breaks, far from it.
fn whole() -> Value {
    rect("whole", 400., 300., 96., 48.)
}

fn typed(mut e: Value, kind: &str) -> Value {
    e["type"] = json!(kind);
    e
}

fn text_element(id: &str, words: &str) -> Value {
    let mut t = typed(rect(id, 10., 10., 40., 20.), "text");
    t["text"] = json!(words);
    t
}

fn without(mut e: Value, field: &str) -> Value {
    e.as_object_mut().unwrap().remove(field);
    e
}

/// `element` with `field` written as `null` reads as `element` without the field, and the second element arrives whole.
fn null_reads_as_a_missing_field(element: Value, field: &str) {
    let mut nulled = element.clone();
    nulled[field] = Value::Null;
    let r = read(&encoded(&[nulled, whole()]), &Limits::default()).unwrap_or_else(|e| panic!("`{field}`: null: {e}"));
    let expected = opened(&[without(element, field), whole()]);
    assert_eq!(r.doc, expected.doc, "`{field}`: null");
    assert_eq!(r.report.notes, expected.report.notes, "`{field}`: null");
}

#[test]
fn a_null_angle_reads_as_a_missing_one() {
    null_reads_as_a_missing_field(rect("a", 0., 0., 96., 48.), "angle");
}

#[test]
fn null_group_ids_read_as_missing_ones() {
    null_reads_as_a_missing_field(rect("a", 0., 0., 96., 48.), "groupIds");
}

#[test]
fn a_null_deletion_flag_reads_as_a_missing_one() {
    null_reads_as_a_missing_field(rect("a", 0., 0., 96., 48.), "isDeleted");
}

#[test]
fn a_null_lock_reads_as_a_missing_one() {
    null_reads_as_a_missing_field(rect("a", 0., 0., 96., 48.), "locked");
}

#[test]
fn null_points_read_as_missing_ones() {
    null_reads_as_a_missing_field(typed(rect("a", 0., 0., 96., 48.), "line"), "points");
}

#[test]
fn null_pressures_read_as_missing_ones() {
    let mut stroke = typed(rect("a", 0., 0., 96., 48.), "freedraw");
    stroke["points"] = json!([[0, 0], [48, 24]]);
    null_reads_as_a_missing_field(stroke, "pressures");
}

#[test]
fn a_null_scale_reads_as_a_missing_one() {
    let mut picture = typed(rect("a", 0., 0., 96., 48.), "image");
    picture["fileId"] = json!("pic");
    null_reads_as_a_missing_field(picture, "scale");
}

#[test]
fn groups_that_hold_each_other_are_broken_and_the_rest_arrives_whole() {
    let grouped = |id: &str, x: f64, groups: &[&str]| {
        let mut e = rect(id, x, 0., 96., 48.);
        e["groupIds"] = json!(groups);
        e
    };
    let r = opened(&[grouped("a", 0., &["g", "h"]), grouped("b", 100., &["h", "g"]), whole()]);
    assert_eq!(counted(&r, "group_flattened"), 2);
    assert_eq!(r.doc, opened(&[rect("a", 0., 0., 96., 48.), rect("b", 100., 0., 96., 48.), whole()]).doc);
}

#[test]
fn an_empty_group_id_is_dropped_and_an_oversized_one_still_refuses() {
    let grouped = |id: &str, x: f64, groups: &[&str]| {
        let mut e = rect(id, x, 0., 96., 48.);
        e["groupIds"] = json!(groups);
        e
    };
    let r = opened(&[grouped("a", 0., &["", "g"]), grouped("b", 100., &["g", ""]), whole()]);
    let plain = opened(&[grouped("a", 0., &["g"]), grouped("b", 100., &["g"]), whole()]);
    assert_eq!(r.report.notes, plain.report.notes, "an empty group id is dropped without a word");
    assert_eq!(r.doc, plain.doc);
    let long = "g".repeat(257);
    let refused = read(&encoded(&[grouped("a", 0., &[long.as_str()]), whole()]), &Limits::default()).unwrap_err();
    assert_eq!(refused.class, "scenejson_too_complex", "{refused}");
}

#[test]
fn a_bound_element_without_an_id_or_a_type_is_skipped_and_counted() {
    let owner = |bound: Value| {
        let mut e = rect("owner", 0., 0., 96., 96.);
        e["boundElements"] = bound;
        e
    };
    let mut label = text_element("label", "λ");
    label["containerId"] = json!("owner");
    let items =
        json!([{"type":"text"}, {"id":"label"}, {"id":null,"type":"text"}, {"id":"label","type":null}, 7, null, {"id":"label","type":"text"}]);
    let r = opened(&[owner(items), label.clone(), whole()]);
    assert_eq!(counted(&r, "label_inconsistent"), 6);
    assert_eq!(r.doc, opened(&[owner(json!([{"id":"label","type":"text"}])), label, whole()]).doc);
}

#[test]
fn a_binding_without_an_element_leaves_its_end_free_and_is_counted() {
    let arrow = |bindings: bool| {
        let mut a = typed(rect("a", 0., 0., 96., 0.), "arrow");
        a["points"] = json!([[0, 0], [96, 0]]);
        if bindings {
            a["startBinding"] = json!({"focus":0,"gap":1});
            a["endBinding"] = json!({"elementId":null,"fixedPoint":[0.5,0.5]});
        }
        a
    };
    let r = opened(&[arrow(true), whole()]);
    assert_eq!(counted(&r, "binding_unresolved"), 2);
    assert_eq!(r.doc, opened(&[arrow(false), whole()]).doc);
}

#[test]
fn an_entry_of_the_elements_that_is_no_object_is_left_out_and_counted() {
    let strays = [json!(5), json!("x"), Value::Null, json!([1, 2]), json!(true)];
    let mut elements = vec![whole()];
    elements.extend(strays);
    elements.push(rect("b", 0., 0., 96., 48.));
    let r = opened(&elements);
    assert_eq!(counted(&r, "element_dropped"), 5);
    assert_eq!(shapes(&r), 2);
}

#[test]
fn null_files_are_no_files() {
    let mut picture = typed(rect("p", 0., 0., 96., 48.), "image");
    picture["fileId"] = json!("pic");
    let scene = |files: Option<Value>| {
        let mut scene = json!({"type":"excalidraw","version":2,"elements":[picture.clone(), whole()]});
        if let Some(files) = files {
            scene["files"] = files;
        }
        serde_json::to_vec(&scene).unwrap()
    };
    let r = read(&scene(Some(Value::Null)), &Limits::default()).unwrap();
    assert_eq!(counted(&r, "image_unavailable"), 1);
    assert_eq!(r.doc, read(&scene(None), &Limits::default()).unwrap().doc);
}

#[test]
fn a_repair_of_a_deleted_element_is_silent() {
    let mut gone = typed(rect("a", 0., 0., 96., 0.), "arrow");
    gone["isDeleted"] = json!(true);
    gone["points"] = Value::Null;
    gone["groupIds"] = json!([""]);
    gone["boundElements"] = json!([{"type":"text"}]);
    gone["startBinding"] = json!({"focus":0});
    let r = opened(&[whole(), gone]);
    assert_eq!(r.report.notes, opened(&[whole()]).report.notes);
    assert_eq!(r.doc, opened(&[whole()]).doc);
}

/// Reads a scene written by hand, so that a key can be written twice.
fn written(scene: &str) -> Read {
    read(scene.as_bytes(), &Limits::default()).unwrap_or_else(|e| panic!("{e}: {scene}"))
}

/// A scene of `elements`, each an element's own JSON.
fn scene_of(elements: &[&str]) -> String {
    format!(r#"{{"type":"excalidraw","version":2,"elements":[{}]}}"#, elements.join(","))
}

#[test]
fn of_a_key_written_twice_the_last_counts_and_the_element_is_counted_once() {
    let twice = r#"{"id":"a","type":"rectangle","x":0,"x":5,"y":1,"y":0,"width":96,"height":48}"#;
    let r = written(&scene_of(&[twice, WHOLE]));
    assert_eq!(counted(&r, "key_repeated"), 1);
    assert_eq!(r.doc, opened(&[rect("a", 5., 0., 96., 48.), whole()]).doc);
    let other = r#"{"id":"b","type":"rectangle","x":0,"y":0,"width":96,"height":48,"width":50}"#;
    assert_eq!(counted(&written(&scene_of(&[twice, other])), "key_repeated"), 2);
}

#[test]
fn every_key_of_an_element_that_is_read_may_be_written_twice() {
    let keys: [(&str, &str); 47] = [
        ("id", r#""a""#),
        ("frameId", r#""f""#),
        ("name", r#""n""#),
        ("fileId", r#""i""#),
        ("scale", "[1,1]"),
        ("crop", "null"),
        ("containerId", r#""c""#),
        ("boundElements", "[]"),
        ("labelPosition", "0.5"),
        ("type", r#""rectangle""#),
        ("x", "0"),
        ("y", "0"),
        ("width", "96"),
        ("height", "48"),
        ("angle", "0"),
        ("isDeleted", "false"),
        ("groupIds", "[]"),
        ("points", "[]"),
        ("pressures", "[]"),
        ("startBinding", "null"),
        ("endBinding", "null"),
        ("startArrowhead", "null"),
        ("endArrowhead", "null"),
        ("roundness", "null"),
        ("strokeSharpness", r#""sharp""#),
        ("font", "null"),
        ("strokeColor", r##""#000""##),
        ("backgroundColor", r#""transparent""#),
        ("strokeWidth", "1"),
        ("strokeStyle", r#""solid""#),
        ("fillStyle", r#""solid""#),
        ("opacity", "100"),
        ("roughness", "0"),
        ("fontSize", "20"),
        ("fontFamily", "5"),
        ("textAlign", r#""left""#),
        ("verticalAlign", r#""top""#),
        ("lineHeight", "1.25"),
        ("locked", "false"),
        ("text", r#""t""#),
        ("originalText", r#""t""#),
        ("link", "null"),
        ("seed", "1"),
        ("strokeOptions", "{}"),
        ("arc", "null"),
        ("elbowed", "false"),
        ("customData", "{}"),
    ];
    let members: Vec<String> = keys.iter().map(|(key, value)| format!(r#""{key}":{value},"{key}":{value}"#)).collect();
    let r = written(&scene_of(&[&format!("{{{}}}", members.join(",")), WHOLE]));
    assert_eq!(counted(&r, "key_repeated"), 1);
    assert_eq!(shapes(&r), 2);
}

#[test]
fn a_key_written_twice_that_is_not_read_says_nothing() {
    let twice = r#"{"id":"a","type":"rectangle","x":0,"y":0,"width":96,"height":48,"customData":1,"customData":2}"#;
    let r = written(&scene_of(&[twice, WHOLE]));
    assert_eq!(counted(&r, "key_repeated"), 0);
}

#[test]
fn a_key_written_twice_inside_a_binding_a_list_or_a_corner_takes_the_last_and_counts_the_element_once() {
    let target = r#"{"id":"t","type":"rectangle","x":0,"y":0,"width":96,"height":96}"#;
    let label = r#"{"id":"l","type":"text","x":300,"y":0,"width":20,"height":20,"text":"x","containerId":"r"}"#;
    let owner = r#"{"id":"r","type":"rectangle","x":200,"y":0,"width":96,"height":96,"roundness":{"type":3,"type":1},"boundElements":[{"id":"q","id":"l","type":"text","type":"text"}]}"#;
    let arrow = r#"{"id":"w","type":"arrow","x":96,"y":48,"width":104,"height":0,"points":[[0,0],[104,0]],"startBinding":{"elementId":"gone","elementId":"t","fixedPoint":[1,0.5],"mode":"orbit"}}"#;
    let r = written(&scene_of(&[target, owner, label, arrow]));
    assert_eq!(counted(&r, "key_repeated"), 2, "the owner once, and the arrow once");
    assert_eq!(counted(&r, "binding_unresolved"), 0);
    assert_eq!(counted(&r, "label_inconsistent"), 0);
    let plain_owner =
        r#"{"id":"r","type":"rectangle","x":200,"y":0,"width":96,"height":96,"roundness":{"type":1},"boundElements":[{"id":"l","type":"text"}]}"#;
    let plain_arrow = r#"{"id":"w","type":"arrow","x":96,"y":48,"width":104,"height":0,"points":[[0,0],[104,0]],"startBinding":{"elementId":"t","fixedPoint":[1,0.5],"mode":"orbit"}}"#;
    assert_eq!(r.doc, written(&scene_of(&[target, plain_owner, label, plain_arrow])).doc);
}

#[test]
fn of_two_element_lists_the_second_alone_is_opened() {
    let line = r#"{"id":"x","type":"line","x":0,"y":0,"width":96,"height":48,"points":[[0,0],[32,0],[64,48],[96,48]]}"#;
    let second = r#"{"id":"x","type":"line","x":10,"y":0,"width":96,"height":48,"points":[[0,0],[32,48],[64,0],[96,48]]}"#;
    let two = format!(r#"{{"type":"excalidraw","version":2,"elements":[{line},{WHOLE}],"elements":[{second},{WHOLE}]}}"#);
    let r = written(&two);
    assert_eq!(counted(&r, "key_repeated"), 1);
    assert_eq!(counted(&r, "id_repaired"), 0, "the first list takes no id");
    assert_eq!(r.doc, written(&scene_of(&[second, WHOLE])).doc);
    // The first list costs and leaves nothing: neither an element nor a point of it counts against the caps of the file.
    for limits in [Limits { max_elements: 2, ..Default::default() }, Limits { max_points_total: 4, ..Default::default() }] {
        assert!(read(two.as_bytes(), &limits).is_ok(), "{:?}", read(two.as_bytes(), &limits).err());
    }
    let null_last = format!(r#"{{"type":"excalidraw","version":2,"elements":[{WHOLE}],"elements":null}}"#);
    assert_eq!(counted(&written(&null_last), "elements_missing"), 1);
}

#[test]
fn of_a_page_colour_written_twice_the_last_counts() {
    let scene = |state: &str| format!(r#"{{"type":"excalidraw","version":2,"elements":[{WHOLE}],{state}}}"#);
    let expected = written(&scene(r##""appState":{"viewBackgroundColor":"#123456"}"##));
    for twice in [
        r##""appState":{"viewBackgroundColor":"#000000","viewBackgroundColor":"#123456"}"##,
        r##""appState":{"viewBackgroundColor":"#000000"},"appState":{"viewBackgroundColor":"#123456"}"##,
    ] {
        let r = written(&scene(twice));
        assert_eq!(counted(&r, "key_repeated"), 1, "{twice}");
        assert_eq!(r.doc, expected.doc, "{twice}");
    }
    let last_says_none = written(&scene(r##""appState":{"viewBackgroundColor":"#000000"},"appState":{}"##));
    assert_eq!(last_says_none.doc, written(&scene_of(&[WHOLE])).doc);
}

#[test]
fn what_is_said_twice_is_walked_and_charged_up_to_the_budgets() {
    let repeats = r#""points":[[0,0],[1,1]],"#.repeat(100_000);
    let line = format!(r#"{{"id":"a","type":"line","x":0,"y":0,"width":96,"height":0,{repeats}"points":[[0,0],[96,0]]}}"#);
    let scene = scene_of(&[&line, WHOLE]);
    let tight = Limits { max_points_total: 150_000, ..Default::default() };
    let refused = read(scene.as_bytes(), &tight).unwrap_err();
    assert_eq!(refused.class, "scenejson_too_complex", "{refused}");
    let r = written(&scene);
    assert_eq!(counted(&r, "key_repeated"), 1);
    assert_eq!(r.doc, written(&scene_of(&[r#"{"id":"a","type":"line","x":0,"y":0,"width":96,"height":0,"points":[[0,0],[96,0]]}"#, WHOLE])).doc);
    // A value that loses is still held to its cap.
    let long = scene_of(&[r#"{"id":"a","type":"rectangle","x":0,"y":0,"width":9,"height":9,"text":"abcdef","text":"ab"}"#]);
    let refused = read(long.as_bytes(), &Limits { max_label_bytes: 4, ..Default::default() }).unwrap_err();
    assert_eq!(refused.class, "scenejson_too_complex", "{refused}");
}

/// An arrow with its two points `apart` pixels from each other, along x.
fn arrow_of(id: &str, apart: f64) -> Value {
    let mut a = typed(rect(id, 0., 0., apart, 0.), "arrow");
    a["points"] = json!([[0.0, 0.0], [apart, 0.0]]);
    a
}

#[test]
fn what_the_editor_deletes_on_opening_is_left_out_and_counted() {
    let empty = |id: &str, kind: &str| typed(rect(id, 5., 5., 0., 0.), kind);
    let mut gone = vec![
        text_element("t1", ""),
        without(text_element("t2", ""), "text"),
        arrow_of("a1", 0.0),
        arrow_of("a2", 0.05),
        empty("a3", "arrow"),
        empty("l1", "line"),
    ];
    for kind in ["rectangle", "ellipse", "diamond", "image", "frame", "magicframe", "iframe", "embeddable", "stickynote"] {
        gone.push(empty(kind, kind));
    }
    gone[2]["width"] = json!(30);
    let mut dot = empty("dot", "freedraw");
    dot["points"] = json!([[0, 0]]);
    let mut spread = empty("spread", "line");
    spread["points"] = json!([[0, 0], [96, 48]]);
    let kept = vec![whole(), arrow_of("a4", 0.2), text_element("t3", " "), rect("w0", 0., 0., 0., 48.), rect("h0", 0., 0., 48., 0.), dot, spread];
    let count = gone.len() as u64;
    let mut elements = kept.clone();
    elements.extend(gone);
    let r = opened(&elements);
    assert_eq!(counted(&r, "empty_element_dropped"), count);
    assert_eq!(shapes(&r), kept.len());
    assert_eq!(r.doc, opened(&kept).doc);
}

#[test]
fn the_repairs_of_an_element_left_out_as_empty_are_silent() {
    let mut bare = without(without(rect("a", 0., 0., 96., 48.), "width"), "height");
    bare["boundElements"] = json!([{"type":"text"}]);
    let r = opened(&[whole(), bare]);
    let mut notes = r.report.notes.clone();
    assert_eq!(notes.remove("scenejson_empty_element_dropped").map(|n| n.count), Some(1));
    assert_eq!(notes, opened(&[whole()]).report.notes);
    assert_eq!(r.doc, opened(&[whole()]).doc);
}

#[test]
fn what_is_left_out_leaves_its_group_its_label_its_bindings_and_its_frame() {
    let grouped = |mut e: Value| {
        e["groupIds"] = json!(["g"]);
        e
    };
    let nothing = |id: &str| rect(id, 50., 50., 0., 0.);
    let mut label = text_element("label", "x");
    label["containerId"] = json!("z");
    let mut arrow = arrow_of("arrow", 96.0);
    arrow["startBinding"] = json!({"elementId":"z","fixedPoint":[0.5,0.5]});
    let frame = typed(rect("f", 0., 0., 0., 0.), "frame");
    let mut member = rect("m", 300., 0., 96., 48.);
    member["frameId"] = json!("f");
    let r =
        opened(&[grouped(rect("a", 0., 0., 96., 48.)), grouped(nothing("z")), grouped(rect("b", 100., 0., 96., 48.)), label, arrow, frame, member]);
    assert_eq!(counted(&r, "empty_element_dropped"), 2);
    assert_eq!(counted(&r, "label_detached"), 1);
    assert_eq!(counted(&r, "binding_unresolved"), 1);
    assert_eq!(counted(&r, "frame_membership_unresolved"), 1);
    assert_eq!(counted(&r, "group_flattened"), 0);
    let top = &r.doc.pages.get(0).unwrap().shapes;
    assert_eq!(top.len(), 4, "the group of two, the label, the arrow and the member");
    assert_eq!(top.get(0).unwrap().children.len(), 2);
}
