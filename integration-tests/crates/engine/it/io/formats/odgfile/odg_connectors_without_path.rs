//! **A connector that the file holds no path of** (`docs/commands/file.md`): the open gives it the route DiaCraft
//! makes for its kind between its ends, and is no edit.
//!
//! Every drawing is built by hand from the standard (`odg_build.rs`), with places composed for the test.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::pictures::bmp_alpha::exported_pixel;
use crate::io::formats::odgfile::odg_file::{assert_clean, assert_new_file_clean, assert_saves_again_as_no_edit, save, save_loose, shift};
use crate::io::formats::odgfile::odg_untouched_routes::{has_hop, page_corners, same_route};
use crate::support::odg_build::{DRAWING, Dir, Drawing, TEMPLATE, content_of, id_of, open_bytes_in, package, rect};
use crate::{check_session, run};

/// The versions of the standard whose schemas have no path on a connector, and none said at all.
const OLD: [&str; 3] = ["1.0", "1.1", ""];

/// The glue from the right side of A to the left side of B.
const GLUED: &str = "draw:start-shape=\"a\" draw:start-glue-point=\"1\" draw:end-shape=\"b\" draw:end-glue-point=\"3\"";

/// The glue to the whole of A and of B.
const WHOLE: &str = "draw:start-shape=\"a\" draw:end-shape=\"b\"";

/// The ends of the connector between the two rectangles of [`two_and`].
const BETWEEN: (f64, f64, f64, f64) = (6.0, 4.0, 12.0, 10.0);

/// The style of a connector as DiaCraft wrote it for a line that a person glued, with no path: its data says that the shape holds neither route cell, nor the marker of a route.
const NO_ROUTE_CELLS: &str = r#"<style:style style:name="cut" style:family="graphic"><style:graphic-properties xmlns:diacraft="urn:app.diacraft:extension" diacraft:version="1" diacraft:id="3" diacraft:gone="c.ConLineRouteExt c.ShapeRouteStyle s.User._"/></style:style>"#;

/// `drawing` as a package whose parts say the version `version`, or none.
fn of_version(drawing: &Drawing, version: &str) -> Vec<u8> {
    let said = if version.is_empty() { String::new() } else { format!(" office:version=\"{version}\"") };
    let part = |text: String| text.replace(" office:version=\"1.3\"", &said).into_bytes();
    package(
        DRAWING,
        [
            ("content.xml".to_owned(), part(drawing.content_xml())),
            ("styles.xml".to_owned(), part(drawing.styles_xml())),
            ("meta.xml".to_owned(), part(drawing.meta_xml())),
        ]
        .into_iter()
        .chain(drawing.data_part())
        .collect(),
    )
}

/// The shape `shape` with the id `id`.
fn with_id(shape: &str, id: &str) -> String {
    shape.replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:id=\"{id}\" "), 1)
}

/// A connector between two places (centimetres), with `more` attributes (its kind, its glue, a path) and `words`.
fn connector(name: &str, (x1, y1, x2, y2): (f64, f64, f64, f64), more: &str, words: &str) -> String {
    format!(
        "<draw:connector draw:style-name=\"gr1\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"{name}\" svg:x1=\"{x1}cm\" svg:y1=\"{y1}cm\" svg:x2=\"{x2}cm\" svg:y2=\"{y2}cm\" {more}><text:p>{words}</text:p></draw:connector>"
    )
}

/// Two rectangles, B to the right of A and lower, and `connectors`.
fn two_and(connectors: &[String]) -> Drawing {
    let shapes = [with_id(&rect("A", (2.0, 3.0, 4.0, 2.0), ""), "a"), with_id(&rect("B", (12.0, 9.0, 4.0, 2.0), ""), "b")];
    Drawing::new().page(&[shapes.concat(), connectors.concat()].concat())
}

fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap()
}

fn number(shape: &Shape, cell: &str) -> f64 {
    shape.sheet.cell(cell).and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| panic!("no number in {cell}"))
}

/// A place of the page in centimetres from its top left, as the model has it.
fn at(x: f64, y: f64) -> (f64, f64) {
    (x / 2.54, (29.7 - y) / 2.54)
}

/// The corners of the right-angled route between the rectangles of [`two_and`]: out of A, down half way, into B.
fn bent() -> Vec<(f64, f64)> {
    vec![at(6.0, 4.0), at(9.0, 4.0), at(9.0, 10.0), at(12.0, 10.0)]
}

