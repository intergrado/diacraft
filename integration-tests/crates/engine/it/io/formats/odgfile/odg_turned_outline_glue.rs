//! **A connector glued to a glue point of a turned polygon, path or frame of an `.odg` ends on the shape in the file, for a program that reads nothing of DiaCraft's**.
//! LibreOffice places a `draw:glue-point` on the box the shape takes up on the page, so a turn made in the session moves it unless the save writes it again.
//!
//! A person's steps are taken here through the commands: open, turn, flip or resize, save, open again. Each file is read **without DiaCraft's data**, as another program has it, and the glue
//! point must be where the session has it on the page, with the connector's stated end on it.

use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_clean, assert_saves_again_as_no_edit};
use crate::io::formats::odgfile::odg_frameglue::{POINT, connector, elements, inches, model_end, shape_of, stated_end};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, without_ours};

const KINDS: [&str; 5] = ["polygon", "polyline", "path", "text frame", "picture frame"];

/// What a person does to the shape.
const EDITS: [&str; 9] = ["turn 30", "turn 90", "turn 180", "turn -75", "flip across", "flip down", "flip and turn", "turn and resize", "resize"];

/// How the drawing reaches its next `.odg`: saved into its own file, or by way of a `.diacraft` file, whose Save As has no file to write into.
const ROUTES: [&str; 2] = ["into the file", "from the model"];

/// The shape `S` of `kind`, 4 cm by 2 cm at (4 cm, 4 cm), with a glue point of the id 5. The outlines are a triangle and a hump, whose box is not their frame's once they are turned.
fn shape(kind: &str) -> String {
    let made = shape_of(kind, &POINT.replace("draw:id=\"4\"", "draw:id=\"5\""), None);
    match kind {
        "polygon" => made.replace("0,0 4000,0 4000,2000 0,2000", "0,2000 1000,0 4000,2000"),
        "polyline" => made.replace("0,0 4000,0 4000,2000 0,2000 0,0", "0,2000 1000,0 4000,2000"),
        "path" => made.replace("M 0 0 L 4000 0 4000 2000 0 2000 Z", "M 0 2000 C 0 0 4000 0 4000 2000 Z"),
        _ => made,
    }
}

/// The page of `kind`'s shape and the connector `C` glued to its point.
fn drawing(kind: &str) -> Drawing {
    Drawing::new().page(&format!("{}{}", shape(kind), connector("C", "s1", Some(5), (1.0, 1.0), (7.0, 4.0))))
}

fn open_by(route: &str, dir: &Dir, drawing: &Drawing) -> Session {
    let mut s = open_drawing(dir, drawing);
    if route == "into the file" {
        return s;
    }
    run(&mut s, "file.save_as", json!({ "path": dir.path("through.diacraft") }));
    opened(&dir.path("through.diacraft"))
}

/// Saves the session as `a.odg` of `dir` by its route, and gives the file.
fn save_by(route: &str, dir: &Dir, s: &mut Session) -> Result<(serde_json::Value, Vec<u8>), String> {
    let saved =
        if route == "into the file" { s.execute("file.save", &json!({})) } else { s.execute("file.save_as", &json!({ "path": dir.path("a.odg") })) };
    saved.map(|said| (said, dir.read("a.odg"))).map_err(|e| format!("{e:?}"))
}

fn turn(s: &mut Session, degrees: f64) {
    let id = id_of(s.document().unwrap(), 0, "S");
    run(s, "shape.rotate", json!({ "ids": [id], "angle": degrees }));
}

fn edit(s: &mut Session, what: &str) {
    let id = id_of(s.document().unwrap(), 0, "S");
    let flip = |s: &mut Session, axis: &str| drop(run(s, "shape.flip", json!({ "ids": [id], "axis": axis })));
    let resize = |s: &mut Session| {
        let f = diacraft_engine::draw::shape_frame(s.document().unwrap(), s.document().unwrap().pages.get(0).unwrap().id, id).expect("a frame");
        run(s, "shape.resize", json!({ "id": id, "x": f.x, "y": f.y, "width": f.width * 1.5, "height": f.height * 0.8 }));
    };
    match what {
        "flip across" => flip(s, "horizontal"),
        "flip down" => flip(s, "vertical"),
        "flip and turn" => {
            flip(s, "horizontal");
            turn(s, 40.0);
        }
        "turn and resize" => {
            turn(s, 30.0);
            resize(s);
        }
        "resize" => resize(s),
        other => turn(s, other.strip_prefix("turn ").and_then(|d| d.parse().ok()).expect("a turn")),
    }
}

