//! **The faces of an outline are painted one over the other, each in its shade** (`docs/commands/file.md`): the front, the top and the side of a
//! cube, the top of a can and the turned corner of a sheet of an `.odg`, in a picture, in every file a drawing is saved in and after a new fill or theme; and a save into the `.odg` keeps the outline
//! of the file.
//!
//! Every outline is composed for the test.

use diacraft_doc::Shade;
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::pictures::bmp_alpha::exported_pixel;
use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save, save_loose};
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing};
use crate::{check_session, run};

const OUTLINES: [Outline; 4] = [
    (
        "cube",
        "M 0 20000 L 0 6000 6000 0 20000 0 20000 14000 14000 20000 Z N M 0 6000 L 6000 0 20000 0 14000 6000 Z N M 14000 20000 L 14000 6000 20000 0 20000 14000 Z N",
        &[(7000.0, 13000.0, 0), (10000.0, 3000.0, 20), (17000.0, 10000.0, -20)],
    ),
    (
        "can",
        "M 0 3000 Y 10000 0 X 20000 3000 L 20000 17000 Y 10000 20000 X 0 17000 Z N M 0 3000 Y 10000 0 X 20000 3000 Y 10000 6000 X 0 3000 Z N",
        &[(10000.0, 12000.0, 0), (10000.0, 3000.0, 40)],
    ),
    (
        "paper",
        "M 0 0 L 20000 0 20000 15000 15000 20000 0 20000 Z N M 15000 20000 L 16000 16000 C 17500 16500 19000 16000 20000 15000 Z N",
        &[(8000.0, 8000.0, 0), (16700.0, 17000.0, -20)],
    ),
    // Faces with no line of their own, and one line around the figure.
    (
        "can",
        "M 0 3000 L 10000 0 20000 3000 20000 20000 0 20000 Z S N M 0 3000 L 10000 0 20000 3000 10000 6000 Z S N M 0 3000 L 10000 0 20000 3000 20000 20000 0 20000 Z F N",
        &[(10000.0, 12000.0, 0), (10000.0, 4500.0, 40)],
    ),
];

/// The frame of the shape: its place and its side, in centimetres from the page's top left.
const FRAME: (f64, f64, f64) = (3.0, 4.0, 8.0);

/// The fill of the style `gr1`, and two others.
const BLUE: [u8; 3] = [0x34, 0x65, 0xa4];
const LIGHT: [u8; 3] = [0x72, 0x9f, 0xcf];
const GREEN: [u8; 3] = [0, 0xaa, 0];

/// The type, the path and, in its view box of 20,000 by 20,000, a point of each part with the shade of the part, the figure's first.
type Outline = (&'static str, &'static str, &'static [(f64, f64, i8)]);

fn element(ty: &str, path: &str) -> String {
    let (x, y, side) = FRAME;
    format!(
        "<draw:custom-shape draw:style-name=\"gr1\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"S\" svg:width=\"{side}cm\" svg:height=\"{side}cm\" svg:x=\"{x}cm\" svg:y=\"{y}cm\"><text:p/><draw:enhanced-geometry svg:viewBox=\"0 0 20000 20000\" draw:type=\"{ty}\" draw:enhanced-path=\"{path}\"/></draw:custom-shape>"
    )
}

/// The colours of a picture of the page at the points `at` of the shape's view box.
fn colours(s: &mut Session, dir: &Dir, at: &[(f64, f64, i8)]) -> Vec<[u8; 3]> {
    let out = dir.path("page.png");
    run(s, "file.export", json!({ "path": out, "dpi": 96 }));
    let png = std::fs::read(&out).unwrap();
    let (x, y, side) = FRAME;
    let pixel = |u: f64, v: f64| exported_pixel(&png, (x + u / 20000.0 * side) / 2.54, (29.7 - y - v / 20000.0 * side) / 2.54);
    at.iter()
        .map(|(u, v, _)| {
            let [r, g, b, a] = pixel(*u, *v);
            assert_eq!(a, 0xff);
            [r, g, b]
        })
        .collect()
}

/// The fill `fill` as the shades of the points `at` make it.
fn shades(fill: [u8; 3], at: &[(f64, f64, i8)]) -> Vec<[u8; 3]> {
    at.iter().map(|(_, _, percent)| Shade { percent: *percent, by_letter: false }.of_channels(fill)).collect()
}

#[test]
fn the_faces_of_a_cube_have_the_colours_that_the_table_gives() {
    let (ty, path, points) = OUTLINES[0];
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&element(ty, path)));
    assert_eq!(colours(&mut s, &dir, points), [BLUE, [0x53, 0x7e, 0xb6], [0x2a, 0x51, 0x83]]);
    let id = id_of(s.document().unwrap(), 0, "S");
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#729fcf" }));
    assert_eq!(colours(&mut s, &dir, points), [LIGHT, [0x8b, 0xb0, 0xd9], [0x5b, 0x7f, 0xa6]]);
}

#[test]
fn every_file_a_drawing_is_saved_in_keeps_the_faces_and_a_new_fill_or_theme_colours_them() {
    for (ty, path, points) in OUTLINES {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&element(ty, path)));
        assert_eq!(colours(&mut s, &dir, points), shades(BLUE, points), "{ty}");
        // The other files a drawing is saved in show the same, to whoever opens them with DiaCraft.
        for name in ["b.vsdx", "b.diacraft", "b.odg"] {
            run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
            let mut other = Session::isolated();
            run(&mut other, "file.open", json!({ "path": dir.path(name) }));
            assert_eq!(colours(&mut other, &dir, points), shades(BLUE, points), "{ty} in {name}");
        }
        let id = id_of(s.document().unwrap(), 0, "S");
        run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#00aa00" }));
        assert_eq!(colours(&mut s, &dir, points), shades(GREEN, points), "{ty}");
        run(&mut s, "theme.apply", json!({ "theme": "fernwood", "scope": "all" }));
        run(&mut s, "shape.format", json!({ "ids": [id], "fill": "theme:accent2" }));
        let themed = colours(&mut s, &dir, points);
        assert!(themed[0] != GREEN && themed[0] != BLUE, "{ty}: {themed:?}");
        assert_eq!(themed, shades(themed[0], points), "{ty}");
        check_session(&s).unwrap();
    }
}

/// The open is no edit, and an edit of the shape leaves the outline of the file as it is written.
#[test]
fn a_save_into_the_odg_keeps_the_outline_of_the_file() {
    for (ty, path, points) in OUTLINES {
        let dir = Dir::new();
        let bytes = Drawing::new().page(&element(ty, path)).bytes();
        let mut s = open_bytes_in(&dir, "a.odg", &bytes);
        assert!(!s.is_dirty());
        assert_eq!(save_loose(&mut s)["edited"], false);
        assert_eq!(dir.read("a.odg"), bytes, "{ty}");
        let id = id_of(s.document().unwrap(), 0, "S");
        run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#00aa00" }));
        save(&mut s);
        let content = content_of(&dir.read("a.odg"));
        assert!(content.contains(&format!("draw:type=\"{ty}\" draw:enhanced-path=\"{path}\"")), "{ty}: {content}");
        assert!(!content.contains("DiaCraftFaces"), "{ty}: {content}");
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": dir.path("a.odg") }));
        assert_eq!(colours(&mut again, &dir, points), shades(GREEN, points), "{ty}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        check_session(&s).unwrap();
    }
}