/// The straight line between the ends of [`BETWEEN`].
fn straight() -> Vec<(f64, f64)> {
    vec![at(6.0, 4.0), at(12.0, 10.0)]
}

/// The kinds of the rows of a connector's route.
fn rows(doc: &Document, name: &str) -> Vec<String> {
    let route = shape(doc, name).sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap().clone();
    route.rows.iter().map(|row| row.row_type.as_deref().unwrap_or_default().to_owned()).collect()
}

/// Where the words of a connector stand on the page. A pin of the words that the sheet does not hold is the middle of the shape, where the local pin is.
fn words_at(doc: &Document, name: &str) -> (f64, f64) {
    let s = shape(doc, name);
    let (sn, cs) = number(s, "Angle").sin_cos();
    let pin = |cell: &str, middle: &str| if s.sheet.cell(cell).is_some() { number(s, cell) } else { number(s, middle) };
    let (u, v) = (pin("TxtPinX", "LocPinX") - number(s, "LocPinX"), pin("TxtPinY", "LocPinY") - number(s, "LocPinY"));
    (number(s, "PinX") + u * cs - v * sn, number(s, "PinY") + u * sn + v * cs)
}

#[track_caller]
fn assert_near(a: (f64, f64), b: (f64, f64), what: &str) {
    assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3, "{what}: {a:?} is not {b:?}");
}

/// The drawing opened, not changed, saved: the bytes of the file, and a check that names nothing.
#[track_caller]
fn assert_the_open_is_no_edit(dir: &Dir, s: &mut Session, name: &str) {
    assert!(!s.is_dirty(), "an open is no edit");
    let before = dir.read(name);
    let saved = save_loose(s);
    assert_eq!(saved["edited"], false, "nothing to write: {saved}");
    assert_eq!(saved["warning_count"], 0, "nothing to say: {saved}");
    assert_eq!(dir.read(name), before, "the bytes of the file");
    check_session(s).unwrap();
}

/// DiaCraft writes no path in the versions that have no place for one, so its own save has only the ends: the connector opens with the route the session had.
#[test]
fn a_connector_diacraft_saved_with_no_path_opens_with_its_route() {
    for version in OLD {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&[]), version));
        let doc = s.document().unwrap().clone();
        run(&mut s, "connector.add", json!({ "from": { "id": id_of(&doc, 0, "A") }, "to": { "id": id_of(&doc, 0, "B") } }));
        save(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert!(content.contains("<draw:connector ") && !content.contains("svg:d="), "version {version:?}: no path: {content}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        let made = s.document().unwrap().clone();
        let name = made.pages.get(0).unwrap().shapes.iter().next_back().unwrap().name_u.as_deref().unwrap().to_owned();
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
        let (was, now) = (page_corners(&made, &name), page_corners(again.document().unwrap(), &name));
        assert!(was.len() > 2, "version {version:?}: the session's route bends: {was:?}");
        assert!(same_route(&was, &now), "version {version:?}: {was:?} opened as {now:?}");
        assert_the_open_is_no_edit(&dir, &mut again, "a.odg");
    }
}

/// A file of another program: the standard kind bends, a curve is one, and the two straight kinds are straight, in a package and in a flat file.
#[test]
fn a_connector_with_no_path_opens_with_the_route_of_its_kind() {
    let (flat, new) =
        (two_and(&[connector("K", BETWEEN, GLUED, "")]).flat_bytes(), of_version(&two_and(&[connector("K", BETWEEN, GLUED, "")]), "1.3"));
    let old = of_version(&two_and(&[connector("K", BETWEEN, GLUED, "")]), "1.1");
    for (name, bytes) in [("a.odg", old), ("a.odg", new), ("a.fodg", flat)] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, name, &bytes);
        let found = page_corners(s.document().unwrap(), "K");
        assert!(same_route(&found, &bent()), "{name}: {found:?}");
        assert_the_open_is_no_edit(&dir, &mut s, name);
    }
    for (kind, expected) in [("curve", "NURBSTo"), ("line", "LineTo"), ("lines", "LineTo")] {
        let dir = Dir::new();
        let more = format!("draw:type=\"{kind}\" {GLUED}");
        let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&[connector("K", BETWEEN, &more, "")]), "1.1"));
        assert_eq!(rows(s.document().unwrap(), "K"), ["MoveTo", expected], "{kind}");
        assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
    }
}

