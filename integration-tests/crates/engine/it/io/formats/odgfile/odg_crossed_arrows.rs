//! **An arrow of the file that another connector comes to cross is drawn the same when the file is opened again** (in `docs/commands/file.md`). The arrow gets a line jump where it is
//! crossed, which moves nothing else of it: it still ends at the tip of its arrow head. The page here has two boxes with an arrow between them that is glued to neither.

use diacraft_doc::Shape;
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_frame_units::{assert_drawn_again, named};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_drawing, rect};

/// The style of the arrow: a head at its end.
const ARROW: &str = r##"<style:style style:name="arrow" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#cc0000" draw:marker-end="Head" draw:marker-end-width="0.4cm"/></style:style>"##;
const HEAD: &str = r#"<draw:marker draw:name="Head" svg:viewBox="0 0 20 30" svg:d="M10 0l-10 30h20z"/>"#;

/// The ways of the arrow, each across the page between the boxes: a bent one and a slanted one.
const WAYS: [(&str, &str); 2] =
    [("bent", r#"svg:d="M3000 10000h6500v3000h4500""#), ("slanted", r#"draw:type="line" svg:d="M3000 10000l11000 -400""#)];

/// The page with the arrow, and with `more` behind it.
fn drawing(way: &str, more: &str) -> Drawing {
    let mut drawing = Drawing::jumping().common(HEAD);
    drawing.auto.push_str(ARROW);
    let arrow = format!(r#"<draw:connector draw:style-name="arrow" draw:layer="layout" draw:name="Arrow" {way}/>"#);
    drawing.page(&[rect("Top", (6.0, 2.0, 3.0, 2.0), ""), arrow, rect("Bottom", (6.0, 18.0, 3.0, 2.0), ""), more.to_owned()].concat())
}

/// Whether the route of the connector has a line jump: a row past the first that is no straight leg.
fn has_a_jump(connector: &Shape) -> bool {
    let route = connector.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    route.rows.iter().skip(1).any(|row| row.row_type.as_deref() != Some("LineTo"))
}

/// The edit makes another connector cross the arrow, and the file opened again draws the page as the session does.
fn assert_crossed(what: &str, drawing: &Drawing, command: &str, params: impl Fn(&Session) -> Value) {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, drawing);
    let params = params(&s);
    run(&mut s, command, params);
    assert!(has_a_jump(named(s.document().unwrap(), "Arrow")), "{what}: the arrow is crossed");
    assert_drawn_again(&mut s, &dir, what);
}

fn id(s: &Session, name: &str) -> u32 {
    named(s.document().unwrap(), name).id
}

#[test]
fn an_arrow_that_a_new_connector_crosses_is_drawn_again() {
    for (what, way) in WAYS {
        let params = |s: &Session| json!({ "from": { "id": id(s, "Top") }, "to": { "id": id(s, "Bottom") } });
        assert_crossed(what, &drawing(way, ""), "connector.add", params);
    }
}

#[test]
fn an_arrow_that_a_connector_crosses_once_it_is_glued_elsewhere_is_drawn_again() {
    let other = r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="Other" draw:type="line" svg:x1="7.5cm" svg:y1="6cm" svg:x2="12cm" svg:y2="6cm" svg:d="M7500 6000h4500"/>"#;
    for (what, way) in WAYS {
        let params = |s: &Session| json!({ "id": id(s, "Other"), "end": "end", "target": { "id": id(s, "Bottom") } });
        assert_crossed(what, &drawing(way, other), "connector.reconnect", params);
    }
}
