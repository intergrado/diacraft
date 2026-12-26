//! **An end glued to a point that its shape does not have** (`docs/commands/connectors.md`, "An end that could not be worked out"): an edit is refused for an end that it broke, and never for one
//! that was broken before it.
//!
//! The drawing is made up, by hand from the standard: two rectangles of 3 cm by 2 cm, `a` and `b`, a connector `C` whose begin names point 4 of `a` (a rectangle has 0 to 3) and whose end
//! names point 3 of `b`, and a second connector `D` glued at its begin to point 2 of `b`.

use diacraft_doc::{Section, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::odg_build::{Dir, Drawing, open_bytes_in, rect};
use crate::{check_session, run};

/// The glue of the connector with the end on a point that `a` does not have.
const BROKEN: &str = r#"draw:start-shape="a" draw:start-glue-point="4" draw:end-shape="b" draw:end-glue-point="3""#;

/// The glue of the second connector.
const SECOND: &str = r#"draw:start-shape="b" draw:start-glue-point="2""#;

/// The edits that break no end, with their parameters.
type Edit = (&'static str, Box<dyn Fn(&Session) -> Value>);

/// A connector of the kind `kind` between (4 cm, 4 cm) and (10 cm, 4 cm) from the top left, glued as `glue` says.
fn connector(name: &str, kind: &str, glue: &str) -> String {
    format!(
        "<draw:connector draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"{name}\" draw:type=\"{kind}\" svg:x1=\"4cm\" svg:y1=\"4cm\" svg:x2=\"10cm\" svg:y2=\"4cm\" {glue}/>"
    )
}

/// The rectangle `name` of 3 cm by 2 cm with the id `id`, its top left at (`x`, 3 cm).
fn shape_at(name: &str, id: &str, x: f64) -> String {
    rect(name, (x, 3.0, 3.0, 2.0), "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:id=\"{id}\" "), 1)
}

/// The two rectangles and `connectors`.
fn drawing(connectors: &[String]) -> Drawing {
    let shapes = [shape_at("A", "a", 1.0), shape_at("B", "b", 10.0), connectors.concat()].concat();
    Drawing::new().page(&shapes)
}

/// The two connectors of the made-up file.
fn two() -> Vec<String> {
    vec![connector("C", "lines", BROKEN), connector("D", "lines", SECOND)]
}

fn open(dir: &Dir, connectors: &[String]) -> Session {
    open_bytes_in(dir, "a.odg", &drawing(connectors).bytes())
}

fn themed(dir: &Dir, connectors: &[String]) -> Session {
    let mut s = open(dir, connectors);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    s
}

/// The shape called `name`, wherever it is: a member of a group too, and on a page after a background page.
pub(super) fn shape<'a>(s: &'a Session, name: &str) -> &'a Shape {
    let mut shapes = s.document().unwrap().pages.iter().flat_map(|page| page.shapes.walk()).map(|(shape, _)| &**shape);
    shapes.find(|shape| shape.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

pub(super) fn id(s: &Session, name: &str) -> u32 {
    shape(s, name).id
}

pub(super) fn number(s: &Session, name: &str, cell: &str) -> f64 {
    shape(s, name).sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| panic!("no number in {name}.{cell}"))
}

fn has_error(s: &Session, name: &str, cell: &str) -> bool {
    shape(s, name).sheet.cell(cell).is_some_and(|c| c.error.is_some())
}

fn route(s: &Session, name: &str) -> Section {
    Section::clone(shape(s, name).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap())
}

/// What the connector of the broken end keeps: the rows of its route and the numbers of its begin.
fn kept(s: &Session) -> (Section, [f64; 2]) {
    (route(s, "C"), [number(s, "C", "BeginX"), number(s, "C", "BeginY")])
}

/// The page's `Connect` rows of the connector `name`: the begin or end cell, the shape and the `ToPart`.
fn glue(s: &Session, name: &str) -> Vec<(String, u32, Option<u32>)> {
    let wanted = id(s, name);
    let page = s.document().unwrap().pages.get(0).unwrap();
    let mut rows: Vec<_> = page
        .connects
        .iter()
        .filter(|c| c.from_sheet == wanted)
        .map(|c| (c.from_cell.as_deref().unwrap_or_default().to_owned(), c.to_sheet, c.to_part))
        .collect();
    rows.sort();
    rows
}