/// A loose connector of the standard kind whose ends are level or upright is the straight line between them, as LibreOffice draws it, however long it is.
#[test]
fn a_loose_level_or_upright_connector_with_no_path_opens_straight() {
    for (x1, y1, x2, y2) in [(6.0, 14.0, 16.0, 14.0), (16.0, 14.0, 6.0, 14.0), (18.0, 4.0, 18.0, 16.0)] {
        let drawing = two_and(&[connector("K", (x1, y1, x2, y2), "", "")]);
        for (name, bytes) in [("a.odg", of_version(&drawing, "1.1")), ("a.odg", of_version(&drawing, "1.3")), ("a.fodg", drawing.flat_bytes())] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, name, &bytes);
            let found = page_corners(s.document().unwrap(), "K");
            assert!(same_route(&found, &[at(x1, y1), at(x2, y2)]), "{name}, from ({x1}, {y1}) to ({x2}, {y2}): {found:?}");
            assert_the_open_is_no_edit(&dir, &mut s, name);
        }
    }
}

/// The connector `K` of the type `line` between the two places of [`BETWEEN`], glued by `glue`, as a file says it: by its type alone, and with DiaCraft's data of [`NO_ROUTE_CELLS`].
fn straight_connectors(glue: &str) -> [String; 2] {
    let plain = connector("K", BETWEEN, &format!("draw:type=\"line\" {glue}"), "");
    let ours = plain.replace("draw:style-name=\"gr1\"", "draw:style-name=\"cut\"");
    [plain, ours]
}

/// [`two_and`] with the style of [`NO_ROUTE_CELLS`] among the automatic styles.
fn two_and_ours(shapes: &[String]) -> Drawing {
    let mut drawing = two_and(shapes);
    drawing.auto.push_str(NO_ROUTE_CELLS);
    drawing
}

/// **A connector of the type `line` is the straight line between its ends**, with no path too, whoever wrote the file: glued to the whole of a shape, to a point of it or to nothing, in a package of any version and
/// in a flat file. The open routes none of it and is no edit.
#[test]
fn a_straight_connector_with_no_path_opens_straight() {
    for glue in [WHOLE, GLUED, ""] {
        for k in straight_connectors(glue) {
            let drawing = two_and_ours(std::slice::from_ref(&k));
            for (name, bytes) in [("a.odg", of_version(&drawing, "1.1")), ("a.odg", of_version(&drawing, "1.3")), ("a.fodg", drawing.flat_bytes())] {
                let dir = Dir::new();
                let mut s = open_bytes_in(&dir, name, &bytes);
                let found = page_corners(s.document().unwrap(), "K");
                assert!(same_route(&found, &straight()), "{name} {k}: {found:?}");
                assert_the_open_is_no_edit(&dir, &mut s, name);
            }
        }
    }
}

/// Moved with the shape it is glued to, it stays straight between its ends, and the file that is saved opens so.
#[test]
fn a_straight_connector_with_no_path_stays_straight_when_its_shape_moves() {
    for glue in [WHOLE, GLUED] {
        for k in straight_connectors(glue) {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and_ours(std::slice::from_ref(&k)), "1.3"));
            let before = page_corners(s.document().unwrap(), "K");
            shift(&mut s, "B", 1.0, 0.5);
            let moved = page_corners(s.document().unwrap(), "K");
            assert_ne!(moved, before, "{k}: it follows");
            assert_eq!(rows(s.document().unwrap(), "K"), ["MoveTo", "LineTo"], "{k}: {moved:?}");
            let saved = save_loose(&mut s);
            assert_clean(&saved, &k);
            assert!(content_of(&dir.read("a.odg")).contains("draw:type=\"line\""), "{k}");
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
            let opened = page_corners(again.document().unwrap(), "K");
            assert!(same_route(&opened, &moved), "{k}: {moved:?} opened as {opened:?}");
        }
    }
}

/// An edit of another shape leaves the element of such a connector as the file has it.
#[test]
fn an_edit_beside_a_straight_connector_with_no_path_leaves_its_element() {
    for glue in [WHOLE, GLUED] {
        for k in straight_connectors(glue) {
            let dir = Dir::new();
            let drawing = two_and_ours(&[k.clone(), rect("C", (3.0, 20.0, 3.0, 2.0), "")]);
            let mut s = open_bytes_in(&dir, "a.odg", &of_version(&drawing, "1.3"));
            shift(&mut s, "C", 1.0, 0.0);
            let saved = save_loose(&mut s);
            assert_eq!(saved["edited"], true, "{saved}");
            assert_clean(&saved, &k);
            assert!(content_of(&dir.read("a.odg")).contains(&k), "{k}: the element is as it was");
        }
    }
}

