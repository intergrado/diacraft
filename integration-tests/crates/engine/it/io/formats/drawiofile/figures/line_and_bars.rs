//! Shapes of draw.io's own with a line, bars, round corners or a part of the box for the label, opened, saved, edited and opened again (M-KEEP).

use std::sync::Arc;

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::check_session;
use crate::io::formats::drawiofile::drawio_library::{close, file_of, lab, number, opened, saved, shapes};
use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, reopen, save, style_of};
use crate::run;
use crate::support::native_common::Dir;

const WRAP: &str = "html=1;whiteSpace=wrap;";

/// A label long enough to break between the bars of a small box.
const WORDS: &str = "A label that is long enough to break into more than one line";

/// The saved cell of the first shape, which a shape with no draw.io name has too.
fn first_cell(doc: &Document) -> String {
    format!("s{}", shapes(doc)[0].id)
}

/// The page and the id of the shape at `index` of the first page.
fn at(session: &Session, index: usize) -> (u32, u32) {
    let doc = session.document().unwrap();
    (doc.first_foreground_page().unwrap().id, shapes(doc)[index].id)
}

fn set(session: &mut Session, index: usize, cell: &str, formula: &str) {
    let (page, id) = at(session, index);
    run(session, "sheet.set_cell", json!({"id": id, "page": page, "cell": cell, "formula": formula}));
}

/// A file with the shape of `style` in a box of `w` by `h` px, and a plain box beside it for an edit elsewhere.
fn two(style: &str, (w, h): (f64, f64), label: &str) -> Vec<u8> {
    let other = lab("b", "rounded=0;", "", 400.0, 100.0, 80.0, 40.0);
    file_of(&format!("{}{other}", lab("a", &format!("{style}{WRAP}"), label, 100.0, 100.0, w, h)))
}

/// The value of a cell of a shape, or `default` for a cell it has not.
fn cell_or(shape: &Shape, cell: &str, default: f64) -> f64 {
    let value = shape.sheet.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    value.unwrap_or(default)
}

/// Where the words of a shape stand: the text block less its margins, as left, bottom, right and top, in inches from the shape's lower left corner.
fn words(shape: &Shape) -> [f64; 4] {
    let (w, h) = (number(shape, "Width"), number(shape, "Height"));
    let (held, high) = (cell_or(shape, "TxtWidth", w), cell_or(shape, "TxtHeight", h));
    let left = cell_or(shape, "TxtPinX", w / 2.0) - cell_or(shape, "TxtLocPinX", held / 2.0);
    let low = cell_or(shape, "TxtPinY", h / 2.0) - cell_or(shape, "TxtLocPinY", high / 2.0);
    let margin = |cell: &str| cell_or(shape, cell, 0.0);
    [left + margin("LeftMargin"), low + margin("BottomMargin"), left + held - margin("RightMargin"), low + high - margin("TopMargin")]
}

/// The places of the rows of the sections with no fill, in inches: the lines and the bars.
fn strokes(shape: &Shape) -> Vec<(f64, f64)> {
    let flag = |section: &diacraft_doc::Section, name: &str| {
        section.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number) == Some(1.0)
    };
    let value = |row: &diacraft_doc::Row, name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    let lines = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && flag(s, "NoFill"));
    lines.flat_map(|s| s.rows.iter().filter_map(|row| value(row, "X").zip(value(row, "Y")))).collect()
}

#[track_caller]
fn near(got: &[f64], want: &[f64], what: &str) {
    assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-4), "{what}: {got:?} is not {want:?}");
}

#[track_caller]
fn same_drawing(got: &Arc<Shape>, want: &Arc<Shape>, what: &str) {
    // A file may give the places back in another order.
    let flat = |shape: &Shape| {
        let mut places = strokes(shape);
        places.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        places.into_iter().flat_map(|(x, y)| [x, y]).collect::<Vec<_>>()
    };
    near(&flat(got), &flat(want), &format!("{what}: the lines"));
    near(&words(got), &words(want), &format!("{what}: the words"));
}

/// The style the save writes for the first shape of `doc`.
fn written(doc: &Document) -> (String, String) {
    let xml = saved(doc);
    let id = first_cell(doc);
    (xml, id)
}