/// The command `id` on a session of the two connectors, with the shapes by their names in `params`: the words of its refusal, or what was wrong after it.
fn tried(dir: &Dir, after_theme: bool, command: &str, params: &dyn Fn(&Session) -> Value) -> Result<(), String> {
    let mut s = if after_theme { themed(dir, &two()) } else { open(dir, &two()) };
    let (before, held) = (kept(&s), glue(&s, "C"));
    let given = params(&s);
    s.execute(command, &given).map_err(|e| format!("{command} {given}: {e}"))?;
    check_session(&s).map_err(|why| format!("{command}: {why}"))?;
    if after_theme && command != "connector.reconnect" {
        let now = kept(&s);
        if now != before {
            return Err(format!("{command}: the connector of the broken end did not keep its route: {before:?} is now {now:?}"));
        }
        if command != "shape.change" && glue(&s, "C") != held {
            return Err(format!("{command}: the glue of the connector of the broken end changed"));
        }
    }
    Ok(())
}

/// The edits that break no end, with their parameters.
fn edits() -> Vec<Edit> {
    let fixed = |command: &'static str, params: Value| -> Edit { (command, Box::new(move |_: &Session| params.clone())) };
    let of = |command: &'static str, names: &'static [&str], params: Value, key: &'static str| -> Edit {
        (
            command,
            Box::new(move |s: &Session| {
                let ids: Vec<u32> = names.iter().map(|n| id(s, n)).collect();
                let mut params = params.clone();
                params[key] = if key == "id" { json!(ids.first()) } else { json!(ids) };
                params
            }),
        )
    };
    vec![
        of("shape.move", &["A"], json!({ "dx": 1, "dy": 0 }), "ids"),
        of("shape.move", &["B"], json!({ "dx": 0, "dy": 1 }), "ids"),
        of("shape.move", &["A", "B"], json!({ "dx": 1, "dy": 1 }), "ids"),
        of("shape.rotate", &["B"], json!({ "by": 30 }), "ids"),
        of("shape.flip", &["B"], json!({ "axis": "horizontal" }), "ids"),
        of("shape.change", &["B"], json!({ "master": "ellipse" }), "ids"),
        of("shape.autospace", &["A", "B"], json!({}), "ids"),
        of("shape.format", &["A", "B"], json!({ "fill": "#ff0000" }), "ids"),
        of("shape.delete", &["D"], json!({}), "ids"),
        of("shape.duplicate", &["A", "B", "C"], json!({}), "ids"),
        fixed("connector.style", json!({ "style": "straight" })),
        of("connector.style", &["C"], json!({ "style": "curved" }), "ids"),
        of("connector.reroute", &["C"], json!({ "mode": "freely" }), "ids"),
        of("connector.reset", &["C"], json!({}), "ids"),
        of("connector.reset", &["C", "D"], json!({}), "ids"),
        fixed("page.relayout", json!({})),
        fixed("page.set_routing", json!({ "style": "straight" })),
        fixed("page.size", json!({ "width": 20, "height": 20 })),
        fixed("page.orientation", json!({ "orientation": "landscape" })),
        fixed("page.setup", json!({})),
        of("sheet.add_row", &["B"], json!({ "section": "Connections" }), "id"),
    ]
}

/// The commands that are refused for no reason of their own, of [`edits`], on a fresh session each.
fn refused(after_theme: bool) -> Vec<String> {
    let dir = Dir::new();
    edits().iter().filter_map(|(command, params)| tried(&dir, after_theme, command, params).err()).collect()
}

