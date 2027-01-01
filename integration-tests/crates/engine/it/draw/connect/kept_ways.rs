//! **A change of the look leaves a file's connectors on the ways the file gave them** (`docs/recalculation.md`): a pass over the whole page keeps an end where the file held it
//! where nothing that the end stands on changed, so nothing is routed.
//!
//! The drawing is made up, by hand from the standard: three rectangles of 3 cm by 2 cm, `a`, `b` and `c`, and three connectors glued between their points that go other ways than the
//! router's, their begins (and the end of the first) 0.01 mm beside the point, as rounded numbers leave them.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, Section, ShapeRef, SheetRef, WriteOrigin};
use diacraft_engine::Session;
use diacraft_engine::draw::connector_path;
use serde_json::{Value, json};

use super::broken_end::{id, number, shape};
use crate::support::odg_build::{Dir, Drawing, open_bytes_in, rect};
use crate::{check_session, run};

const WIRES: [&str; 3] = ["P", "Q", "R"];

/// What a connector is drawn from: the rows of its route, and the numbers of its ends and frame.
type Way = (Section, [f64; 8]);

/// The connector `name` from point `first` of the shape `from` to point `last` of `to`, between the places `ends` (cm from the top left), along the path `d`.
fn wire(name: &str, (from, first): (&str, u32), (to, last): (&str, u32), [x1, y1, x2, y2]: [f64; 4], d: &str) -> String {
    let glue = format!("draw:start-shape=\"{from}\" draw:start-glue-point=\"{first}\" draw:end-shape=\"{to}\" draw:end-glue-point=\"{last}\"");
    let ends = format!("svg:x1=\"{x1}cm\" svg:y1=\"{y1}cm\" svg:x2=\"{x2}cm\" svg:y2=\"{y2}cm\"");
    format!(
        "<draw:connector draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"{name}\" draw:type=\"standard\" {glue} {ends} svg:d=\"{d}\" svg:viewBox=\"0 0 20000 20000\"/>"
    )
}

fn open(dir: &Dir) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    let at = |name: &str, id: &str, x: f64, y: f64| {
        rect(name, (x, y, 3.0, 2.0), "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:id=\"{id}\" "), 1)
    };
    let shapes = [
        at("A", "a", 1.0, 3.0),
        at("B", "b", 10.0, 3.0),
        at("C", "c", 5.5, 8.0),
        wire("P", ("a", 1), ("b", 3), [4.001, 4.0, 10.001, 4.0], "M 4001 4000 h 999 v -2000 h 4000 v 2000 h 1001"),
        wire("Q", ("a", 2), ("c", 3), [2.501, 5.0, 5.5, 9.0], "M 2501 5000 v 6000 h 1999 v -2000 h 1000"),
        wire("R", ("b", 2), ("c", 1), [11.501, 5.0, 8.5, 9.0], "M 11501 5000 v 1000 h 1999 v 3000 h -5000"),
    ];
    open_bytes_in(dir, "a.odg", &Drawing::new().page(&shapes.concat()).bytes())
}

fn ways(s: &Session) -> [Way; 3] {
    WIRES.map(|name| {
        let rows = shape(s, name).sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
        (Section::clone(rows), ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "Angle"].map(|cell| number(s, name, cell)))
    })
}

/// The corners of the paths of the connectors `names` on their page, in paper inches.
fn picture(s: &Session, names: &[&str]) -> Vec<Vec<(f64, f64)>> {
    let doc = s.document().unwrap();
    let page = doc.pages.iter().find(|page| page.shapes.walk().any(|(shape, _)| shape.name_u.as_deref() == names.first().copied())).unwrap().id;
    names.iter().map(|name| connector_path(doc, page, id(s, name)).unwrap().points).collect()
}

/// The drawing but for the time of its last save, which a save writes and Undo leaves.
fn unstamped(s: &Session) -> Document {
    let mut doc = s.document().unwrap().clone();
    Arc::make_mut(&mut doc.props).modified = None;
    doc
}

fn same_picture(now: &[Vec<(f64, f64)>], then: &[Vec<(f64, f64)>]) -> bool {
    let same = |now: &[(f64, f64)], then: &[(f64, f64)]| {
        now.len() == then.len() && now.iter().zip(then).all(|(a, b)| (a.0 - b.0).abs() < 1.0e-3 && (a.1 - b.1).abs() < 1.0e-3)
    };
    now.len() == then.len() && now.iter().zip(then).all(|(now, then)| same(now, then))
}

