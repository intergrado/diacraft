//! A shape with two ends whose `Width` is typed over is saved into the `.odg` that it was opened from: a line, a connector and a figure that the file has as the outline it draws.
//! Its ends stay where they are, and its frame is another between them. The element is the one that the first save of the same drawing writes, and the file reads back with the frame that the session
//! has. So is a shape that is glued to another and goes with it, and a member of a group.

use diacraft_engine::{Session, check};
use serde_json::json;

use crate::io::check::save_check_misses::named;
use crate::io::formats::odgfile::odg_file::refused;
use crate::io::formats::odgfile::odg_resized_masters::differences;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in};

/// The width that is typed.
const WIDTH: &str = "7 cm";

/// The attributes that say where an element is and what it draws, each with how far a number of it may be from another save's: a length in millimeters, or a step of a path, a hundredth of one.
const SAID: [(&str, f64); 11] = [
    ("svg:x", 0.011),
    ("svg:y", 0.011),
    ("svg:width", 0.011),
    ("svg:height", 0.011),
    ("svg:x1", 0.011),
    ("svg:y1", 0.011),
    ("svg:x2", 0.011),
    ("svg:y2", 0.011),
    ("svg:viewBox", 1.01),
    ("svg:d", 1.01),
    ("draw:points", 1.01),
];

/// What a person does to a drawing whose shapes have these numbers.
type Edit = dyn Fn(&mut Session, &[u32]);

/// The first element of `content` that a shape with two ends is written as: its kind, and the numbers of its attributes, each by its place in [`SAID`].
fn element(content: &str) -> (&'static str, Vec<(usize, Vec<f64>)>) {
    let page = content.split_once("<draw:page ").unwrap().1;
    let found = ["line", "connector", "polyline", "path"].into_iter().filter_map(|kind| Some((page.find(&format!("<draw:{kind} "))?, kind)));
    let (at, kind) = found.min().unwrap_or_else(|| panic!("no shape with two ends: {page}"));
    let tag = page.split_at(at).1.split_once('>').unwrap().0;
    let numbers = |text: &str| text.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-'))).filter_map(|n| n.parse().ok()).collect();
    let said = |name: &str| Some(tag.split_once(&format!(" {name}=\""))?.1.split_once('"')?.0);
    (kind, SAID.iter().enumerate().filter_map(|(at, (name, _))| Some((at, numbers(said(name)?)))).collect())
}

/// Asserts that the first shape with two ends of the two files is the same element, at the same place and with the same path.
#[track_caller]
fn assert_same_element(here: &str, fresh: &str, what: &str) {
    type Said = (usize, Vec<f64>);
    let ((kind, said), (fresh_kind, fresh_said)) = (element(here), element(fresh));
    let same = |(a, b): (&Said, &Said)| {
        let slack = SAID[a.0].1;
        a.0 == b.0 && a.1.len() == b.1.len() && a.1.iter().zip(&b.1).all(|(p, q)| (p - q).abs() <= slack)
    };
    assert!(
        kind == fresh_kind && said.len() == fresh_said.len() && said.iter().zip(&fresh_said).all(same),
        "{what}: a {kind} of {said:?} in the file, and a {fresh_kind} of {fresh_said:?} as a first save writes it"
    );
}

/// A drawing with the masters `(stencil, master)` in a row, each two inches higher than the one before it: the session and the number of each shape.
fn drawing(masters: &[(&str, &str)]) -> (Session, Vec<u32>) {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let mut ids = Vec::new();
    for ((stencil, master), at) in masters.iter().zip([0.0, 1.0, 2.0]) {
        let place = json!({ "master": master, "stencil": stencil, "page": page, "x": 4.0 + 3.0 * at, "y": 4.0 + 2.0 * at });
        ids.push(u32::try_from(run(&mut s, "shape.drop", place)["id"].as_u64().unwrap()).unwrap());
    }
    (s, ids)
}

