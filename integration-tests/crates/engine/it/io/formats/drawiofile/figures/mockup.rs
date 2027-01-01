//! The anchor and the rounded rectangle of draw.io's form mock-ups: counted as drawn and not as stand-ins, saved by their names, and the rounded
//! rectangle with its `rSize` from `Rounding` even when that is 0.

use serde_json::json;

use super::round_trip::{first_shape, own_geometry};
use crate::io::formats::drawiofile::drawio_library::{cases, cell_of, counted, file_of, lab, named, number, opened, saved, text, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, style_of};
use crate::{check_session, run};

const ANCHOR: &str = "mxgraph.mockup.forms.anchor";
const RRECT: &str = "mxgraph.mockup.forms.rrect";
const DRAWN: &str = "drawio_library_shape_drawn";
const APPROXIMATED: &str = "drawio_shape_approximated";

fn drawing(style: &str, w: f64, h: f64) -> Vec<u8> {
    file_of(&lab("a", style, "EH", 100.0, 100.0, w, h))
}

#[test]
fn the_anchor_draws_its_label_alone_and_goes_back_by_its_name() {
    for style in [
        "strokeColor=none;shape=mxgraph.mockup.forms.anchor;align=left;html=1;",
        "shape=mxgraph.mockup.forms.anchor;html=1;",
        "fillColor=#66bbff;strokeColor=#ff0000;shape=mxgraph.mockup.forms.anchor;html=1;",
    ] {
        let (s, _dir, result) = opened("form.drawio", &drawing(style, 100.0, 30.0));
        let doc = s.document().unwrap();
        let first = named(doc);
        assert_eq!(first.len(), 1, "{style}");
        let shape = &first[0];
        assert_eq!(user(shape, "drawio_shape").as_deref(), Some(ANCHOR), "{style}");
        assert_eq!(user(shape, "drawio_library_values"), None, "{style}");
        assert!(own_geometry(shape).is_empty(), "{style}: no Geometry section");
        assert_eq!(text(shape), "EH", "{style}: the label alone");
        assert_eq!(counted(&result, DRAWN), Some(1), "{style}");
        assert_eq!(cases(&result, DRAWN), vec![format!("{ANCHOR} 1")], "{style}");
        assert_eq!(counted(&result, APPROXIMATED), None, "{style}");
        let (xml, cell) = (saved(doc), cell_of(doc));
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(ANCHOR), "{style}: {written}");
        assert_eq!(key_of(&xml, &cell, "rSize"), None, "{style}: {written}");
        assert!(!written.contains("stencil("), "{style}: {written}");
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{style}");
        assert!(own_geometry(&again[0]).is_empty(), "{style}: still no Geometry section");
        assert_eq!(text(&again[0]), "EH", "{style}: its label");
        assert_eq!(saved(&back), xml, "{style}: the same bytes");
        assert_eq!(check_session(&s), Ok(()), "{style}");
    }
}

