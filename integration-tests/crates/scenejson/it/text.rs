use super::support::*;
use diacraft_scenejson::{Limits, read};
use serde_json::json;
fn label() -> serde_json::Value {
    let mut e = rect("t", 0., 0., 96., 48.);
    e["type"] = json!("text");
    e["text"] = json!("Hello\n世界");
    e
}
#[test]
fn unicode_breaks_and_pose_survive() {
    let r = read(&encoded(&[label()]), &Limits::default()).unwrap();
    let s = r.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(format!("{:?}", s.text).contains("世界"));
    assert_eq!(number(&r.doc, 1, "VerticalAlign"), 0.);
    assert_eq!(number(&r.doc, 1, "PinX"), 0.75);
}
#[test]
fn source_units_become_points() {
    let mut e = label();
    e["fontSize"] = json!(20);
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let sheet = &r.doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet;
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "Character").unwrap();
    let c = section.rows.first().unwrap().cells.get("Size").unwrap();
    assert!((c.value.as_ref().unwrap().number().unwrap() * 72. - 15.).abs() < 1e-7);
}
#[test]
fn invalid_style_gets_reported_default() {
    let mut e = label();
    e["fontSize"] = json!(-5);
    e["opacity"] = json!("oops");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(number(&r.doc, 1, "LineColorTrans"), 0.);
    assert_eq!(r.report.notes["scenejson_style_defaulted"].count, 2);
}
#[test]
fn camera_does_not_change_geometry() {
    let data = encoded(&[label()]);
    let mut root: serde_json::Value = serde_json::from_slice(&data).unwrap();
    root["appState"] = json!({"zoom":{"value":9},"scrollX":-9999,"scrollY":123});
    let a = read(&data, &Limits::default()).unwrap();
    let b = read(&serde_json::to_vec(&root).unwrap(), &Limits::default()).unwrap();
    assert_eq!(a.doc, b.doc);
}
#[test]
fn defaults_are_counted_once_per_source_value() {
    let mut e = label();
    e["fontFamily"] = json!(999);
    e["strokeColor"] = json!("invalid");
    let r = read(&encoded(&[e]), &Limits::default()).unwrap();
    assert_eq!(r.report.notes["scenejson_font_substituted"].count, 1);
    assert_eq!(r.report.notes["scenejson_style_defaulted"].count, 1);
}
#[test]
fn supported_text_cells_survive_reevaluation() {
    let mut r = read(&encoded(&[label()]), &Limits::default()).unwrap();
    let before = r.doc.pages.clone();
    let report = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert!(!report.budget_exhausted && !report.memory_exhausted);
    assert_eq!(r.doc.pages, before);
}

fn formula<'a>(r: &'a diacraft_scenejson::Read, at: usize, name: &str) -> Option<&'a str> {
    r.doc.pages.get(0).unwrap().shapes.get(at).unwrap().sheet.cells.get(name).and_then(|cell| cell.formula.text())
}

/// A text with `autoResize` true or left out never wraps. Its block is as wide as its longest line and no narrower than
/// its element, and the side that `textAlign` names stays in place.
#[test]
fn a_text_that_resizes_itself_has_a_block_as_wide_as_its_words() {
    for (align, side) in [("left", "0"), ("center", "0.5"), ("right", "1")] {
        for resizes in [Some(true), None] {
            let mut e = label();
            e["textAlign"] = json!(align);
            if let Some(resizes) = resizes {
                e["autoResize"] = json!(resizes);
            }
            let r = read(&encoded(&[e]), &Limits::default()).unwrap();
            assert_eq!(formula(&r, 0, "TxtWidth"), Some("MAX(Width,TEXTWIDTH(TheText))"), "{align} {resizes:?}");
            assert_eq!(formula(&r, 0, "TxtPinX"), Some(format!("Width*{side}").as_str()), "{align} {resizes:?}");
            assert_eq!(formula(&r, 0, "TxtLocPinX"), Some(format!("TxtWidth*{side}").as_str()), "{align} {resizes:?}");
        }
    }
}

/// The lines of a text with a fixed width and of a label stay as the file has them: the block is as wide as the words, but no
/// more than 15 per cent wider than the element. A free text holds it at the side that `textAlign` names, a label at its middle.
#[test]
fn a_text_with_a_width_of_its_own_and_a_label_take_a_bounded_block() {
    let bounded = Some("MAX(Width,MIN(TEXTWIDTH(TheText),Width*1.15))");
    let mut fixed = label();
    fixed["autoResize"] = json!(false);
    fixed["textAlign"] = json!("right");
    let r = read(&encoded(&[fixed]), &Limits::default()).unwrap();
    assert_eq!(formula(&r, 0, "TxtWidth"), bounded, "a width of its own");
    assert_eq!(formula(&r, 0, "TxtPinX"), Some("Width*1"));
    assert_eq!(formula(&r, 0, "TxtLocPinX"), Some("TxtWidth*1"));
    let mut named = label();
    named["containerId"] = json!("box");
    let mut listing = rect("box", 0., 0., 200., 100.);
    listing["boundElements"] = json!([{"id": "t", "type": "text"}]);
    let mut on_arrow = rect("box", 0., 0., 200., 0.);
    on_arrow["type"] = json!("arrow");
    on_arrow["points"] = json!([[0, 0], [200, 0]]);
    for owner in [(rect("box", 0., 0., 200., 100.), named.clone()), (listing, label()), (on_arrow, named)] {
        let r = read(&encoded(&[owner.0, owner.1]), &Limits::default()).unwrap();
        assert_eq!(formula(&r, 1, "TxtWidth"), bounded, "a label");
        assert_eq!(formula(&r, 1, "TxtPinX"), Some("Width*0.5"), "a label is held at its middle");
    }
}

/// A line wider than its element makes the block wider and not the line break: the right side stays where `textAlign` is right.
#[test]
fn a_line_wider_than_its_element_grows_the_block_from_the_side_it_is_aligned_to() {
    let mut e = rect("t", 0., 0., 10., 25.);
    e["type"] = json!("text");
    e["text"] = json!("A line of words that is far wider than its box");
    e["textAlign"] = json!("right");
    let mut r = read(&encoded(&[e]), &Limits::default()).unwrap();
    let done = diacraft_calc::commit(&mut r.doc, &Default::default(), Default::default());
    assert_eq!(done.skipped, 0);
    let (width, block) = (number(&r.doc, 1, "Width"), number(&r.doc, 1, "TxtWidth"));
    assert!(block > 2. * width, "{block} and {width}");
    assert!((number(&r.doc, 1, "TxtPinX") - number(&r.doc, 1, "TxtLocPinX") + block - width).abs() < 1e-8);
}