/// **The same edit before the first save and in the file that was opened**: the drawing of `masters`, made ready by `ready`, is saved, opened, edited by `edit` and saved into the file. → The content of
/// that file and of the first save of a drawing that was edited before it. Fails when the file does not read back as the session has it.
#[track_caller]
fn saved_both_ways(masters: &[(&str, &str)], ready: &Edit, edit: &Edit, what: &str) -> (String, String) {
    let dir = Dir::new();
    let first = |name: &str, edits: &[&Edit]| {
        let (mut s, ids) = drawing(masters);
        edits.iter().for_each(|edit| edit(&mut s, &ids));
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        ids
    };
    first("fresh.odg", &[ready, edit]);
    let ids = first("a.odg", &[ready]);
    let mut s = open_bytes_in(&dir, "here.odg", &dir.read("a.odg"));
    edit(&mut s, &ids);
    if let Err(refused) = s.execute("file.save", &json!({})) {
        panic!("{what}: the save is refused: {refused}");
    }
    let read = open_bytes_in(&dir, "read.odg", &dir.read("here.odg"));
    let faults = differences(s.document().unwrap(), read.document().unwrap(), |id| format!("{what}, shape {id}"));
    assert!(faults.is_empty(), "{}", faults.join("\n"));
    let connects = |s: &Session| s.document().unwrap().pages.get(0).unwrap().connects.len();
    assert_eq!(connects(&read), connects(&s), "{what}: the connections");
    (content_of(&dir.read("here.odg")), content_of(&dir.read("fresh.odg")))
}

fn type_width(s: &mut Session, ids: &[u32]) {
    run(s, "sheet.set_cell", json!({ "id": ids[0], "cell": "Width", "formula": WIDTH }));
}

/// The first shape glued by its end to a point of the second.
fn glue(s: &mut Session, ids: &[u32]) {
    run(s, "connector.reconnect", json!({ "id": ids[0], "end": "end", "target": { "id": ids[1], "point": 0 } }));
}

/// Two connectors, a line, and two figures that the file has as a path and as a polyline: each is written as the first save of the same drawing writes it. The connectors are straight ones: a long
/// level one of right angles steps out of its line in a drawing that is new, and is straight in one that came from an `.odg`, as LibreOffice routes it.
#[test]
fn a_shape_with_two_ends_is_saved_with_the_width_that_was_typed() {
    for (stencil, master, kind) in [
        ("bpmn", "bpmn.sequence-flow", "connector"),
        ("uml-usecase", "uml-usecase.association", "connector"),
        ("arrows", "arrows.flexible", "line"),
        ("arrows", "arrows.simple", "path"),
        ("cause-effect", "cause-effect.category-1", "polyline"),
    ] {
        let straight = move |s: &mut Session, ids: &[u32]| {
            if kind == "connector" {
                run(s, "connector.style", json!({ "ids": [ids[0]], "style": "straight" }));
            }
        };
        let (here, fresh) = saved_both_ways(&[(stencil, master)], &straight, &type_width, master);
        assert_same_element(&here, &fresh, master);
        assert_eq!(element(&here).0, kind, "{master}");
    }
}

/// A width that is typed and taken back, with a save after each: the file has the path that it had first.
#[test]
fn a_figure_whose_width_is_taken_back_has_its_first_path_in_the_file() {
    let dir = Dir::new();
    let (mut s, ids) = drawing(&[("arrows", "arrows.simple")]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let first = content_of(&dir.read("a.odg"));
    let mut s = open_bytes_in(&dir, "here.odg", &dir.read("a.odg"));
    type_width(&mut s, &ids);
    run(&mut s, "file.save", json!({}));
    assert_ne!(element(&content_of(&dir.read("here.odg"))), element(&first), "the arrow is longer in the file");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "file.save", json!({}));
    assert_same_element(&content_of(&dir.read("here.odg")), &first, "the arrow as it was");
}

/// A callout whose end is glued to a rectangle: another width of it is saved, and so is a move of the rectangle, which takes the end of the callout with it.
#[test]
fn a_glued_callout_is_saved_with_its_width_and_after_a_move_of_what_it_is_glued_to() {
    let masters = [("annotations", "annotations.callout-straight"), ("basic", "rectangle")];
    let moved: &Edit = &|s, ids| {
        run(s, "shape.move", json!({ "ids": [ids[1]], "dx": 1.0, "dy": -1.0 }));
    };
    let wider: &Edit = &type_width;
    for (what, edit) in [("a wider callout", wider), ("a callout whose shape was moved", moved)] {
        let (here, fresh) = saved_both_ways(&masters, &glue, edit, what);
        assert_same_element(&here, &fresh, what);
        assert_eq!(element(&here).0, "connector", "{what}");
    }
}

/// An arrow in a group is the outline it draws, as one of the page is, and is written so again.
#[test]
fn a_member_of_a_group_is_saved_with_the_width_that_was_typed() {
    let grouped: &Edit = &|s, ids| {
        run(s, "shape.group", json!({ "ids": ids }));
    };
    let (here, fresh) = saved_both_ways(&[("arrows", "arrows.simple"), ("basic", "rectangle")], grouped, &type_width, "an arrow in a group");
    assert_same_element(&here, &fresh, "an arrow in a group");
}