#[test]
fn an_upright_line_and_bars_in_px_go_back_with_their_keys_and_open_the_same() {
    for (style, name, keys) in [
        ("shape=lineEllipse;line=vertical;", "lineEllipse", [("line", "vertical"), ("line", "vertical")]),
        ("shape=process2;fixedSize=1;size=20;", "process2", [("size", "20"), ("fixedSize", "1")]),
    ] {
        let (mut s, _dir, _) = opened("own.drawio", &two(style, (120.0, 60.0), "Text"));
        let first = shapes(s.document().unwrap())[0].clone();
        // With no edit, and after an edit of another shape.
        for round in ["no edit", "an edit elsewhere"] {
            let doc = s.document().unwrap();
            let (xml, id) = written(doc);
            let out = style_of(&xml, &id);
            assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{round}: {out}");
            for (key, value) in keys {
                assert_eq!(key_of(&xml, &id, key).as_deref(), Some(value), "{round}: {out}");
            }
            let back = reopen(&xml);
            same_drawing(&shapes(&back)[0], &first, &format!("{style} after {round}"));
            set(&mut s, 1, "Width", "1.5");
        }
        assert_eq!(check_session(&s), Ok(()));
    }
}

/// A rounded shape of the table keeps `rounded=1` through a save, with and without an edit of its words.
#[test]
fn a_rounded_shape_of_the_table_keeps_its_key_through_a_save_and_an_edit_of_its_words() {
    for name in ["process2", "tape", "or", "xor", "dataStorage"] {
        for edited in [false, true] {
            let (mut s, _dir, _) = opened("own.drawio", &two(&format!("shape={name};rounded=1;"), (120.0, 60.0), "Text"));
            if edited {
                let (_, id) = at(&s, 0);
                run(&mut s, "shape.set_text", json!({"id": id, "text": "Edited"}));
            }
            let (xml, id) = written(s.document().unwrap());
            let out = style_of(&xml, &id);
            assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "{name} edited={edited}: {out}");
            assert_eq!(key_of(&xml, &id, "rounded").as_deref(), Some("1"), "{name} edited={edited}: {out}");
        }
    }
}

#[test]
fn a_resize_keeps_the_line_in_the_middle_and_the_bars_in_px() {
    let (mut s, _dir, _) = opened("own.drawio", &two("shape=lineEllipse;line=vertical;", (100.0, 60.0), "Text"));
    set(&mut s, 0, "Width", "2");
    near(&strokes(&shapes(s.document().unwrap())[0]).iter().map(|(x, _)| *x).collect::<Vec<_>>(), &[1.0, 1.0], "the line at 100 px");

    let (mut s, _dir, _) = opened("own.drawio", &two("shape=process2;fixedSize=1;size=20;", (120.0, 60.0), "Text"));
    set(&mut s, 0, "Width", "2.4");
    set(&mut s, 0, "Height", "1.2");
    let shape = shapes(s.document().unwrap())[0].clone();
    near(&strokes(&shape).iter().map(|(x, _)| *x).collect::<Vec<_>>(), &[0.2, 0.2, 2.2, 2.2], "the bars at 20 and 220 px");
    close(number(&shape, "TxtWidth"), 2.0, "the label is between them");
    let (xml, id) = written(s.document().unwrap());
    assert_eq!(key_of(&xml, &id, "size").as_deref(), Some("20"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "fixedSize").as_deref(), Some("1"));
    assert_eq!(check_session(&s), Ok(()));
}

/// The corners of the four shapes that round as a box are the same after every save.
#[test]
fn the_round_corners_of_a_box_are_the_same_after_every_save_and_open() {
    for (name, rounding, arc, absolute) in [
        ("ext", 0.09, "18", Some("1")),
        ("plus", 0.09, "18", Some("1")),
        ("associativeEntity", 0.09, "18", Some("1")),
        ("internalStorage", 0.09, "18", Some("1")),
        ("corner", 0.1, "20", None),
    ] {
        let mut doc = reopen(&String::from_utf8(two(&format!("shape={name};rounded=1;"), (120.0, 60.0), "")).unwrap());
        close(number(&shapes(&doc)[0], "Rounding"), rounding, name);
        for round in 1..=2 {
            let (xml, id) = written(&doc);
            let out = style_of(&xml, &id);
            assert_eq!(key_of(&xml, &id, "shape").as_deref(), Some(name), "round {round}: {out}");
            assert_eq!(key_of(&xml, &id, "rounded").as_deref(), Some("1"), "{name} round {round}: {out}");
            assert_eq!(key_of(&xml, &id, "arcSize").as_deref(), Some(arc), "{name} round {round}: {out}");
            assert_eq!(key_of(&xml, &id, "absoluteArcSize").as_deref(), absolute, "{name} round {round}: {out}");
            doc = reopen(&xml);
            close(number(&shapes(&doc)[0], "Rounding"), rounding, &format!("{name} after round {round}"));
        }
    }
}