/// Where the glue point (row 5) of `S` is on the page, inches, by the cells of the session.
fn point_on_page(s: &Session) -> (f64, f64) {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap();
    let id = id_of(doc, 0, "S");
    let shape = page.shapes.iter().find(|x| x.id == id).unwrap();
    let rows = shape.sheet.sections.iter().filter(|x| x.name.as_str() == "Connection").flat_map(|x| x.rows.iter());
    let row = rows.into_iter().find(|r| r.ix == Some(5)).expect("the row of the glue point 5");
    let at = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()?.number()).expect("a coordinate");
    let f = diacraft_engine::draw::shape_frame(doc, page.id, id).expect("a frame");
    let (x, y) = (at("X") - f.width / 2.0, at("Y") - f.height / 2.0);
    let (x, y) = (if f.flip_x { -x } else { x }, if f.flip_y { -y } else { y });
    let (sn, cs) = f.angle.sin_cos();
    (f.pin_x + x * cs - y * sn, f.pin_y + x * sn + y * cs)
}

/// Holds the file `bytes` against the session: read without DiaCraft's data, its glue point 5 is where the session has it, and the connector's stated end is the session's.
fn holds(s: &Session, bytes: &[u8]) -> Result<(), String> {
    let dir = Dir::new();
    let plain = open_bytes_in(&dir, "plain.odg", &without_ours(bytes));
    let (want, got) = (point_on_page(s), point_on_page(&plain));
    if (want.0 - got.0).hypot(want.1 - got.1) > 1.0e-6 {
        return Err(format!("the file has the glue point at {got:?} inches, the session at {want:?}"));
    }
    let (want, got) = (model_end(s, "C"), stated_end(&content_of(bytes), "C"));
    if (want.0 - got.0).hypot(want.1 - got.1) > 1.0e-4 {
        return Err(format!("the file has the connector's end at {got:?} inches, the session at {want:?}"));
    }
    Ok(())
}

/// The one glue point element of the file: `svg:x` and `svg:y`, inches.
fn said(bytes: &[u8]) -> (f64, f64) {
    let content = content_of(bytes);
    let tags = elements(&content, "draw:glue-point");
    assert_eq!(tags.len(), 1, "one glue point: {tags:?}");
    let length = |name: &str| {
        let from = tags[0].find(&format!(" {name}=\"")).expect("a place") + name.len() + 3;
        inches(&tags[0][from..from + tags[0][from..].find('"').expect("its end")])
    };
    (length("svg:x"), length("svg:y"))
}

