//! A slanted polygon or path of a flat drawing, flipped and saved through a `.diacraft` file into a new `.odg`: its outline is still where the drawing has it, and the check after the save
//! names nothing. A polygon that is only moved or turned, and a polygon without a slant that is flipped, are written as they were.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::Pose;
use diacraft_geom::kurbo::{PathEl, Size};
use serde_json::{Value, json};

use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in};

/// A flat drawing's slanted polygon, on a 21 cm by 29.7 cm page: the outline is sheared by its transform.
const SLANTED_POLYGON: &str = r#"<draw:polygon draw:transform="skewX(0.4) translate(4cm 4cm)" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 4000 3000" draw:points="0,0 4000,0 4000,3000 1000,3000"/>"#;

/// The same outline as a `draw:path`.
const SLANTED_PATH: &str = r#"<draw:path draw:transform="skewX(0.4) translate(4cm 4cm)" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 4000 3000" svg:d="M 0 0 L 4000 0 L 4000 3000 L 1000 3000 Z"/>"#;

/// A polygon of the same frame with no slant in its transform.
const UNSLANTED_POLYGON: &str = r#"<draw:polygon draw:transform="translate(4cm 4cm)" svg:width="4cm" svg:height="3cm" svg:viewBox="0 0 4000 3000" draw:points="0,0 4000,0 4000,3000 1000,3000"/>"#;

/// The flips, each named and by its axes.
const FLIPS: [(&str, &[&str]); 3] =
    [("left to right", &["horizontal"]), ("top to bottom", &["vertical"]), ("both ways", &["horizontal", "vertical"])];

/// A session on the flat drawing of `shape` in `dir`.
fn open_flat(dir: &Dir, shape: &str) -> Session {
    open_bytes_in(dir, "drawing.fodg", &Drawing::new().page(shape).flat_bytes())
}

/// The ID of the first shape of the first page.
fn first_shape(s: &Session) -> u32 {
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id
}

/// Flips shape `id` about the axes named.
fn flip(s: &mut Session, id: u32, axes: &[&str]) {
    for axis in axes {
        run(s, "shape.flip", json!({ "ids": [id], "axis": axis }));
    }
}

/// Turns shape `id` a fifth of a half turn counterclockwise, in degrees.
fn turn(s: &mut Session, id: u32) {
    run(s, "shape.rotate", json!({ "ids": [id], "angle": 20.0 }));
}

/// The corners of the outline of the first shape on the page, in centimetres from the page's top left, y down, sorted and without a repeated closing corner.
fn outline_on_page(doc: &Document) -> Vec<(f64, f64)> {
    let page = doc.pages.get(0).expect("a page");
    let id = page.shapes.iter().next().expect("a shape").id;
    let at = doc.find_shape(Owner::Page(page.id), id).expect("the shape");
    let res = Resolver::new(doc);
    let sheet = SheetRef::Shape(at);
    let number = |addr: CellAddr| {
        let found = res.resolve(&sheet, &addr);
        let found = found.and_then(|f| if f.value.cell.is_none() { res.root_standin(&sheet, &addr, &f) } else { Some(f) });
        found.and_then(|f| f.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number())).unwrap_or(0.0)
    };
    let n = |name: &str| number(CellAddr::direct(name));
    let pose = Pose {
        pin: (n("PinX"), n("PinY")),
        loc: (n("LocPinX"), n("LocPinY")),
        angle: n("Angle"),
        flip_x: n("FlipX") != 0.0,
        flip_y: n("FlipY") != 0.0,
    };
    let key = res.effective_sections(&sheet, "Geometry").unwrap_or_default().into_iter().next().expect("a Geometry section");
    let rows = res.effective_rows(&sheet, &key).expect("Geometry rows");
    let (geometry, _) = diacraft_render::geom_rows(&rows);
    let built = diacraft_geom::build_paths(&geometry, Size::new(n("Width"), n("Height"))).expect("a path");
    let mut points: Vec<(f64, f64)> = built
        .stroke
        .elements()
        .iter()
        .filter_map(|element| match *element {
            PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(p),
            PathEl::ClosePath => None,
        })
        .map(|p| {
            let (x, y) = pose.up((p.x, p.y));
            (x * 2.54, 29.7 - y * 2.54)
        })
        .collect();
    points.sort_by(|a, b| a.partial_cmp(b).expect("numbers"));
    let mut corners: Vec<(f64, f64)> = Vec::with_capacity(points.len());
    for p in points {
        if corners.last().is_none_or(|q| (p.0 - q.0).abs() > 1e-6 || (p.1 - q.1).abs() > 1e-6) {
            corners.push(p);
        }
    }
    corners
}

/// That two outlines have each corner in the same place, to a hundredth of a millimetre.
fn same_outline(got: &[(f64, f64)], want: &[(f64, f64)]) -> Result<(), String> {
    if got.len() != want.len() {
        return Err(format!("the outline has {} corners, not {}: {got:?} against {want:?}", got.len(), want.len()));
    }
    for (g, w) in got.iter().zip(want) {
        if (g.0 - w.0).abs() > 0.001 || (g.1 - w.1).abs() > 0.001 {
            return Err(format!("a corner is at ({:.4}, {:.4}) cm, not ({:.4}, {:.4}) cm: {got:?} against {want:?}", g.0, g.1, w.0, w.1));
        }
    }
    Ok(())
}