/// A `process` has no name to go back to: it is saved as an outline whose margins hold the bars, and so its words stand where they stood, through a `.drawio` file and through a
/// `.diacraft` file.
#[test]
fn a_process_keeps_its_bars_and_the_lines_of_its_label_through_saves_and_opens() {
    // Where the words stand in a box of 120 by 60 px: between the bars, 2 px of margin in from them.
    for (style, between) in [
        ("shape=process;", [0.14, 0.02, 1.06, 0.58]),
        ("shape=process;size=0.25;", [0.32, 0.02, 0.88, 0.58]),
        ("shape=process;fixedSize=1;size=20;", [0.22, 0.02, 0.98, 0.58]),
        ("shape=process;fixedSize=1;size=20;direction=south;", [0.02, 0.22, 1.18, 0.38]),
        ("shape=process;size=0.25;flipH=1;", [0.32, 0.02, 0.88, 0.58]),
    ] {
        let (s, _dir, _) = opened("own.drawio", &two(style, (120.0, 60.0), WORDS));
        let first = shapes(s.document().unwrap())[0].clone();
        near(&words(&first), &between, style);
        let (xml, made) = save(s.document().unwrap());
        assert!(made.written.notes.iter().all(|n| n.class != "drawio_write_text_moved"), "{style}: {:?}", made.written.notes);
        let id = first_cell(s.document().unwrap());
        assert!(style_of(&xml, &id).contains("shape=stencil("), "{style}: {}", style_of(&xml, &id));
        let back = reopen(&xml);
        same_drawing(&shapes(&back)[0], &first, &format!("{style} opened again"));
        let again = reopen(&saved(&back));
        same_drawing(&shapes(&again)[0], &first, &format!("{style} opened a third time"));

        let dir = Dir::new();
        let path = dir.path("own.diacraft");
        let (mut s, _dir, _) = opened("own.drawio", &two(style, (120.0, 60.0), WORDS));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let (native, _held, _) = opened("own.diacraft", &std::fs::read(&path).unwrap());
        same_drawing(&shapes(native.document().unwrap())[0], &first, &format!("{style} in a .diacraft file"));
        let back = reopen(&saved(native.document().unwrap()));
        same_drawing(&shapes(&back)[0], &first, &format!("{style} through a .diacraft file"));
    }
}

/// 12 px more at the left and at the right in the margins of a `process` with no key.
#[test]
fn a_saved_process_has_the_bars_distance_in_its_margins() {
    let (s, _dir, _) = opened("own.drawio", &two("shape=process;", (120.0, 60.0), "Text"));
    let (xml, id) = written(s.document().unwrap());
    for side in ["spacingLeft", "spacingRight"] {
        assert_eq!(key_of(&xml, &id, side).as_deref(), Some("14"), "{side}: {}", style_of(&xml, &id));
    }
}

/// A label under a lid and over a wave stays there after a resize and after a save.
#[test]
fn a_label_under_a_lid_and_over_a_wave_stays_there_after_a_resize_and_a_save() {
    let (s, _dir, _) = opened("own.drawio", &two("shape=cylinder3;boundedLbl=1;", (120.0, 80.0), "Text"));
    let first = shapes(s.document().unwrap())[0].clone();
    let (xml, id) = written(s.document().unwrap());
    assert_eq!(key_of(&xml, &id, "spacingTop").as_deref(), Some("32"), "{}", style_of(&xml, &id));
    assert_eq!(key_of(&xml, &id, "spacingBottom").as_deref(), Some("6.5"), "{}", style_of(&xml, &id));
    let back = reopen(&xml);
    near(&words(&shapes(&back)[0]), &words(&first), "the words of the cylinder");

    for (style, low, high) in [("shape=cylinder3;boundedLbl=1;", 0.045, 1.3), ("shape=document;boundedLbl=1;", 0.48, 1.6)] {
        let (mut s, _dir, _) = opened("own.drawio", &two(style, (120.0, 80.0), "Text"));
        set(&mut s, 0, "Width", "2.4");
        set(&mut s, 0, "Height", "1.6");
        let shape = shapes(s.document().unwrap())[0].clone();
        let tall = number(&shape, "TxtHeight");
        let bottom = number(&shape, "TxtPinY") - cell_or(&shape, "TxtLocPinY", tall / 2.0);
        near(&[bottom, bottom + tall], &[low, high], style);
    }
}