#[test]
fn the_rrect_is_a_box_rounded_by_r_size_and_goes_back_by_its_name() {
    for (style, (w, h), r_size, radius, values) in [
        ("shape=mxgraph.mockup.forms.rrect;rSize=5;strokeColor=none;fillColor=#66bbff;html=1;", (100.0, 30.0), "5", 0.05, Some("rSize=5")),
        ("shape=mxgraph.mockup.forms.rrect;rSize=0;html=1;", (100.0, 30.0), "0", 0.0, Some("rSize=0")),
        ("shape=mxgraph.mockup.forms.rrect;html=1;", (100.0, 30.0), "10", 0.1, None),
        ("shape=mxgraph.mockup.forms.rrect;rSize=40;html=1;", (100.0, 60.0), "40", 0.4, Some("rSize=40")),
    ] {
        let (s, _dir, result) = opened("form.drawio", &drawing(style, w, h));
        let doc = s.document().unwrap();
        let first = named(doc);
        assert_eq!(first.len(), 1, "{style}");
        let shape = &first[0];
        assert_eq!(user(shape, "drawio_shape").as_deref(), Some(RRECT), "{style}");
        assert_eq!(user(shape, "drawio_library_values").as_deref(), values, "{style}");
        assert!((number(shape, "Rounding") - radius).abs() < 1e-9, "{style}: Rounding {radius} inch");
        assert_eq!(text(shape), "EH", "{style}");
        assert_eq!(counted(&result, DRAWN), Some(1), "{style}");
        assert_eq!(cases(&result, DRAWN), vec![format!("{RRECT} 1")], "{style}");
        assert_eq!(counted(&result, APPROXIMATED), None, "{style}");
        let (xml, cell) = (saved(doc), cell_of(doc));
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(RRECT), "{style}: {written}");
        assert_eq!(key_of(&xml, &cell, "rSize").as_deref(), Some(r_size), "{style}: {written}");
        assert_eq!(written.matches("rSize=").count(), 1, "{style}: once: {written}");
        assert_eq!(key_of(&xml, &cell, "rounded"), None, "{style}: {written}");
        assert_eq!(key_of(&xml, &cell, "arcSize"), None, "{style}: {written}");
        assert!(!written.contains("stencil("), "{style}: {written}");
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{style}");
        assert!((number(&again[0], "Rounding") - radius).abs() < 1e-9, "{style}: Rounding again");
        assert_eq!(own_geometry(&again[0]), own_geometry(shape), "{style}: the same outline");
        assert_eq!(saved(&back), xml, "{style}: the same bytes");
        assert_eq!(check_session(&s), Ok(()), "{style}");
    }
    let (mut s, _dir, _) =
        opened("form.drawio", &drawing("shape=mxgraph.mockup.forms.rrect;rSize=5;strokeColor=none;fillColor=#66bbff;html=1;", 100.0, 30.0));
    let (id, page) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": page, "cell": "Rounding", "formula": "0.08"}));
    let doc = s.document().unwrap();
    let (xml, cell) = (saved(doc), cell_of(doc));
    let written = style_of(&xml, &cell);
    assert_eq!(key_of(&xml, &cell, "rSize").as_deref(), Some("8"), "Rounding 0.08: {written}");
    assert_eq!(key_of(&xml, &cell, "rounded"), None, "Rounding 0.08: {written}");
    assert_eq!(key_of(&xml, &cell, "arcSize"), None, "Rounding 0.08: {written}");
    let back = reopen(&xml);
    assert!((number(&named(&back)[0], "Rounding") - 0.08).abs() < 1e-9, "Rounding read back");
    assert_eq!(saved(&back), xml, "the same bytes");
}

#[test]
fn a_mockup_form_that_turns_or_holds_members_is_saved_by_its_name() {
    for name in [ANCHOR, RRECT] {
        let style = format!("shape={name};direction=south;html=1;");
        let (s, _dir, _) = opened("form.drawio", &drawing(&style, 100.0, 30.0));
        let doc = s.document().unwrap();
        let first = named(doc);
        assert_eq!(first.len(), 1, "{name} turned");
        let (xml, cell) = (saved(doc), cell_of(doc));
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{name} turned: {written}");
        assert_eq!(key_of(&xml, &cell, "direction").as_deref(), Some("south"), "{name} turned: {written}");
        if name == RRECT {
            assert_eq!(key_of(&xml, &cell, "rSize").as_deref(), Some("10"), "{name} turned: {written}");
        }
        let back = reopen(&xml);
        let again = named(&back);
        assert_eq!(again.len(), 1, "{name} turned");
        assert_eq!(own_geometry(&again[0]), own_geometry(&first[0]), "{name} turned: the same outline");
    }
    let member = "<mxCell id=\"m\" value=\"in\" style=\"rounded=0;\" vertex=\"1\" parent=\"a\"><mxGeometry x=\"30\" y=\"40\" width=\"40\" height=\"20\" as=\"geometry\"/></mxCell>";
    for name in [ANCHOR, RRECT] {
        let style = format!("shape={name};fillColor=strokeColor;html=1;container=1;");
        let holder = lab("a", &style, "Text", 100.0, 100.0, 120.0, 80.0);
        let first = reopen(&String::from_utf8(file_of(&format!("{holder}{member}"))).unwrap());
        let before = named(&first);
        assert_eq!(before.len(), 1, "{name} with a member");
        let cell = format!("s{}", before[0].id);
        let xml = saved(&first);
        let written = style_of(&xml, &cell);
        assert_eq!(key_of(&xml, &cell, "shape").as_deref(), Some(name), "{name} with a member: {written}");
        if name == RRECT {
            assert_eq!(key_of(&xml, &cell, "rSize").as_deref(), Some("10"), "{name} with a member: {written}");
        }
        let after = named(&reopen(&xml));
        assert_eq!(after[0].children.iter().count(), 1, "{name}: with its member");
        assert_eq!(own_geometry(&after[0]), own_geometry(&before[0]), "{name}: the same outline");
    }
}