/// **Every kind, every edit, both ways of saving**: the save is made, and the connector's glue point and end are where the session has them for a program that knows nothing of DiaCraft.
#[test]
fn a_connector_on_a_glue_point_of_a_turned_polygon_path_or_frame_ends_on_the_shape_for_another_program() {
    let mut misses = Vec::new();
    for kind in KINDS {
        for what in EDITS {
            for route in ROUTES {
                let dir = Dir::new();
                let mut s = open_by(route, &dir, &drawing(kind));
                edit(&mut s, what);
                match save_by(route, &dir, &mut s).and_then(|(_, bytes)| holds(&s, &bytes)) {
                    Ok(()) => {}
                    Err(why) => misses.push(format!("a {kind}, {what}, {route}: {why}")),
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// The check after the save finds nothing, a save with no edit after it keeps every byte, in the session and in one that opens the file anew.
#[test]
fn a_turned_shape_with_a_glue_point_saves_again_with_no_edit_as_the_same_bytes() {
    for kind in KINDS {
        for what in ["turn 30", "turn 90", "flip across", "turn and resize"] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(kind));
            edit(&mut s, what);
            let (said, bytes) = save_by("into the file", &dir, &mut s).unwrap_or_else(|e| panic!("a {kind}, {what}: {e}"));
            assert_clean(&said, &format!("a {kind}, {what}"));
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
            let mut again = opened(&dir.path("a.odg"));
            let said = run(&mut again, "file.save", json!({}));
            assert_eq!(said["edited"], false, "a {kind}, {what}: opened anew and saved with no edit: {said}");
            assert_eq!(dir.read("a.odg"), bytes, "a {kind}, {what}: the same bytes");
        }
    }
}

/// An undo of the turn after its save, saved: the point is back at the numbers the file had.
#[test]
fn an_undo_of_a_saved_turn_saves_the_glue_point_where_the_file_had_it() {
    for kind in KINDS {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(kind));
        let before = said(&dir.read("a.odg"));
        turn(&mut s, 30.0);
        let (_, turned) = save_by("into the file", &dir, &mut s).unwrap_or_else(|e| panic!("a {kind}: {e}"));
        let moved = said(&turned);
        assert!((moved.0 - before.0).hypot(moved.1 - before.1) > 0.01, "a {kind}: the turn writes the point elsewhere on the box: {moved:?}");
        run(&mut s, "edit.undo", json!({}));
        let (_, undone) = save_by("into the file", &dir, &mut s).unwrap_or_else(|e| panic!("a {kind}, undone: {e}"));
        let after = said(&undone);
        assert!((after.0 - before.0).hypot(after.1 - before.1) < 1.0e-5, "a {kind}: undone, the point is at {after:?}, the file had {before:?}");
        holds(&s, &undone).unwrap_or_else(|why| panic!("a {kind}, undone: {why}"));
    }
}

/// **A second turn, after the file was closed and opened again**: DiaCraft's data then holds the rows of an outline, and its glue point elements must still be written for the new turn.
#[test]
fn a_shape_turned_saved_opened_again_and_turned_further_keeps_its_glue_point_on_the_shape() {
    let mut misses = Vec::new();
    for kind in KINDS {
        for route in ROUTES {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(kind));
            turn(&mut s, 30.0);
            save_by("into the file", &dir, &mut s).unwrap_or_else(|e| panic!("a {kind}: {e}"));
            let mut s = opened(&dir.path("a.odg"));
            if route == "from the model" {
                run(&mut s, "file.save_as", json!({ "path": dir.path("again.diacraft") }));
                s = opened(&dir.path("again.diacraft"));
            }
            turn(&mut s, 70.0);
            if let Err(why) = save_by(route, &dir, &mut s).and_then(|(_, bytes)| holds(&s, &bytes)) {
                misses.push(format!("a {kind}, {route}: {why}"));
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}

/// Writes the files a person opens in LibreOffice into the folder `TURNEDGLUE_OUT` names, with a table of where the connector `C` of each ends (centimetres from the page's top left): a shape of
/// each sort, turned by 30 degrees, saved into its file, by way of a `.diacraft` file, and resized while it is turned.
#[test]
#[ignore = "writes files for a look in LibreOffice"]
fn write_the_turned_shapes_for_libreoffice() {
    let out = std::path::PathBuf::from(std::env::var("TURNEDGLUE_OUT").expect("TURNEDGLUE_OUT names a folder"));
    let mut table = String::from("file\tend_x_cm\tend_y_cm\n");
    for (name, kind, what, route) in [
        ("polygon-turned.odg", "polygon", "turn 30", "into the file"),
        ("path-turned-and-resized.odg", "path", "turn and resize", "from the model"),
        ("text-frame-turned.odg", "text frame", "turn 30", "into the file"),
    ] {
        let dir = Dir::new();
        let mut s = open_by(route, &dir, &drawing(kind));
        edit(&mut s, what);
        let (_, bytes) = save_by(route, &dir, &mut s).unwrap_or_else(|e| panic!("{name}: {e}"));
        holds(&s, &bytes).unwrap_or_else(|why| panic!("{name}: {why}"));
        std::fs::write(out.join(name), &bytes).expect("the file");
        let end = model_end(&s, "C");
        table.push_str(&format!("{name}\t{:.4}\t{:.4}\n", end.0 * 2.54, end.1 * 2.54));
    }
    std::fs::write(out.join("expected-ends.tsv"), table).expect("the table");
}