/// The words of a connector stand where a reroute puts them, in the middle of the box round its route, where LibreOffice puts them, and not on the middle of the line between its ends.
#[test]
fn the_words_of_a_connector_with_no_path_stand_on_its_route() {
    let dir = Dir::new();
    let long = (2.0, 2.0, 6.0, 20.0);
    let shapes = [with_id(&rect("A", (1.0, 1.0, 2.0, 1.0), ""), "a"), with_id(&rect("B", (16.0, 19.0, 2.0, 2.0), ""), "b")].concat();
    let glued = "draw:start-shape=\"a\" draw:start-glue-point=\"2\" draw:end-shape=\"b\" draw:end-glue-point=\"3\"";
    let drawing = Drawing::new().page(&[shapes, connector("K", (long.0, long.1, 16.0, 20.0), glued, "yes")].concat());
    let mut s = open_bytes_in(&dir, "a.odg", &of_version(&drawing, "1.1"));
    let doc = s.document().unwrap().clone();
    // Down from A and then right into B: the box round the route is that of its ends, from 2 to 16 cm across and from 2 to 20 cm down.
    let found = page_corners(&doc, "K");
    assert!(same_route(&found, &[at(2.0, 2.0), at(2.0, 20.0), at(16.0, 20.0)]), "{found:?}");
    assert_near(words_at(&doc, "K"), at(9.0, 11.0), "the words");
    let level = number(shape(&doc, "K"), "TxtAngle") + number(shape(&doc, "K"), "Angle");
    assert!(level.abs() < 1e-6, "and are level: {level}");
    assert!(shape(&doc, "K").sheet.cell("TextBkgnd").is_none(), "no ground is put behind them that the file does not say");
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
}

/// A drawing with some paths and some without: the path of the file stays as it is, with no jump over the connector routed beside it, and two that are routed jump as on any page.
#[test]
fn a_connector_with_a_path_keeps_it_beside_one_that_is_routed() {
    let path = "svg:d=\"M 7000 7000 h 5000\" svg:viewBox=\"0 0 5001 1\"";
    let with = connector("P", (7.0, 7.0, 12.0, 7.0), path, "");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&[connector("K", BETWEEN, GLUED, ""), with]), "1.3"));
    let doc = s.document().unwrap();
    assert!(same_route(&page_corners(doc, "K"), &bent()));
    assert_eq!(rows(doc, "P"), ["MoveTo", "LineTo"], "the path of the file");
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");

    let level = connector("L", (7.0, 7.0, 12.0, 7.0), "draw:type=\"line\"", "");
    let dir = Dir::new();
    let jumping = Drawing { jumps_on: true, ..two_and(&[connector("K", BETWEEN, GLUED, ""), level]) };
    let mut s = open_bytes_in(&dir, "a.odg", &of_version(&jumping, "1.1"));
    let doc = s.document().unwrap();
    assert!(has_hop(doc, "L") != has_hop(doc, "K"), "one of the two jumps: {:?} {:?}", rows(doc, "K"), rows(doc, "L"));
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
}

/// An edit of another shape leaves the element of a routed connector as the file has it, and the file opens with the same route.
#[test]
pub(crate) fn an_edit_beside_a_routed_connector_leaves_its_element() {
    for (version, name) in [("1.1", "a.odg"), ("1.3", "a.odg"), ("", "a.fodg")] {
        let other = rect("C", (3.0, 20.0, 3.0, 2.0), "");
        let k = connector("K", BETWEEN, GLUED, "yes");
        let drawing = two_and(&[k.clone(), other]);
        let bytes = if name == "a.fodg" { drawing.flat_bytes() } else { of_version(&drawing, version) };
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, name, &bytes);
        let was = page_corners(s.document().unwrap(), "K");
        shift(&mut s, "C", 1.0, 0.0);
        let saved = save_loose(&mut s);
        assert_eq!(saved["edited"], true, "{saved}");
        assert_clean(&saved, name);
        let written = dir.read(name);
        let content = if name == "a.fodg" { String::from_utf8(written).unwrap() } else { content_of(&written) };
        assert!(content.contains(&k), "{version:?} {name}: the element is as it was: {content}");
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path(name) }));
        assert!(same_route(&page_corners(again.document().unwrap(), "K"), &was));
        assert_saves_again_as_no_edit(&dir, &mut s, name);
    }
}