#[test]
fn a_theme_is_given_although_an_end_names_a_point_that_its_shape_does_not_have() {
    let dir = Dir::new();
    let mut s = open(&dir, &two());
    let before = s.document().cloned();
    let (broken, second) = (kept(&s), ([number(&s, "D", "BeginX"), number(&s, "D", "BeginY")], route(&s, "D")));
    let frame = ["PinX", "PinY", "Width", "Angle", "EndX", "EndY"].map(|cell| number(&s, "C", cell));
    let links = shape(&s, "C").sheet.links;

    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));

    check_session(&s).unwrap();
    assert_eq!(kept(&s), broken, "the connector of the broken end keeps its route and the place of its begin");
    assert_eq!(["PinX", "PinY", "Width", "Angle", "EndX", "EndY"].map(|cell| number(&s, "C", cell)), frame);
    assert!(has_error(&s, "C", "BeginX") && has_error(&s, "C", "BeginY"), "the glue is not mended");
    assert!(!has_error(&s, "C", "EndX"), "and its other end stands");
    assert_ne!(shape(&s, "C").sheet.links, links, "its look has the theme");
    assert_eq!(shape(&s, "C").sheet.links, shape(&s, "D").sheet.links, "as the other connector has it");
    // A theme moves nothing, so the other connector keeps the way the file gave it too.
    assert_eq!(([number(&s, "D", "BeginX"), number(&s, "D", "BeginY")], route(&s, "D")), second);

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(s.document(), before.as_ref(), "Undo gives the page back");
}

#[test]
fn the_page_with_the_theme_is_saved_as_odg_and_vsdx_and_opens_again() {
    let dir = Dir::new();
    let mut s = themed(&dir, &two());
    let (held, begin) = (glue(&s, "C"), kept(&s).1);
    for name in ["t.odg", "t.vsdx"] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let back = open_bytes_in(&dir, &format!("back-{name}"), &dir.read(name));
        assert_eq!(glue(&back, "C"), held, "{name}");
        let read = [number(&back, "C", "BeginX"), number(&back, "C", "BeginY")];
        assert!((read[0] - begin[0]).abs() < 1.0e-3 && (read[1] - begin[1]).abs() < 1.0e-3, "{name}: {read:?} and {begin:?}");
    }
}

#[test]
fn a_theme_is_given_whichever_point_is_missing_at_whichever_end() {
    let end_missing = r#"draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="7""#;
    let far_point = r#"draw:start-shape="a" draw:start-glue-point="9" draw:end-shape="b" draw:end-glue-point="3""#;
    let both = r#"draw:start-shape="a" draw:start-glue-point="4" draw:end-shape="b" draw:end-glue-point="5""#;
    for (kind, broken) in [("lines", BROKEN), ("standard", BROKEN), ("lines", end_missing), ("lines", far_point), ("lines", both)] {
        let dir = Dir::new();
        let connectors = [connector("C", kind, broken), connector("D", kind, SECOND)];
        let mut s = open(&dir, &connectors);
        let done = s.execute("theme.apply", &json!({ "theme": "tidepool" }));
        assert!(done.is_ok(), "{kind} {broken}: {done:?}");
        check_session(&s).unwrap();
    }
}

#[test]
fn an_edit_that_breaks_no_end_is_made_after_a_theme() {
    let refused = refused(true);
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

#[test]
fn an_edit_that_breaks_no_end_is_made_before_one() {
    let refused = refused(false);
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}

#[test]
fn a_copy_of_the_broken_connector_and_a_later_edit_are_made() {
    let dir = Dir::new();
    let mut s = themed(&dir, &two());
    let ids = [id(&s, "A"), id(&s, "B"), id(&s, "C")];
    let answer = run(&mut s, "shape.duplicate", json!({ "ids": ids }));
    let copies: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).filter(|i| *i > id(&s, "D")).collect();
    assert_eq!(copies.len(), 3, "{answer}");
    run(&mut s, "shape.move", json!({ "ids": copies, "dx": 0, "dy": 1 }));
    check_session(&s).unwrap();
}

#[test]
fn another_variant_of_the_theme_is_given() {
    let dir = Dir::new();
    let mut s = themed(&dir, &two());
    let before = kept(&s);
    run(&mut s, "theme.variant", json!({ "variant": 2 }));
    check_session(&s).unwrap();
    assert_eq!(kept(&s), before);
}

