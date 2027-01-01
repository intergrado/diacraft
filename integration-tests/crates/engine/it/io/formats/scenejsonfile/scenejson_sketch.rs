//! A scene drawn by hand, opened or pasted, is drawn sketched, and its hand faces in the handwriting face.

use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, CellName, Document, Owner, RowKey, SectionKey, Shape, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::external::Kind;
use diacraft_engine::{EngineError, Session};
use diacraft_render::{Limits, Renderer, SkipKind};
use diacraft_svg::{Exported, SvgOptions};
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::io::formats::drawiofile::drawio_paste::{paste, shapes_of};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// A session with the scene of `elements` opened, and the answer to the open.
fn opened(dir: &Dir, name: &str, elements: &[Value]) -> (Session, Value) {
    let path = dir.write(name, &encoded(elements));
    let mut s = Session::new();
    let answer = run(&mut s, "file.open", json!({"path": path}));
    (s, answer)
}

fn first(d: &Document) -> Arc<Shape> {
    d.pages.get(0).unwrap().shapes.get(0).unwrap().clone()
}

/// The number `shape` holds in `cell`, or `None` for no such cell.
fn number(shape: &Shape, cell: &str) -> Option<f64> {
    shape.sheet.cells.get(cell)?.value.as_ref()?.number()
}

fn with(mut e: Value, fields: &[(&str, Value)]) -> Value {
    for (key, value) in fields {
        e[*key] = value.clone();
    }
    e
}

fn page_drawn(d: &Document, limits: Option<Limits>) -> Exported {
    diacraft_engine::measure::use_bundled_fonts();
    let mut renderer = Renderer::with_shared_fonts(diacraft_engine::measure::renderer_fonts());
    let page = d.pages.get(0).unwrap().id;
    let options = SvgOptions::default();
    match limits {
        Some(limits) => diacraft_svg::export_page_within(&mut renderer, d, page, &options, limits),
        None => diacraft_svg::export_page(&mut renderer, d, page, &options),
    }
    .expect("the SVG is written")
}

/// The `d` of every path of a drawn page, in the order drawn.
fn outlines(made: Exported) -> Vec<String> {
    let text = String::from_utf8(made.bytes).expect("an SVG is text");
    text.match_indices(" d=\"").filter_map(|(at, key)| text.get(at + key.len()..)?.split('"').next().map(str::to_owned)).collect()
}

/// The outlines of the first page.
fn paths(d: &Document) -> Vec<String> {
    outlines(page_drawn(d, None))
}

#[test]
fn an_opened_sketch_is_drawn_by_hand_and_alike_on_a_second_open() {
    let dir = Dir::new();
    let box_ = |roughness: u8| with(rect("a", 0., 0., 192., 96.), &[("roughness", json!(roughness)), ("seed", json!(70_000))]);
    let (sketched, _) = opened(&dir, "sketched.excalidraw", &[box_(1)]);
    let (clean, _) = opened(&dir, "clean.excalidraw", &[box_(0)]);
    let (drawn, plain) = (paths(doc(&sketched)), paths(doc(&clean)));
    // A clean rectangle is straight lines; a sketched one is curves through moved points.
    assert!(!plain.is_empty() && plain.iter().all(|path| !path.contains('C')), "{plain:?}");
    assert!(drawn.len() == plain.len() && drawn.iter().any(|path| path.contains('C')), "{drawn:?}");
    let (again, _) = opened(&dir, "sketched.excalidraw", &[box_(1)]);
    assert_eq!(paths(doc(&again)), drawn);
}

/// The reader writes the cells itself, for it does not know the engine: what it writes is what `shape.sketch` writes on the same rectangle, but for how far the
/// points move, which is chosen for a scene.
#[test]
fn the_readers_defaults_are_those_of_shape_sketch() {
    let dir = Dir::new();
    let (opened_sketched, _) = opened(&dir, "sketched.excalidraw", &[with(rect("a", 0., 0., 96., 48.), &[("roughness", json!(1))])]);
    let (mut s, _) = opened(&dir, "clean.excalidraw", &[with(rect("a", 0., 0., 96., 48.), &[("roughness", json!(0))])]);
    let (page, id) = (doc(&s).pages.get(0).unwrap().id, first(doc(&s)).id);
    run(&mut s, "shape.sketch", json!({"page": page, "ids": [id], "on": true}));
    for cell in ["SketchEnabled", "SketchFillChange", "SketchLineWeight"] {
        assert_eq!(number(&first(doc(&opened_sketched)), cell), number(&first(doc(&s)), cell), "{cell}");
    }
    let moves = |d: &Document| ["SketchAmount", "SketchLineChange"].map(|cell| number(&first(d), cell));
    assert_eq!((moves(doc(&opened_sketched)), moves(doc(&s))), ([Some(8.), Some(0.1)], [Some(5.), Some(0.2)]));
}

/// A line of `segments` pieces, each 10 px long, turning a corner at each.
fn teeth(segments: usize) -> Vec<[usize; 2]> {
    (0..=segments).map(|at| [at * 6, (at % 2) * 8]).collect()
}