/// A save beside connectors with no path, glued, skewed and curved ones of the page and one of a group, finds each in the file as the drawing has it.
#[test]
pub(crate) fn a_save_beside_connectors_with_no_path_names_nothing() {
    for version in ["1.1", "1.3"] {
        let member = connector("M", (3.0, 20.0, 10.0, 23.0), "", "in a group");
        let shapes = [
            connector("K", BETWEEN, GLUED, "yes"),
            connector("S", BETWEEN, &format!("{GLUED} draw:line-skew=\"-1cm\""), "skewed"),
            connector("C", (3.0, 15.0, 10.0, 18.0), "draw:type=\"curve\"", ""),
            format!("<draw:g draw:name=\"G\">{}{member}</draw:g>", rect("D", (2.0, 24.0, 2.0, 2.0), "")),
            rect("E", (16.0, 24.0, 2.0, 2.0), ""),
        ];
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&shapes), version));
        shift(&mut s, "E", 1.0, 0.0);
        let saved = save_loose(&mut s);
        assert_eq!(saved["edited"], true, "{saved}");
        assert_clean(&saved, version);
    }
}

/// A shape the connector is glued to moved: the connector follows, its new route is written where the version has a place for it, and the file opens with it either way. The skew of the route before is
/// gone with that route.
#[test]
pub(crate) fn a_routed_connector_follows_its_shape_and_is_saved() {
    let skewed = format!("{GLUED} draw:line-skew=\"-1cm\"");
    for (version, more) in [("1.1", GLUED), ("1.3", GLUED), ("1.1", skewed.as_str()), ("1.3", skewed.as_str())] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&[connector("K", BETWEEN, more, "yes")]), version));
        shift(&mut s, "B", 1.0, 0.0);
        let moved = page_corners(s.document().unwrap(), "K");
        assert_near(*moved.last().unwrap(), at(14.54, 10.0), "the end follows B");
        save_loose(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert_eq!(content.contains("svg:d="), version == "1.3", "{version}");
        assert!(!content.contains("draw:line-skew=\"-1cm\""), "{version}: the skew of another route: {content}");
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
        let found = page_corners(again.document().unwrap(), "K");
        assert!(same_route(&found, &moved), "{version}: {moved:?} opened as {found:?}");
    }
}

/// **A route is a line and no area**, whatever fill the style of the connector has: at the open, after its shape moved, and in the file that is saved then.
#[test]
fn a_routed_connector_is_not_filled() {
    // Between the first leg and the straight line from end to end, where a fill would show.
    let beside = (8.2, 4.8);
    for version in ["1.1", "1.3"] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&[connector("K", BETWEEN, GLUED, "")]), version));
        assert_not_filled(&dir, &mut s, beside, version);
        shift(&mut s, "B", 1.0, 0.0);
        assert_not_filled(&dir, &mut s, beside, version);
        save_loose(&mut s);
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
        assert_not_filled(&dir, &mut again, beside, version);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The connector K has the `NoFill` of a line, and a picture of the page is white at `beside`, in centimetres from the top left. The style of K is filled.
#[track_caller]
fn assert_not_filled(dir: &Dir, s: &mut Session, beside: (f64, f64), what: &str) {
    let k = shape(s.document().unwrap(), "K");
    assert_eq!(number(k, "FillPattern"), 1.0, "{what}: the style has a fill");
    let route = k.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap();
    assert_eq!(route.cells.get("NoFill").and_then(|c| c.value.as_ref()?.number()), Some(1.0), "{what}");
    let out = dir.path("page.png");
    run(s, "file.export", json!({ "path": out, "dpi": 96 }));
    let png = std::fs::read(&out).unwrap();
    assert_eq!(exported_pixel(&png, beside.0 / 2.54, (29.7 - beside.1) / 2.54), [0xff; 4], "{what}");
}

/// A connector in a group is routed as one of the page is.
#[test]
fn a_connector_in_a_group_is_routed() {
    let dir = Dir::new();
    let shapes = [with_id(&rect("A", (2.0, 3.0, 4.0, 2.0), ""), "a"), with_id(&rect("B", (12.0, 9.0, 4.0, 2.0), ""), "b")].concat();
    let group = format!("<draw:g draw:name=\"G\">{shapes}{}</draw:g>", connector("K", BETWEEN, GLUED, ""));
    let mut s = open_bytes_in(&dir, "a.odg", &of_version(&Drawing::new().page(&group), "1.1"));
    let doc = s.document().unwrap();
    let k = shape(doc, "G").children.iter().find(|m| m.name_u.as_deref() == Some("K")).unwrap();
    let route = k.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap();
    assert_eq!(route.rows.len(), 4, "three legs: {:?}", route.rows);
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
}