#[test]
fn the_broken_connector_is_copied_and_pasted_with_and_without_the_shape_at_its_good_end() {
    for (command, names) in
        [("edit.paste", &["A", "B", "C"][..]), ("edit.paste", &["A", "C"][..]), ("edit.paste", &["C"][..]), ("shape.duplicate", &["A", "C"][..])]
    {
        let dir = Dir::new();
        let mut s = themed(&dir, &two());
        let ids: Vec<u32> = names.iter().map(|name| id(&s, name)).collect();
        let done = if command == "edit.paste" {
            run(&mut s, "edit.copy", json!({ "ids": ids }));
            s.execute(command, &json!({}))
        } else {
            s.execute(command, &json!({ "ids": ids }))
        };
        let done = done.unwrap_or_else(|e| panic!("{command} {names:?}: {e}"));
        assert_eq!(done["ids"].as_array().map(Vec::len), Some(names.len()), "{command} {names:?}: {done}");
        check_session(&s).unwrap();
        let moved = s.execute("shape.move", &json!({ "ids": done["ids"], "dx": 0, "dy": 1 }));
        assert!(moved.is_ok(), "{command} {names:?}: {moved:?}");
    }
}

#[test]
fn a_group_with_the_broken_connector_takes_a_theme_and_is_taken_apart() {
    let dir = Dir::new();
    let shapes = [shape_at("A", "a", 1.0), shape_at("B", "b", 10.0), two().concat()].concat();
    let group = format!("<draw:g draw:name=\"G\" draw:layer=\"layout\">{shapes}</draw:g>");
    let mut s = open_bytes_in(&dir, "g.odg", &Drawing::new().page(&group).bytes());
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let group = id(&s, "G");
    run(&mut s, "shape.move", json!({ "ids": [group], "dx": 1, "dy": 0 }));
    run(&mut s, "shape.ungroup", json!({ "ids": [group] }));
    let b = id(&s, "B");
    run(&mut s, "shape.move", json!({ "ids": [b], "dx": 0, "dy": 1 }));
    check_session(&s).unwrap();
}

#[test]
fn reconnecting_the_broken_end_mends_the_connector() {
    let dir = Dir::new();
    let mut s = themed(&dir, &two());
    let (c, a) = (id(&s, "C"), id(&s, "A"));
    let before = kept(&s);
    run(&mut s, "connector.reconnect", json!({ "id": c, "end": "begin", "target": { "id": a, "point": 3 } }));
    assert!(!has_error(&s, "C", "BeginX") && !has_error(&s, "C", "BeginY"));
    assert_ne!(kept(&s), before, "and it is routed again");
    check_session(&s).unwrap();
}

/// A point added to `a` is the point that the end names: the end is mended, and the connector takes its glue again.
#[test]
fn a_point_that_is_added_to_the_shape_mends_the_end() {
    let dir = Dir::new();
    let mut s = themed(&dir, &two());
    let held = glue(&s, "C");
    let given = id(&s, "A");

    run(&mut s, "sheet.add_row", json!({ "section": "Connections", "id": given }));

    check_session(&s).unwrap();
    assert!(!has_error(&s, "C", "BeginX") && !has_error(&s, "C", "BeginY"), "the end can be worked out");
    assert_eq!(glue(&s, "C"), held, "its glue is as it was");
}

/// An end that an edit breaks, by a formula typed on its cell, is refused in words and nothing changes: on a connector whose other end was broken before too.
#[test]
fn an_edit_that_breaks_an_end_is_refused() {
    let whole = [connector("C", "lines", &BROKEN.replace("\"4\"", "\"1\"")), connector("D", "lines", SECOND)];
    for (connectors, after_theme, name, cell) in [
        (two(), false, "C", "EndX"),
        (two(), true, "C", "EndX"),
        (two(), true, "D", "BeginX"),
        (whole.to_vec(), false, "C", "BeginX"),
        (whole.to_vec(), true, "C", "BeginX"),
    ] {
        let dir = Dir::new();
        let mut s = if after_theme { themed(&dir, &connectors) } else { open(&dir, &connectors) };
        let (before, target) = (s.document().cloned(), id(&s, name));
        let refused = s.execute("sheet.set_cell", &json!({ "id": target, "cell": cell, "formula": "1/0" }));
        let words = refused.unwrap_err().to_string();
        assert!(words.contains(&format!("the ends of connector {target} could not be worked out")), "{name}.{cell} {after_theme}: {words}");
        assert_eq!(s.document(), before.as_ref());
    }
}