/// The import counts exactly the lines the drawing draws plain for their points.
#[test]
fn the_import_counts_the_line_the_drawing_draws_plain() {
    let dir = Dir::new();
    let line = |segments: usize, filled: bool, roughness: u8| {
        let mut points = teeth(segments);
        let mut fields = vec![("type", json!("line")), ("roughness", json!(roughness))];
        if filled {
            points.push([0, 0]);
            fields.push(("backgroundColor", json!("#a5d8ff")));
        }
        fields.push(("points", json!(points)));
        with(rect("a", 0., 0., 96., 48.), &fields)
    };
    // The outline alone takes 280 pieces of 10 points each, and with a fill outline beside it 140, one of them back to the start.
    for (segments, filled, past) in [(280, false, false), (281, false, true), (139, true, false), (140, true, true)] {
        let (s, answer) = opened(&dir, "line.excalidraw", &[line(segments, filled, 1)]);
        let (clean, _) = opened(&dir, "clean.excalidraw", &[line(segments, filled, 0)]);
        let noted = answer["imported"]["notes"].as_array().unwrap().iter().any(|n| n["class"] == "scenejson_sketch_approximated");
        assert_eq!(noted, past, "{segments} {filled}");
        assert_eq!(paths(doc(&s)) == paths(doc(&clean)), past, "{segments} {filled}");
    }
}

/// The width the first shape's text is measured at, inches.
fn text_width(d: &Document) -> f64 {
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(d.pages.get(0).unwrap().id), first(d).id).unwrap());
    let options = diacraft_calc::EvalOptions::default();
    let done = diacraft_calc::evaluate_text_with(d, &sheet, None, "TEXTWIDTH(TheText)", &options, &diacraft_calc::Budget::default());
    match done.result {
        diacraft_calc::EvalResult::Value(diacraft_calc::Value::Number(q)) => q.stored,
        other => panic!("{other:?}"),
    }
}

/// The first shape's text set in `face`.
fn in_face(s: &mut Session, face: &str) {
    s.edit("test: a face", |d: &mut Document| {
        let page = d.pages.get(0).unwrap().id;
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(page), first(d).id).unwrap());
        let font = CellAddr { section: Some(SectionKey::new("Character", None)), row: Some(RowKey::Ix(0)), cell: CellName::new("Font") };
        d.write_cell(&sheet, &font, CellEdit::Value(CellValue::from_text(face)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// A hand face the machine lacks is drawn and measured in the handwriting face, its name kept for a save.
#[test]
fn a_text_in_a_hand_face_is_measured_in_the_handwriting_face() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let words = "The quick brown fox jumps over the lazy dog";
    for (family, name) in [(1, "Virgil"), (5, "Excalifont")] {
        let text = with(rect("t", 0., 0., 400., 25.), &[("type", json!("text")), ("text", json!(words)), ("fontFamily", json!(family))]);
        let (mut s, _) = opened(&dir, "text.excalidraw", &[text]);
        let row = first(doc(&s)).sheet.sections.iter().find(|section| section.name.as_str() == "Character").unwrap().rows[0].clone();
        assert_eq!(row.cells.get("Font").unwrap().value.as_ref().unwrap().text(), name);
        let measured = text_width(doc(&s));
        in_face(&mut s, "Caveat");
        assert_eq!(measured, text_width(doc(&s)), "{name}");
        in_face(&mut s, "DejaVu Sans");
        assert!((measured - text_width(doc(&s))).abs() > 0.1, "{name} is not another face's width");
    }
}

/// A code face the machine lacks is drawn and measured in a face of one width, its name kept for a save.
#[test]
fn a_text_in_a_code_face_is_measured_in_a_face_of_one_width() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let words = "The quick brown fox jumps over the lazy dog";
    for (family, name) in [(3, "Cascadia"), (8, "Comic Shanns")] {
        let text = with(rect("t", 0., 0., 400., 25.), &[("type", json!("text")), ("text", json!(words)), ("fontFamily", json!(family))]);
        let (mut s, _) = opened(&dir, "text.excalidraw", &[text]);
        let row = first(doc(&s)).sheet.sections.iter().find(|section| section.name.as_str() == "Character").unwrap().rows[0].clone();
        assert_eq!(row.cells.get("Font").unwrap().value.as_ref().unwrap().text(), name);
        let measured = text_width(doc(&s));
        in_face(&mut s, "Liberation Mono");
        assert_eq!(measured, text_width(doc(&s)), "{name}");
        in_face(&mut s, "Caveat");
        assert!((measured - text_width(doc(&s))).abs() > 0.1, "{name} is not the handwriting face's width");
    }
}

#[test]
fn a_pasted_scene_is_sketched_as_an_opened_one() {
    let element = with(
        rect("a", 0., 0., 96., 48.),
        &[("seed", json!(70_000)), ("roughness", json!(2)), ("backgroundColor", json!("#a5d8ff")), ("fillStyle", json!("cross-hatch"))],
    );
    let scene = json!({"type": "excalidraw/clipboard", "elements": [element]}).to_string();
    let mut s = blank_session();
    paste(&mut s, &shapes_of(Kind::Text, scene.as_bytes()), json!({"x": 3.0, "y": 4.0}));
    let shape = first(doc(&s));
    for (cell, want) in [("SketchEnabled", 1.), ("SketchLineChange", 0.175), ("SketchSeed", 4464.), ("FillPattern", 4.), ("FillBkgndTrans", 1.)] {
        assert_eq!(number(&shape, cell), Some(want), "{cell}");
    }
}

/// A frame of ten thousand sketched shapes keeps within the work of a picture, and each is drawn by hand.
#[test]
fn ten_thousand_sketched_elements_are_drawn_within_the_work_of_a_picture() {
    let dir = Dir::new();
    let rects: Vec<Value> = (0..10_000_u32).map(|i| rect(&format!("r{i}"), f64::from(i % 100) * 120., f64::from(i / 100) * 90., 96., 48.)).collect();
    let (s, _) = opened(&dir, "many.excalidraw", &rects);
    let made = page_drawn(doc(&s), Some(Limits::preview()));
    assert!(made.skipped.iter().all(|skip| !matches!(skip.kind, SkipKind::Sketch | SkipKind::WorkLimit)), "{:?}", made.skipped);
    assert_eq!(outlines(made).iter().filter(|path| path.contains('C')).count(), 10_000, "a curved outline each");
}