/// The edits of the look alone, each a list of commands run one after the other.
fn looks(s: &Session) -> Vec<Vec<(&'static str, Value)>> {
    let some = json!([id(s, "A"), id(s, "P")]);
    let theme = || ("theme.apply", json!({ "theme": "tidepool" }));
    vec![
        vec![theme()],
        vec![("theme.apply", json!({ "theme": "fernwood" }))],
        vec![theme(), ("theme.variant", json!({ "variant": 2 }))],
        vec![theme(), ("theme.color_set", json!({ "set": "brine_ledger" }))],
        vec![theme(), ("theme.effects", json!({ "scheme": "cinderglow" }))],
        vec![theme(), ("theme.connectors", json!({ "scheme": "switchback" }))],
        vec![theme(), ("theme.apply", json!({ "theme": "none" }))],
        vec![theme(), ("shape.quick_style", json!({ "ids": some, "row": 2, "column": 3 }))],
        vec![("shape.format", json!({ "ids": some, "fill": "#ff0000" }))],
        vec![("shape.format", json!({ "ids": some, "line": "#0000ff", "weight": 3 }))],
        vec![("text.format", json!({ "ids": some, "color": "#00ff00" }))],
        vec![
            ("layer.add", json!({ "name": "L" })),
            ("layer.assign", json!({ "ids": some, "layers": ["L"] })),
            ("layer.set", json!({ "layer": "L", "color": "#ff00ff" })),
        ],
        vec![("page.add", json!({ "background": true })), ("page.background", json!({ "page": 0, "background": 1 }))],
        vec![("page.design_background", json!({ "design": "brackish-lintel" }))],
    ]
}

/// What is wrong after `look`, on a drawing just opened: a way or the picture changed, Undo gives another drawing, or a saved copy has another picture.
/// Undo is compared before anything is saved, since a save stamps the drawing's record and Undo leaves that; Redo then gives the look back for the saves.
fn wrong(dir: &Dir, look: &[(&'static str, Value)]) -> Vec<String> {
    let mut s = open(dir);
    let (before, held, drawn) = (s.document().unwrap().clone(), ways(&s), picture(&s, &WIRES));
    let mut wrong = Vec::new();
    for (command, params) in look {
        run(&mut s, command, params.clone());
    }
    check_session(&s).unwrap();
    for (name, (now, then)) in WIRES.iter().zip(ways(&s).iter().zip(&held)) {
        if now != then {
            wrong.push(format!("{look:?}: connector {name} is {:?}, it was {:?}", now.1, then.1));
        }
    }
    let mut steps = 0;
    while s.history().is_some_and(|history| history.undo_len() > 0) {
        run(&mut s, "edit.undo", json!({}));
        steps += 1;
    }
    if s.document() != Some(&before) {
        wrong.push(format!("{look:?}: Undo does not give the page back"));
    }
    for _ in 0..steps {
        run(&mut s, "edit.redo", json!({}));
    }
    for name in ["t.odg", "t.vsdx", "t.diacraft"] {
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        let back = picture(&open_bytes_in(dir, &format!("back-{name}"), &dir.read(name)), &WIRES);
        if !same_picture(&back, &drawn) {
            wrong.push(format!("{look:?}: saved as {name}, the paths are {back:?}, they were {drawn:?}"));
        }
    }
    wrong
}

#[test]
fn a_change_of_the_look_alone_leaves_every_way_as_the_file_has_it() {
    let dir = Dir::new();
    let looks = looks(&open(&dir));
    let all: Vec<String> = looks.iter().flat_map(|look| wrong(&Dir::new(), look)).collect();
    assert!(all.is_empty(), "{}", all.join("\n"));
}

/// A glue point of a group, not of a shape: a theme and a saved copy leave the connectors that end on one where the file drew them.
#[test]
fn a_theme_leaves_the_connectors_of_a_groups_own_points_on_their_ways() {
    const ENDING: [&str; 2] = ["P", "Q"];
    let shapes = concat!(
        r#"<draw:g draw:id="set1" draw:name="G"><draw:glue-point draw:id="7" svg:x="-4.442cm" svg:y="5.113cm"/>"#,
        r#"<draw:glue-point draw:id="11" svg:x="0.001cm" svg:y="-0.544cm" draw:align="bottom-left"/>"#,
        r#"<draw:custom-shape svg:width="4.5cm" svg:height="4.945cm" svg:x="7.75cm" svg:y="7.103cm"/></draw:g>"#,
        r#"<draw:connector draw:name="P" svg:x1="5cm" draw:end-shape="set1" draw:end-glue-point="11"/>"#,
        r#"<draw:connector draw:name="Q" svg:x2="5cm" svg:y2="10.5cm" draw:start-shape="set1" draw:start-glue-point="7" svg:d="M8000 12000v500h-3000v-2000"/>"#,
    );
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &Drawing::new().page(shapes).bytes());
    let rows = |s: &Session| ENDING.map(|name| shape(s, name).sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").cloned());
    let (before, held, drawn) = (unstamped(&s), rows(&s), picture(&s, &ENDING));

    run(&mut s, "theme.apply", json!({ "theme": "fernwood", "variant": 1 }));

    check_session(&s).unwrap();
    assert_eq!(rows(&s), held);
    assert!(same_picture(&picture(&s, &ENDING), &drawn), "{:?}, they were {drawn:?}", picture(&s, &ENDING));
    run(&mut s, "file.save_as", json!({ "path": dir.path("t.odg") }));
    let back = picture(&open_bytes_in(&dir, "back.odg", &dir.read("t.odg")), &ENDING);
    assert!(same_picture(&back, &drawn), "saved: {back:?}, they were {drawn:?}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(unstamped(&s), before, "Undo gives the page back");
}

/// Another typeface makes a shape that is as wide as its words wider: the connector at the side that moved is routed to its point. The connector at the bottom middle, which stays where it
/// was as the shape grows about its pin, and the connector that is not glued to the shape keep their ways.
#[test]
fn a_theme_that_widens_a_shape_routes_the_connectors_of_that_shape_alone() {
    let dir = Dir::new();
    let mut s = open(&dir);
    let a = id(&s, "A");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "A shape that grows with its words" }));
    run(&mut s, "sheet.set_cell", json!({ "id": a, "cell": "Width", "formula": "GUARD(TEXTWIDTH(TheText))" }));
    let (held, wide, pin) = (ways(&s), number(&s, "A", "Width"), number(&s, "A", "PinX"));
    run(&mut s, "theme.apply", json!({ "theme": "fernwood" }));
    assert_ne!(number(&s, "A", "Width"), wide, "the theme's face is wider: the fixture");
    assert_eq!(number(&s, "A", "PinX"), pin, "A grows about its pin: the fixture");
    let now = ways(&s);
    assert_ne!(now[0], held[0], "P begins at the right side of A, which moved");
    assert_eq!(now[1], held[1], "Q begins at the bottom middle of A, which is where it was");
    assert_eq!(now[2], held[2], "R is glued to B and C alone");
    assert_eq!(now[0].1[2..4], held[0].1[2..4], "P ends at B, which did not change: its end stays as the file has it");
    check_session(&s).unwrap();
}

