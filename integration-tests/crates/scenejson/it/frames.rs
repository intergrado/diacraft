use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::{Value, json};
fn frame() -> Value {
    let mut e = rect("frame", 0., 0., 96., 96.);
    e["type"] = json!("frame");
    e["name"] = json!("Original frame");
    e
}
fn child() -> Value {
    let mut e = rect("child", 192., 192., 48., 48.);
    e["frameId"] = json!("frame");
    e
}
#[test]
fn outside_children_are_not_lost() {
    let r = read(&encoded(&[child(), frame()]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_frame_clipping_approximated"].count, 1);
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().children.len(), 2);
    assert!(page_number(&r.doc, "PageWidth") > 2.5);
}
#[test]
fn crossing_arrow_is_not_clipped() {
    let mut e = rect("crossing", -96., 48., 288., 0.);
    e["type"] = json!("arrow");
    e["points"] = json!([[0, 0], [288, 0]]);
    e["frameId"] = json!("frame");
    let r = read(&encoded(&[frame(), e]), &Limits::default()).unwrap();
    let rr = r.doc.find_shape(diacraft_doc::Owner::Page(1), 2).unwrap();
    assert_eq!(cell(&r.doc.shape(&rr).unwrap().sheet, "Width"), 3.);
    assert_eq!(r.report.notes["scenejson_frame_clipping_approximated"].count, 1);
}
#[test]
fn flattening_keeps_stacking() {
    let r = read(&encoded(&[child(), rect("interleave", 0., 0., 10., 10.), frame()]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect::<Vec<_>>(), [1, 2, 3]);
    assert_eq!(r.report.notes["scenejson_frame_coupling_approximated"].count, 1);
}
#[test]
fn name_and_boundary_survive() {
    let r = read(&encoded(&[frame()]), &Limits::default()).unwrap();
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(format!("{:?}", s.text).contains("Original frame"));
    assert_eq!(s.sheet.sections.iter().find(|g| g.name.as_str() == "Geometry").unwrap().rows.len(), 5);
    assert!(!r.report.notes.contains_key("scenejson_element_approximated"));
}
#[test]
fn embeds_are_inert() {
    let mut e = rect("embed", 0., 0., 96., 96.);
    e["type"] = json!("embeddable");
    e["text"] = json!("Visible source text");
    e["link"] = json!("javascript:alert(1)");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(format!("{:?}", s.text).contains("Visible source text"));
    assert!(s.foreign.is_none());
    assert_eq!(r.report.notes["scenejson_element_approximated"].count, 1);
    assert_eq!(r.report.notes["scenejson_link_dropped"].count, 1);
}
#[test]
fn background_uses_a_background_page() {
    let mut value: Value = serde_json::from_slice(&encoded(&[rect("a", 0., 0., 96., 96.)])).unwrap();
    value["appState"] = json!({"viewBackgroundColor":"#123456","zoom":{"value":100},"scrollX":999});
    let r = read(&serde_json::to_vec(&value).unwrap(), &Limits::default()).unwrap();
    let page = r.doc.pages.get(0).unwrap();
    assert_eq!(page.shapes.len(), 1);
    assert_eq!(r.doc.background_chain(page.id).len(), 1);
    let back = r.doc.background_chain(page.id)[0];
    assert!(back.background);
    assert_eq!(back.shapes.get(0).unwrap().sheet.cells.get("FillForegnd").unwrap().value.as_ref().unwrap().text(), "#123456");
}
#[test]
fn a_ring_of_frames_loses_the_reference_that_closes_it() {
    let mut a = frame();
    a["frameId"] = json!("b");
    let mut z = frame();
    z["id"] = json!("b");
    z["frameId"] = json!("frame");
    let r = read(&encoded(&[a.clone(), z.clone()]), &Limits::default()).unwrap();
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 2);
    assert_eq!(r.report.notes["scenejson_frame_membership_unresolved"].count, 1);
    // The second frame's reference closes the ring: the file reads as if it named no frame.
    z.as_object_mut().unwrap().remove("frameId");
    assert_eq!(r.doc, read(&encoded(&[a, z]), &Limits::default()).unwrap().doc);
}
#[test]
fn a_frame_in_itself_loses_the_reference() {
    let mut a = frame();
    a["frameId"] = json!("frame");
    let r = read(&encoded(&[a, child()]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_frame_membership_unresolved"].count, 1);
    assert_eq!(r.doc.pages.get(0).unwrap().shapes.len(), 1);
}
#[test]
fn frames_past_the_depth_limit_still_refuse() {
    let chain: Vec<Value> = (0..4)
        .map(|i| {
            let mut f = frame();
            f["id"] = json!(format!("f{i}"));
            if i > 0 {
                f["frameId"] = json!(format!("f{}", i - 1));
            }
            f
        })
        .collect();
    let limits = Limits { max_group_depth: 3, ..Default::default() };
    let e = read(&encoded(&chain), &limits).err().unwrap();
    assert!(e.words.contains("depth"), "{e}");
}
#[test]
fn bitmap_opacity_difference_is_disclosed() {
    let mut e = super::images::image("a", "pic");
    e["opacity"] = json!(50);
    let r = read(&super::images::scene(&[e], &super::images::png(), "image/png"), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_image_opacity_approximated"].count, 1);
}

#[test]
fn background_follows_the_foreground_page_size() {
    let mut v: Value = serde_json::from_slice(&encoded(&[rect("a", 0., 0., 96., 96.)])).unwrap();
    v["appState"] = json!({"viewBackgroundColor":"#123456"});
    let mut r = read(&serde_json::to_vec(&v).unwrap(), &Limits::default()).unwrap();
    for (name, value) in [("PageWidth", "2.5"), ("PageHeight", "3.5")] {
        r.doc
            .write_cell(
                &diacraft_doc::SheetRef::Page(1),
                &diacraft_doc::CellAddr::direct(name),
                diacraft_doc::CellEdit::Value(diacraft_doc::Value::from_text(value)),
                diacraft_doc::WriteOrigin::Automation,
            )
            .unwrap();
    }
    diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    let sheet = &r.doc.background_chain(1)[0].shapes.get(0).unwrap().sheet;
    assert_eq!(cell(sheet, "Width"), 2.5);
    assert_eq!(cell(sheet, "Height"), 3.5);
    assert_eq!(cell(sheet, "PinX"), 1.25);
    assert_eq!(cell(sheet, "PinY"), 1.75);
}