/// A connector of a master page is routed on the background page that the master page is read as, and the page that shows it is as it was.
#[test]
fn a_connector_of_a_master_page_is_routed() {
    let dir = Dir::new();
    let drawing = Drawing::new().page("");
    let shapes =
        [with_id(&rect("C", (2.0, 3.0, 4.0, 2.0), ""), "a"), with_id(&rect("D", (12.0, 9.0, 4.0, 2.0), ""), "b"), connector("K", BETWEEN, GLUED, "")]
            .concat();
    let empty = "<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"";
    let styles = drawing.styles_xml();
    let (before, after) = styles.split_once(empty).unwrap();
    let rest = after.split_once("/>").unwrap().1;
    // The styles the shapes name are automatic ones of the part they are in.
    let before = before.replacen("<office:automatic-styles>", &format!("<office:automatic-styles>{}", drawing.auto), 1);
    let styles = format!("{before}{empty}>{shapes}</style:master-page>{rest}");
    let bytes =
        package(DRAWING, vec![("content.xml".to_owned(), drawing.content_xml().into_bytes()), ("styles.xml".to_owned(), styles.into_bytes())]);
    let mut s = open_bytes_in(&dir, "a.odg", &bytes);
    let doc = s.document().unwrap();
    let k =
        doc.pages.iter().flat_map(|page| page.shapes.iter()).find(|m| m.name_u.as_deref() == Some("K")).expect("the connector of the master page");
    let route = k.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap();
    assert_eq!(route.rows.len(), 4, "three legs: {:?}", route.rows);
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
}

/// A drawing begun from a template has the routes the template opens with.
#[test]
fn a_connector_of_a_template_is_routed() {
    let dir = Dir::new();
    let s = open_bytes_in(&dir, "a.otg", &two_and(&[connector("K", BETWEEN, GLUED, "")]).bytes_of_type(TEMPLATE));
    let found = page_corners(s.document().unwrap(), "K");
    assert!(same_route(&found, &bent()), "{found:?}");
}

/// Ends at one place, ends far outside the page and ends that are no numbers of a page: the drawing opens, the connector has a line, and a save writes nothing.
#[test]
fn hostile_ends_end_in_a_line() {
    let far = 5.0e7;
    for (what, ends) in
        [("one place", (5.0, 5.0, 5.0, 5.0)), ("far", (-far, far, far, -far)), ("level", (1.0, 5.0, 9.0, 5.0)), ("near", (5.0, 5.0, 5.0, 5.0 + 1e-7))]
    {
        for kind in ["", "draw:type=\"curve\"", "draw:type=\"line\"", "draw:type=\"lines\""] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &of_version(&Drawing::new().page(&connector("K", ends, kind, "yes")), "1.1"));
            let doc = s.document().unwrap();
            let found = rows(doc, "K");
            assert!(found.len() >= 2 && found[0] == "MoveTo", "{what} {kind}: {found:?}");
            let route = shape(doc, "K").sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap().clone();
            let numbers = route.rows.iter().flat_map(|row| row.cells.iter()).filter_map(|(_, cell)| cell.value.as_ref()?.number());
            assert!(numbers.into_iter().all(f64::is_finite), "{what} {kind}");
            assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
        }
    }
}

/// A drawing of 5,000 connectors with no path opens with every one of them routed.
#[test]
fn five_thousand_connectors_with_no_path_are_routed() {
    let many: String = (0..5_000_u32)
        .map(|n| {
            let (x, y) = (1.0 + f64::from(n % 100) * 0.19, 1.0 + f64::from(n / 100) * 0.5);
            connector(&format!("K{n}"), (x, y, x + 0.15, y + 0.4), "", "")
        })
        .collect();
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &of_version(&Drawing::new().page(&many), "1.1"));
    let straight = |s: &&std::sync::Arc<Shape>| s.sheet.sections.iter().find(|x| x.name.as_str() == "Geometry").unwrap().rows.len() < 4;
    let left = s.document().unwrap().pages.get(0).unwrap().shapes.iter().filter(straight).count();
    assert_eq!(left, 0, "connectors left straight");
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
}