/// That the check after the save was done and named nothing.
fn check_names_nothing(said: &Value) -> Result<(), String> {
    let checked = &said["checked"];
    match checked["classes"].as_array() {
        Some(classes) if classes.is_empty() && checked["done"] == json!(true) => Ok(()),
        _ => Err(format!("the check after the save names a difference: {checked}")),
    }
}

/// Saves the session as a `.diacraft` file, opens that, saves it as a new `.odg`, opens that, and checks the outline and the save's check.
fn through_diacraft(dir: &Dir, s: &mut Session) -> Result<(Vec<u8>, Session), String> {
    let want = outline_on_page(s.document().unwrap());
    run(s, "file.save_as", json!({ "path": dir.path("through.diacraft") }));
    let mut again = opened(&dir.path("through.diacraft"));
    let mut misses = Vec::new();
    if let Err(why) = same_outline(&outline_on_page(again.document().unwrap()), &want) {
        misses.push(format!("the .diacraft file reads back: {why}"));
    }
    let said = run(&mut again, "file.save_as", json!({ "path": dir.path("out.odg") }));
    let bytes = dir.read("out.odg");
    let back = opened(&dir.path("out.odg"));
    if let Err(why) = same_outline(&outline_on_page(back.document().unwrap()), &want) {
        misses.push(format!("the .odg reads back: {why}"));
    }
    if let Err(why) = check_names_nothing(&said) {
        misses.push(why);
    }
    if misses.is_empty() { Ok((bytes, back)) } else { Err(misses.join("; ")) }
}

/// The start tag of the element `name` of `content`.
fn start_tag(content: &str, name: &str) -> String {
    let open = format!("<draw:{name} ");
    let at = content.find(&open).unwrap_or_else(|| panic!("no draw:{name} element: {content}"));
    let end = at + content[at..].find('>').expect("the end of the start tag");
    content[at..=end].to_owned()
}

/// The attributes `wanted` of the start tag `tag`, as written, in the order they stand.
fn attributes_of(tag: &str, wanted: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = tag.strip_prefix('<').and_then(|t| t.find(char::is_whitespace).map(|at| &t[at..])).unwrap_or("");
    rest = rest.trim_end_matches('>').trim_end_matches('/');
    while let Some(eq) = rest.find("=\"") {
        let name_start = rest[..eq].rfind(char::is_whitespace).map_or(0, |at| at + 1);
        let name = &rest[name_start..eq];
        let value_start = eq + 2;
        let value_end = value_start + rest[value_start..].find('"').expect("the end of an attribute value");
        if wanted.contains(&name) {
            out.push(format!("{name}=\"{}\"", &rest[value_start..value_end]));
        }
        rest = &rest[value_end + 1..];
    }
    out
}