/// A row of a line's outline put elsewhere makes a figure of the line, which the file has as the outline it draws, and so does a line that stops halfway. **A level line that stops halfway has no
/// outline**, because its box has no height: the file would have it as a line all the way, so the save is refused in words and the file stays as it was.
#[test]
fn a_line_whose_outline_is_edited_is_saved_as_what_it_draws() {
    let cases = [([5, 2], "Geometry1.Y2", "1 cm", true), ([5, 4], "Geometry1.X2", "Width*0.5", true), ([5, 2], "Geometry1.X2", "Width*0.5", false)];
    for (end, cell, formula, is_saved) in cases {
        let dir = Dir::new();
        let line = || {
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({}));
            let page = s.document().unwrap().pages.get(0).unwrap().id;
            let made = run(&mut s, "shape.draw", json!({ "page": page, "tool": "line", "points": [[2, 2], end] }));
            (s, made["id"].clone())
        };
        let (mut s, id) = line();
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        let bend = |s: &mut Session| run(s, "sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
        let was = dir.read("a.odg");
        let mut s = open_bytes_in(&dir, "here.odg", &was);
        bend(&mut s);
        if !is_saved {
            let words = refused(&mut s);
            assert!(words.contains("a drawn line was changed in a way its form in this file cannot follow"), "{cell}: {words}");
            assert_eq!(dir.read("here.odg"), was, "{cell}");
            continue;
        }
        let (mut anew, _) = line();
        bend(&mut anew);
        run(&mut anew, "file.save_as", json!({ "path": dir.path("fresh.odg") }));
        run(&mut s, "file.save", json!({}));
        let here = content_of(&dir.read("here.odg"));
        assert_same_element(&here, &content_of(&dir.read("fresh.odg")), cell);
        assert_eq!(element(&here).0, "polyline", "{cell}: {here}");
        let read = open_bytes_in(&dir, "read.odg", &dir.read("here.odg"));
        let faults = differences(s.document().unwrap(), read.document().unwrap(), |id| format!("{cell} of shape {id}"));
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    }
}

/// A width that the shape guards is not typed over, and a save writes nothing for it.
#[test]
fn a_guarded_width_stays_and_the_file_is_as_it_was() {
    let dir = Dir::new();
    let (mut s, ids) = drawing(&[("blocks", "connectors.single-arrowhead")]);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let was = dir.read("a.odg");
    let mut s = open_bytes_in(&dir, "here.odg", &was);
    let refused = s.execute("sheet.set_cell", &json!({ "id": ids[0], "cell": "Width", "formula": WIDTH })).expect_err("the width is guarded");
    assert!(refused.to_string().contains("the cell Width is guarded"), "{refused}");
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["edited"], false, "{saved}");
    assert_eq!(dir.read("here.odg"), was);
}

/// A connector of another program that says no path, with words and with none, in the package and in the flat file: the width that is typed is the one between its ends in the file.
#[test]
fn a_connector_of_another_program_that_says_no_path_is_saved_with_the_width_that_was_typed() {
    let mut found = Vec::new();
    for kind in ["", r#" draw:type="line""#, r#" draw:type="curve""#] {
        for path in ["", r#" svg:d="M3000 4000h3000v3000h3000" svg:viewBox="0 0 6001 3001""#] {
            for words in ["<text:p>word</text:p>", "<text:p/>"] {
                let element = format!(
                    r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="A"{kind} svg:x1="3cm" svg:y1="4cm" svg:x2="9cm" svg:y2="7cm"{path}>{words}</draw:connector>"#
                );
                let drawing = Drawing::new().page(&element);
                for (name, bytes) in [("a.odg", drawing.bytes()), ("a.fodg", drawing.flat_bytes())] {
                    let dir = Dir::new();
                    let mut s = open_bytes_in(&dir, name, &bytes);
                    let id = id_of(s.document().unwrap(), 0, "A");
                    type_width(&mut s, &[id]);
                    let what = format!("{name},{kind}{path}, {words}");
                    let said = match s.execute("file.save", &json!({})) {
                        Ok(said) => said,
                        Err(refused) => {
                            found.push(format!("{what}: refused: {refused}"));
                            continue;
                        }
                    };
                    let read = open_bytes_in(&dir, &format!("read-{name}"), &dir.read(name));
                    found.extend(differences(s.document().unwrap(), read.document().unwrap(), |id| format!("{what}, shape {id}")));
                    if said["checked"]["done"] != true || !named(&said).is_empty() {
                        let places = check::explain_odg(s.document().unwrap(), read.document().unwrap());
                        found.push(format!("{what}: {} {places:?}", said["checked"]));
                    }
                }
            }
        }
    }
    assert!(found.is_empty(), "{}", found.join("\n"));
}