/// The skew of a connector with no path moves the legs of LibreOffice's own route, which has its leg half way between the rooms round the two shapes.
#[test]
fn a_skew_with_no_path_moves_the_leg() {
    let skewed = |skew: &str| connector("K", BETWEEN, &format!("{GLUED} draw:line-skew=\"{skew}\""), "");
    // A value past the last leg moves nothing, and a skew that does not read leaves the route DiaCraft makes.
    for (skew, x) in [("-1cm", 8.0), ("15mm", 10.5), ("0.5cm 3cm 2cm", 9.5), ("sideways", 9.0)] {
        for (name, bytes) in [
            ("a.odg", of_version(&two_and(&[skewed(skew)]), "1.1")),
            ("a.odg", of_version(&two_and(&[skewed(skew)]), "1.3")),
            ("a.fodg", two_and(&[skewed(skew)]).flat_bytes()),
        ] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, name, &bytes);
            let found = page_corners(s.document().unwrap(), "K");
            assert!(same_route(&found, &[at(6.0, 4.0), at(x, 4.0), at(x, 10.0), at(12.0, 10.0)]), "{name} {skew}: {found:?}");
            assert_the_open_is_no_edit(&dir, &mut s, name);
        }
    }
}

/// A leg beside both shapes, and three legs with a value each. The room is 0.5 cm from the outer edge of the line, which is 0.05 cm wide.
#[test]
fn each_value_of_a_skew_moves_the_leg_of_its_place() {
    let glued = |a: u32, b: u32, skew: &str| {
        format!("draw:start-shape=\"a\" draw:start-glue-point=\"{a}\" draw:end-shape=\"b\" draw:end-glue-point=\"{b}\" draw:line-skew=\"{skew}\"")
    };
    let over_and_under = [(4.0, 3.0), (4.0, 2.275), (10.0, 2.275), (10.0, 11.925), (14.0, 11.925), (14.0, 11.0)];
    for (between, more, expected) in [
        ((4.0, 3.0, 14.0, 11.0), glued(0, 2, "-0.2cm 1cm 0.4cm"), &over_and_under[..]),
        ((6.0, 4.0, 16.0, 10.0), glued(1, 1, "1cm"), &[(6.0, 4.0), (17.525, 4.0), (17.525, 10.0), (16.0, 10.0)][..]),
    ] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &of_version(&two_and(&[connector("K", between, &more, "")]), "1.1"));
        let expected: Vec<(f64, f64)> = expected.iter().map(|(x, y)| at(*x, *y)).collect();
        let found = page_corners(s.document().unwrap(), "K");
        assert!(same_route(&found, &expected), "{more}: {found:?} is not {expected:?}");
        assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
    }
}

/// Two free ends: the words stand on the route the skew says, and the line jumps are the page's.
#[test]
fn a_skewed_route_has_its_words_and_its_jumps() {
    let level = connector("L", (3.0, 22.0, 15.0, 22.0), "draw:type=\"line\"", "");
    let free = connector("K", (4.0, 15.0, 10.0, 25.0), "draw:line-skew=\"-1cm\"", "words");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &of_version(&Drawing::jumping().page(&[free, level].concat()), "1.1"));
    let doc = s.document().unwrap().clone();
    let found = page_corners(&doc, "K");
    assert!(same_route(&found, &[at(4.0, 15.0), at(4.0, 19.0), at(10.0, 19.0), at(10.0, 25.0)]), "{found:?}");
    assert_near(words_at(&doc, "K"), at(7.0, 20.0), "the words, in the middle of the box");
    assert!(has_hop(&doc, "K") != has_hop(&doc, "L"), "one of the two jumps: {:?} {:?}", rows(&doc, "K"), rows(&doc, "L"));
    assert_the_open_is_no_edit(&dir, &mut s, "a.odg");
}