/// A slanted polygon flipped left to right, top to bottom and both ways is written as a custom shape without the held skew, with its outline where the drawing has it.
#[test]
fn a_flipped_slanted_polygon_keeps_its_outline_in_a_new_odg() {
    let mut misses = Vec::new();
    for (what, axes) in FLIPS {
        let dir = Dir::new();
        let mut s = open_flat(&dir, SLANTED_POLYGON);
        let id = first_shape(&s);
        flip(&mut s, id, axes);
        match through_diacraft(&dir, &mut s) {
            Err(why) => misses.push(format!("{what}: {why}")),
            Ok((bytes, _)) => {
                let content = content_of(&bytes);
                if !content.contains("<draw:custom-shape ") {
                    misses.push(format!("{what}: the shape is not a custom shape: {content}"));
                }
                if content.contains("skewX") {
                    misses.push(format!("{what}: the outline keeps the held skew: {}", start_tag(&content, "custom-shape")));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} cases:\n{}", misses.len(), misses.join("\n"));
}

/// The same with a turn after the flip.
#[test]
fn a_turned_flipped_slanted_polygon_keeps_its_outline_in_a_new_odg() {
    let mut misses = Vec::new();
    for (what, axes) in FLIPS {
        let dir = Dir::new();
        let mut s = open_flat(&dir, SLANTED_POLYGON);
        let id = first_shape(&s);
        flip(&mut s, id, axes);
        turn(&mut s, id);
        match through_diacraft(&dir, &mut s) {
            Err(why) => misses.push(format!("{what}: {why}")),
            Ok((bytes, _)) => {
                let content = content_of(&bytes);
                if content.contains("skewX") {
                    misses.push(format!("{what}: the outline keeps the held skew: {}", start_tag(&content, "custom-shape")));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} cases:\n{}", misses.len(), misses.join("\n"));
}

/// A slanted `draw:path` flipped left to right, top to bottom and both ways behaves as the polygon does.
#[test]
fn a_flipped_slanted_path_keeps_its_outline_in_a_new_odg() {
    let mut misses = Vec::new();
    for (what, axes) in FLIPS {
        let dir = Dir::new();
        let mut s = open_flat(&dir, SLANTED_PATH);
        let id = first_shape(&s);
        flip(&mut s, id, axes);
        match through_diacraft(&dir, &mut s) {
            Err(why) => misses.push(format!("{what}: {why}")),
            Ok((bytes, _)) => {
                let content = content_of(&bytes);
                if content.contains("skewX") {
                    misses.push(format!("{what}: the outline keeps the held skew: {}", start_tag(&content, "custom-shape")));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} cases:\n{}", misses.len(), misses.join("\n"));
}

/// The same path with a turn after the flip.
#[test]
fn a_turned_flipped_slanted_path_keeps_its_outline_in_a_new_odg() {
    let mut misses = Vec::new();
    for (what, axes) in FLIPS {
        let dir = Dir::new();
        let mut s = open_flat(&dir, SLANTED_PATH);
        let id = first_shape(&s);
        flip(&mut s, id, axes);
        turn(&mut s, id);
        match through_diacraft(&dir, &mut s) {
            Err(why) => misses.push(format!("{what}: {why}")),
            Ok((bytes, _)) => {
                let content = content_of(&bytes);
                if content.contains("skewX") {
                    misses.push(format!("{what}: the outline keeps the held skew: {}", start_tag(&content, "custom-shape")));
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} cases:\n{}", misses.len(), misses.join("\n"));
}

/// A slanted polygon only moved is written as its polygon, with its transform translated and its points as they were.
#[test]
fn a_moved_slanted_polygon_keeps_its_attributes() {
    let dir = Dir::new();
    let mut s = open_flat(&dir, SLANTED_POLYGON);
    let id = first_shape(&s);
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0 / 2.54, "dy": 0.0 }));
    let (bytes, _) = through_diacraft(&dir, &mut s).unwrap_or_else(|why| panic!("moved: {why}"));
    let content = content_of(&bytes);
    let tag = start_tag(&content, "polygon");
    assert_eq!(
        attributes_of(&tag, &["draw:transform", "svg:width", "svg:height", "svg:viewBox", "draw:points"]),
        [
            r#"draw:transform="skewX(0.4) translate(5cm 4cm)""#,
            r#"svg:width="4cm""#,
            r#"svg:height="3cm""#,
            r#"svg:viewBox="0 0 4000 3000""#,
            r#"draw:points="0,0 4000,0 4000,3000 1000,3000""#,
        ]
    );
}

/// A slanted polygon only turned is written as it was: a custom shape whose frame is written from the cells.
#[test]
fn a_turned_slanted_polygon_keeps_its_attributes() {
    let dir = Dir::new();
    let mut s = open_flat(&dir, SLANTED_POLYGON);
    let id = first_shape(&s);
    turn(&mut s, id);
    let (bytes, _) = through_diacraft(&dir, &mut s).unwrap_or_else(|why| panic!("turned: {why}"));
    let content = content_of(&bytes);
    let tag = start_tag(&content, "custom-shape");
    assert_eq!(
        attributes_of(&tag, &["svg:width", "svg:height", "draw:transform"]),
        [
            r#"svg:width="5.2683796562144858cm""#,
            r#"svg:height="3cm""#,
            r#"draw:transform="rotate (0.3490658503989) translate (2.37745121368256cm 4.9914070513775011cm)""#,
        ]
    );
    assert!(!tag.contains("skewX"), "the transform keeps no skew: {tag}");
}

/// A polygon without a slant, flipped, is written as it was: its frame is held and its geometry takes the mirror.
#[test]
fn a_flipped_polygon_without_a_slant_keeps_its_attributes() {
    let mut misses = Vec::new();
    for (what, axes) in FLIPS {
        let dir = Dir::new();
        let mut s = open_flat(&dir, UNSLANTED_POLYGON);
        let id = first_shape(&s);
        flip(&mut s, id, axes);
        match through_diacraft(&dir, &mut s) {
            Err(why) => misses.push(format!("{what}: {why}")),
            Ok((bytes, _)) => {
                let content = content_of(&bytes);
                let tag = start_tag(&content, "custom-shape");
                let attrs = attributes_of(&tag, &["draw:transform", "svg:width", "svg:height"]);
                if attrs != [r#"draw:transform="translate(4cm 4cm)""#, r#"svg:width="4cm""#, r#"svg:height="3cm""#] {
                    misses.push(format!("{what}: the frame attributes are {attrs:?}"));
                }
                for (on, local) in [(axes.contains(&"horizontal"), "mirror-horizontal"), (axes.contains(&"vertical"), "mirror-vertical")] {
                    if content.contains(&format!("draw:{local}=\"true\"")) != on {
                        misses.push(format!("{what}: {local} is {on} in the drawing but not in the file: {content}"));
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} cases:\n{}", misses.len(), misses.join("\n"));
}