/// Takes the saved values out of the cells `names` of the shape `of`, as a file may leave them out.
fn without_values(s: &mut Session, of: &str, names: &[&str]) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let (page_id, at) = (page.id, page.shapes.iter().position(|shape| shape.name_u.as_deref() == Some(of)).unwrap());
    let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page_id), path: vec![u32::try_from(at).unwrap()] });
    s.edit("No saved values", |doc| {
        for name in names {
            let mut cell = doc.sheet_of(&sheet).unwrap().cell(name).unwrap().clone();
            cell.value = None;
            let write = CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing };
            doc.write_cells(&sheet, vec![write]).unwrap();
        }
        Ok(())
    })
    .unwrap();
}

/// A cell the file saved no value in takes the one it works out to. The ends of a connector so saved have their numbers after a theme: the glue points' places. The rows of its way stay.
#[test]
fn a_theme_writes_the_value_that_a_file_did_not_save() {
    const ENDS: [&str; 4] = ["BeginX", "BeginY", "EndX", "EndY"];
    let dir = Dir::new();
    let mut s = open(&dir);
    let held = ways(&s);
    without_values(&mut s, "P", &ENDS);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    for name in ENDS {
        assert!(shape(&s, "P").sheet.cell(name).unwrap().value.is_some(), "{name}");
    }
    assert!((number(&s, "P", "BeginX") - 4.0 / 2.54).abs() < 1.0e-9, "the point is at 4 cm: {}", number(&s, "P", "BeginX"));
    let now = ways(&s);
    assert_eq!(now[0].0, held[0].0, "P keeps the rows of its way");
    assert_eq!(now[1..], held[1..]);
    check_session(&s).unwrap();
}

#[test]
fn a_move_of_a_shape_after_a_theme_still_routes_its_connectors() {
    let dir = Dir::new();
    let mut s = open(&dir);
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let held = ways(&s);
    let b = id(&s, "B");
    run(&mut s, "shape.move", json!({ "ids": [b], "dx": 0, "dy": 1 }));
    let now = ways(&s);
    assert_ne!(now[0], held[0]);
    assert_ne!(now[2], held[2]);
    assert_eq!(now[1], held[1], "Q is glued to A and C alone");
    check_session(&s).unwrap();
}