/// **A visit to another format gives the file back as it was**: the connector has no path in it, and its skew is the file's. Its route is DiaCraft's own and says nothing of the file.
#[test]
pub(crate) fn a_visit_leaves_a_connector_without_a_path() {
    let skewed = format!("{GLUED} draw:line-skew=\"-1cm\"");
    let curved = format!("draw:type=\"curve\" {GLUED}");
    let straight = format!("draw:type=\"line\" {GLUED}");
    for more in [GLUED, &skewed, &curved, &straight] {
        for between in ["b.diacraft", "b.vsdx"] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &two_and(&[connector("K", BETWEEN, more, "")]).bytes());
            let route = page_corners(s.document().unwrap(), "K");
            run(&mut s, "file.save_as", json!({ "path": dir.path(between) }));
            let mut back = Session::isolated();
            run(&mut back, "file.open", json!({ "path": dir.path(between) }));
            let saved = run(&mut back, "file.save_as", json!({ "path": dir.path("c.odg") }));
            assert_new_file_clean(&saved, more);
            let content = content_of(&dir.read("c.odg"));
            assert!(!content.contains("svg:d="), "{between} {more}: a path that the file did not hold: {content}");
            assert_eq!(content.contains("draw:line-skew=\"-1cm\""), more.contains("line-skew"), "{between} {more}: {content}");
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path("c.odg") }));
            let found = page_corners(again.document().unwrap(), "K");
            assert!(same_route(&route, &found), "{between} {more}: {route:?} opened as {found:?}");
            assert_the_open_is_no_edit(&dir, &mut again, "c.odg");
        }
    }
}

/// A connector that was routed again since the open has a path of its own in the file, on a visit too. The skew that its element said was of the route before, and the check does not ask for it: also
/// on a connector that had a path.
#[test]
fn a_visit_writes_the_route_of_an_edit() {
    let skewed = format!("{GLUED} draw:line-skew=\"-1cm\"");
    let with_path = format!("{skewed} svg:d=\"M 6000 4000 h 2000 v 6000 h 4000\" svg:viewBox=\"0 0 6001 6001\"");
    for more in [GLUED, skewed.as_str(), with_path.as_str()] {
        assert_a_visit_writes_the_route_of_an_edit(more);
    }
}

/// [`a_visit_writes_the_route_of_an_edit`] for a connector whose element says `more`.
#[track_caller]
fn assert_a_visit_writes_the_route_of_an_edit(more: &str) {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &two_and(&[connector("K", BETWEEN, more, "")]).bytes());
    shift(&mut s, "B", 1.0, 0.0);
    let moved = page_corners(s.document().unwrap(), "K");
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({ "path": dir.path("b.diacraft") }));
    let saved = run(&mut back, "file.save_as", json!({ "path": dir.path("c.odg") }));
    assert_new_file_clean(&saved, more);
    assert!(content_of(&dir.read("c.odg")).contains("svg:d="), "{more}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path("c.odg") }));
    let found = page_corners(again.document().unwrap(), "K");
    assert!(same_route(&moved, &found), "{more}: {moved:?} opened as {found:?}");
}

/// A shape goes and leaves its connector, which the delete routes again from its free end. The file gets the route that the session shows then as its path, in a save into it and on a visit,
/// and opens with it: also where the rows are the ones of the open and only the glue is another.
#[test]
pub(crate) fn a_connector_that_loses_a_shape_keeps_its_route_in_the_file() {
    // Down from the middle of the bottom of A, and then right into B.
    let below = GLUED.replacen("glue-point=\"1\"", "glue-point=\"2\"", 1);
    let skewed = format!("{GLUED} draw:line-skew=\"-1cm\"");
    for (ends, more) in [((4.0, 5.0, 12.0, 10.0), below.as_str()), (BETWEEN, skewed.as_str()), (BETWEEN, GLUED)] {
        for between in [None, Some("b.diacraft")] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &two_and(&[connector("K", ends, more, "")]).bytes());
            let a = id_of(s.document().unwrap(), 0, "A");
            run(&mut s, "shape.delete", json!({ "ids": [a], "connectors": false }));
            let shown = page_corners(s.document().unwrap(), "K");
            let file = if let Some(between) = between {
                run(&mut s, "file.save_as", json!({ "path": dir.path(between) }));
                let mut back = Session::isolated();
                run(&mut back, "file.open", json!({ "path": dir.path(between) }));
                let saved = run(&mut back, "file.save_as", json!({ "path": dir.path("c.odg") }));
                assert_new_file_clean(&saved, more);
                "c.odg"
            } else {
                assert_clean(&save_loose(&mut s), more);
                "a.odg"
            };
            let content = content_of(&dir.read(file));
            assert!(content.contains("svg:d="), "{file} {more}: the route is written: {content}");
            let mut again = Session::isolated();
            run(&mut again, "file.open", json!({ "path": dir.path(file) }));
            let found = page_corners(again.document().unwrap(), "K");
            assert!(same_route(&shown, &found), "{file} {more}: {shown:?} opened as {found:?}");
        }
    }
}
