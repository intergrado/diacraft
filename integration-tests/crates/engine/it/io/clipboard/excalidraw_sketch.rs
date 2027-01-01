//! The hand-drawn look of a scene that is written: how strong the look is, which hatch a fill pattern is,
//! the seed, and the words on a handwritten page. The shapes are built in code, drawn and switched in a session, or opened from a scene built in code; each scene is read back with DiaCraft's
//! own reader.

use diacraft_doc::{Document, RowKey};
use diacraft_engine::Session;
use diacraft_scenejson::{Limits, read};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::io::clipboard::excalidraw_save::{text_of_png, unpacked};
use crate::io::clipboard::excalidraw_write::{Saved, again, font, opened, rect_px, saved, saved_page, user};
use crate::io::formats::drawiofile::drawio_save_shapes::{boxed, geometry_at, letter, one_page};
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// The cells that carry a sketch and a hatch.
const LOOK_CELLS: [&str; 10] = [
    "SketchEnabled",
    "SketchAmount",
    "SketchLineChange",
    "SketchFillChange",
    "SketchLineWeight",
    "SketchSeed",
    "FillPattern",
    "FillForegnd",
    "FillBkgnd",
    "FillBkgndTrans",
];
/// How many of [`LOOK_CELLS`], from the first, are the sketch's own.
const SKETCH_CELLS: usize = 6;

/// A box of `rect_px`'s size in a row, its sketch on, its points moved by `line` on the line and by `fill` on the fill.
fn sketched(id: u32, line: &str, fill: &str) -> ShapeBuilder {
    let at = f64::from(id) * 60.0;
    rect_px(id, at, 0.0, 50.0, 50.0).cell("SketchEnabled", "1").cell("SketchLineChange", line).cell("SketchFillChange", fill)
}

/// A box in a row filled with red in the pattern `pattern`.
fn patterned(id: u32, pattern: &str) -> ShapeBuilder {
    rect_px(id, f64::from(id) * 60.0, 0.0, 50.0, 50.0).cell("FillPattern", pattern).cell("FillForegnd", "#FF0000")
}

fn roughnesses(saved: &Saved) -> Vec<u64> {
    saved.elements().iter().map(|e| e["roughness"].as_u64().unwrap()).collect()
}

fn seeds(saved: &Saved) -> Vec<u64> {
    saved.elements().iter().map(|e| e["seed"].as_u64().unwrap()).collect()
}

/// Its first half: the strength follows how far the line's points move, and a shape that shows no sketch is clean.
#[test]
fn a_sketch_is_as_rough_as_its_line_moves() {
    let page = letter()
        .shape(sketched(1, "0.2", "0.2").cell("SketchSeed", "12"))
        .shape(sketched(2, "0.274", "0.2").cell("SketchSeed", "12"))
        .shape(sketched(3, "0.275", "0.2").cell("SketchSeed", "12"))
        .shape(sketched(4, "0.35", "0.2").cell("SketchSeed", "12"))
        .shape(sketched(5, "0", "0"))
        .shape(sketched(6, "0.35", "0.2").cell("SketchEnabled", "0"))
        .shape(sketched(7, "0", "0.2"))
        .shape(sketched(8, "0.35", "0.2").cell("SketchAmount", "0"));
    let saved = saved(&one_page(page));
    assert_eq!(roughnesses(&saved), [1, 1, 2, 2, 0, 0, 1, 0]);
    assert_eq!(seeds(&saved)[..4], [12; 4]);
    assert!(saved.classes().is_empty(), "{:?}", saved.classes());
}

/// A sketched shape made in DiaCraft takes its `SketchSeed`, and one that a scene gave keeps the scene's.
#[test]
fn the_seed_is_the_scenes_and_then_the_sketches() {
    let page = letter()
        .shape(sketched(1, "0.2", "0.2").cell("SketchSeed", "12"))
        .shape(sketched(2, "0.2", "0.2").cell("SketchSeed", "0"))
        .shape(user(sketched(3, "0.2", "0.2").cell("SketchSeed", "12"), "excalidraw_seed", "99"))
        .shape(rect_px(4, 240.0, 0.0, 50.0, 50.0).cell("SketchSeed", "12"))
        .shape(user(sketched(5, "0.2", "0.2").cell("SketchSeed", "5"), "excalidraw_seed", "0"));
    let first = saved(&one_page(page));
    let got = seeds(&first);
    assert_eq!((got[0], got[2], got[4]), (12, 99, 5), "{got:?}");
    assert!(got[1] != 0 && got[1] != 12 && got[3] != 12, "no seed of its own: {got:?}");
    assert!(got.iter().all(|seed| (1..=2_147_483_647).contains(seed)), "{got:?}");
}

/// Its second half, and each other pattern: the hatches Excalidraw draws, the ones it has not, and the stipples and gradients it has no word for.
#[test]
fn each_fill_pattern_is_the_nearest_hatch_the_editor_draws() {
    let cases = [
        ("1", "solid"),
        ("2", "hachure"),
        ("3", "cross-hatch"),
        ("4", "cross-hatch"),
        ("5", "hachure"),
        ("6", "hachure"),
        ("7", "hachure"),
        ("8", "solid"),
        ("12", "solid"),
        ("13", "hachure"),
        ("14", "hachure"),
        ("15", "hachure"),
        ("16", "hachure"),
        ("17", "solid"),
        ("24", "solid"),
        ("25", "solid"),
    ];
    let page = cases.iter().zip(1..).fold(letter(), |page, ((pattern, _), id)| page.shape(patterned(id, pattern)));
    let saved = saved(&one_page(page));
    for ((pattern, want), element) in cases.iter().zip(saved.elements()) {
        assert_eq!((&element["fillStyle"], &element["backgroundColor"]), (&json!(want), &json!("#ff0000")), "{pattern}: {element}");
    }
    let mut classes = saved.classes();
    classes.sort_unstable();
    let want = [("excalidraw_write_fill_pattern", 4), ("excalidraw_write_gradient_dropped", 1), ("excalidraw_write_hatch_approximated", 4)];
    assert_eq!(classes, want);
}

/// A ground of a colour of its own between the marks has no place, and is counted once for its shape.
#[test]
fn a_coloured_ground_between_the_marks_of_a_hatch_is_counted() {
    let page = letter()
        .shape(patterned(1, "2").cell("FillBkgnd", "#FFFF00"))
        .shape(patterned(2, "2").cell("FillBkgnd", "#FFFF00").cell("FillBkgndTrans", "1"))
        .shape(patterned(3, "2").cell("FillBkgnd", "#FFFFFF"))
        .shape(patterned(4, "6").cell("FillBkgnd", "#FFFF00"))
        .shape(patterned(5, "1").cell("FillBkgnd", "#FFFF00"));
    let saved = saved(&one_page(page));
    let styles: Vec<&str> = saved.elements().iter().map(|e| e["fillStyle"].as_str().unwrap()).collect();
    assert_eq!(styles, ["hachure", "hachure", "hachure", "hachure", "solid"]);
    assert_eq!(saved.classes(), [("excalidraw_write_hatch_approximated", 2)]);
}

/// An element with no fill to hatch is `solid`, and so is one whose shape paints no line.
#[test]
fn a_shape_with_no_fill_is_written_solid() {
    let page = letter().shape(patterned(1, "2").cell("FillPattern", "0")).shape(sketched(2, "0.35", "0.2").cell("LinePattern", "0"));
    let saved = saved(&one_page(page));
    assert_eq!(saved.elements().iter().map(|e| e["fillStyle"].as_str().unwrap()).collect::<Vec<_>>(), ["solid", "solid"]);
    assert_eq!(roughnesses(&saved), [0, 2]);
}

/// What a sketch adds to its line, and a curve that is written as straight pieces, are counted in their own words and not as effects.
#[test]
fn what_a_scene_cannot_keep_of_a_sketch_is_counted_in_its_own_words() {
    let arc = |id: u32, x: f64| {
        let shape = boxed(id, x, 2.0, 2.0, 1.0).cell("FillPattern", "0");
        geometry_at(shape, 0, &[("MoveTo", &[("X", 0.0), ("Y", 0.0)]), ("ArcTo", &[("X", 2.0), ("Y", 0.0), ("A", -1.0)])])
    };
    let sketch = |shape: ShapeBuilder| shape.cell("SketchEnabled", "1").cell("SketchLineChange", "0.2").cell("SketchFillChange", "0.2");
    let page = letter()
        .shape(sketched(1, "0.2", "0.2").cell("SketchLineWeight", &(3.0 / 72.0).to_string()))
        .shape(sketch(arc(2, 2.0)))
        .shape(arc(3, 5.0))
        .shape(sketched(4, "0.2", "0.2"))
        .shape(sketch(arc(5, 8.0)).cell("SketchLineChange", "0").cell("SketchFillChange", "0"));
    let saved = saved(&one_page(page));
    let mut classes: Vec<(&str, u64)> =
        saved.classes().into_iter().filter(|(class, _)| class.contains("sketch") || class.contains("effect")).collect();
    classes.sort_unstable();
    assert_eq!(classes, [("excalidraw_write_sketch_curve_straightened", 1), ("excalidraw_write_sketch_weight_dropped", 1)]);
    assert_eq!(roughnesses(&saved), [1, 1, 0, 1, 0]);
}

/// Sets the cell `name` of shape `id` on the first page to `text`.
fn put(s: &mut Session, id: u32, name: &str, text: &str) {
    let page = doc(s).first_foreground_page().unwrap().id;
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": name, "formula": text}));
}

/// The sentences a save says of the hand-drawn look.
#[test]
fn a_copy_says_what_it_could_not_keep_of_the_look() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    for (cell, value) in [("SketchEnabled", "1"), ("SketchLineWeight", "3 pt"), ("FillPattern", "6")] {
        put(&mut s, id, cell, value);
    }
    let copy = run(&mut s, "edit.copy_page_excalidraw", json!({}));
    let notes: Vec<&str> = copy["notes"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    for sentence in [
        "1 hatched shape was copied with the nearest hatch, and nothing between its marks.",
        "1 hand-drawn shape was copied without its added line weight.",
    ] {
        assert!(notes.contains(&sentence), "{sentence}: {notes:?}");
    }
    assert!(!notes.iter().any(|note| note.contains("effects")), "{notes:?}");
}

/// The look switched on the whole drawing is written for every box, and a shape whose own switch is off stays clean.
#[test]
fn a_drawing_switched_to_the_hand_drawn_look_is_written_sketched() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let own = drop_shape(&mut s, "rectangle", 5.0, 2.0);
    put(&mut s, own, "SketchEnabled", "0");
    let page = doc(&s).first_foreground_page().unwrap().id;
    run(&mut s, "document.sketch", json!({"on": true}));
    let switched = saved_page(doc(&s), page);
    assert_eq!(roughnesses(&switched), [1, 0]);
    assert!(switched.classes().is_empty(), "{:?}", switched.classes());
    run(&mut s, "document.sketch", json!({"on": false}));
    let plain = saved_page(doc(&s), page);
    assert_eq!(roughnesses(&plain), [0, 0]);
    assert!(plain.classes().is_empty(), "{:?}", plain.classes());
}

/// Three labels on each of two pages, in the faces Comic Shanns, Calibri and Calibri bold.
fn labels() -> Document {
    let label = |id: u32, face: &str, x: f64| font(rect_px(id, x, 0.0, 200.0, 40.0), face, 12.0).text("words");
    let page = || {
        let bold = label(3, "Calibri", 420.0).row_cell("Character", None, RowKey::Ix(0), "Style", "1");
        letter().shape(label(1, "Comic Shanns", 0.0)).shape(label(2, "Calibri", 210.0)).shape(bold)
    };
    DocBuilder::new().page(1, page()).page(2, page()).build()
}

fn families(saved: &Saved) -> Vec<u64> {
    saved.elements().iter().filter(|e| e["type"] == "text").map(|e| e["fontFamily"].as_u64().unwrap()).collect()
}

/// Its second half: on a handwritten page each label is in the editor's own handwriting and no face is said to be changed; a page set back is read by its faces.
#[test]
fn the_labels_of_a_handwritten_page_are_in_the_editors_handwriting() {
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = blank_session();
    let built = labels();
    s.edit("test: the drawing", |d: &mut Document| {
        *d = built;
        Ok(())
    })
    .unwrap();
    run(&mut s, "page.handwriting", json!({"on": true, "scope": "all"}));
    for page in [1, 2] {
        let written = saved_page(doc(&s), page);
        assert_eq!(families(&written), [5, 5, 5], "page {page}");
        assert_eq!(written.count("excalidraw_write_font_substituted"), 0, "page {page}");
        assert_eq!(written.count("excalidraw_write_text_format_dropped"), 1, "page {page}: the bold one");
    }
    run(&mut s, "page.handwriting", json!({"on": false, "page": 2}));
    assert_eq!(families(&saved_page(doc(&s), 1)), [5, 5, 5]);
    let back = saved_page(doc(&s), 2);
    assert_eq!(families(&back), [8, 9, 9]);
    assert_eq!(back.count("excalidraw_write_font_substituted"), 2);
}

/// A page whose own row says it is handwritten, and no row on the document.
#[test]
fn a_page_row_alone_is_enough_and_a_ground_keeps_its_face() {
    diacraft_engine::measure::use_bundled_fonts();
    let label = |id: u32, x: f64| font(rect_px(id, x, 0.0, 200.0, 40.0), "Calibri", 12.0).text("words");
    let ground = user(label(2, 210.0), "DiaCraftDecor", "ground:background:sky");
    let page = letter().row_cell("User", None, RowKey::name("DiaCraftHandwriting"), "Value", "1").shape(label(1, 0.0)).shape(ground);
    let written = saved(&one_page(page));
    assert_eq!(families(&written), [5, 9]);
    assert_eq!(written.count("excalidraw_write_font_substituted"), 1);
}

/// What the shape that the first element of `doc` made holds itself in each of [`LOOK_CELLS`]: the first shape that is no group. A frame that was saved comes back as a rectangle and its name, the two in one
/// group.
pub(crate) fn look_cells(doc: &Document) -> Vec<Option<String>> {
    let (shape, _) = doc.pages.get(0).unwrap().shapes.walk().find(|(shape, _)| shape.children.is_empty()).unwrap();
    LOOK_CELLS.iter().map(|name| shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())).collect()
}

/// A rectangle 96 by 48 px with `fields` over its own.
fn element(fields: Value) -> Value {
    let mut e = json!({"id": "a", "type": "rectangle", "x": 0, "y": 0, "width": 96, "height": 48, "strokeColor": "#1e1e1e"});
    for (key, value) in fields.as_object().unwrap() {
        e[key] = value.clone();
    }
    e
}

/// The elements of the hand-drawn look that the reader opens, each a drawing of its own.
fn looks() -> Vec<Value> {
    let open = json!([[0, 0], [40, 10], [80, 0]]);
    let loop_ = json!([[0, 0], [50, 0], [50, 40], [0, 0]]);
    let filled = |style: &str, roughness: u8| json!({"backgroundColor": "#a5d8ff", "fillStyle": style, "roughness": roughness, "opacity": 50});
    let mut all = vec![element(json!({"seed": 70000}))];
    for roughness in [0.0, 1.0, 1.5, 2.0, 10.0] {
        all.push(element(json!({"seed": 70000, "roughness": roughness})));
    }
    for seed in [1, 65_535, 65_536] {
        all.push(element(json!({"seed": seed, "roughness": 1})));
    }
    for kind in ["diamond", "ellipse", "iframe", "embeddable", "stickynote"] {
        all.push(element(json!({"type": kind, "roughness": 1, "seed": 5})));
    }
    for (kind, points) in [("line", &open), ("line", &loop_), ("arrow", &open), ("freedraw", &open)] {
        all.push(element(json!({"type": kind, "points": points, "roughness": 2, "seed": 5})));
    }
    all.push(element(json!({"type": "text", "text": "Words", "roughness": 2})));
    all.push(element(json!({"type": "frame", "name": "Plan", "roughness": 2})));
    for style in ["hachure", "cross-hatch", "zigzag"] {
        all.push(element(filled(style, 0)));
        all.push(element(filled(style, 2)));
        all.push(element(json!({"fillStyle": style, "roughness": 1, "seed": 3})));
    }
    all.push(element(json!({"type": "line", "points": loop_, "backgroundColor": "#a5d8ff", "fillStyle": "cross-hatch", "seed": 3})));
    all
}

/// Opened, saved and opened again, every sketched and hatched element has the cells it had. A frame is written as a rectangle and its name,
/// which says no fill in its own way, so of a frame the sketch's cells are compared.
#[test]
fn a_scene_keeps_its_look_cells_through_a_save() {
    diacraft_engine::measure::use_bundled_fonts();
    for element in looks() {
        let first = opened(&json!([element]));
        let second = again(&first);
        let compared = if element["type"] == "frame" { SKETCH_CELLS } else { LOOK_CELLS.len() };
        assert_eq!(look_cells(&second.back.doc)[..compared], look_cells(&first)[..compared], "{element}\n{}", second.scene);
    }
}

/// The scene of one sketched, hatched rectangle that a file is read from.
fn hatched_scene() -> Vec<u8> {
    let element = element(json!({"roughness": 2, "seed": 7, "backgroundColor": "#a5d8ff", "fillStyle": "cross-hatch"}));
    serde_json::to_vec(&json!({"type": "excalidraw", "version": 2, "elements": [element]})).unwrap()
}

/// The `roughness`, `fillStyle`, `id` and `seed` of the only element of a scene's text.
fn words_of(text: &[u8]) -> (Value, Value, Value, Value) {
    let scene: Value = serde_json::from_slice(text).unwrap();
    let e = &scene["elements"][0];
    (e["roughness"].clone(), e["fillStyle"].clone(), e["id"].clone(), e["seed"].clone())
}

/// A scene saved as a drawing of either format, opened and saved as a scene keeps both words, and its `id` and seed.
#[test]
fn the_look_goes_through_the_formats_between() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let scene = dir.write("a.excalidraw", &hatched_scene());
    for extension in ["vsdx", "odg", "diacraft"] {
        let mut s = Session::new();
        run(&mut s, "file.open", json!({"path": scene}));
        let between = dir.path(&format!("between.{extension}"));
        run(&mut s, "file.save_as", json!({"path": between}));
        let mut s = Session::new();
        run(&mut s, "file.open", json!({"path": between}));
        let back = dir.path(&format!("back-{extension}.excalidraw"));
        run(&mut s, "file.export", json!({"path": back}));
        let got = words_of(&dir.read(&format!("back-{extension}.excalidraw")));
        assert_eq!(got, (json!(2), json!("cross-hatch"), json!("a"), json!(7)), "{extension}");
    }
}

/// The copy of the page and a picture with its scene are written by the same writer.
#[test]
fn a_copy_and_a_picture_with_its_scene_hold_the_look() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let mut s = Session::new();
    run(&mut s, "file.open", json!({"path": dir.write("a.excalidraw", &hatched_scene())}));
    let want = (json!(2), json!("cross-hatch"), json!("a"), json!(7));
    let copy = run(&mut s, "edit.copy_page_excalidraw", json!({}));
    assert_eq!(words_of(copy["text"].as_str().unwrap().as_bytes()), want);
    run(&mut s, "file.export", json!({"path": dir.path("a.excalidraw.png"), "dpi": 48}));
    assert_eq!(words_of(&unpacked(&text_of_png(&dir.read("a.excalidraw.png")))), want);
}

/// What the writer makes is read back by DiaCraft's reader.
#[test]
fn a_sketched_page_is_read_back_without_a_note_on_its_look() {
    let page = PageBuilder::new().cell("PageWidth", "8.5").cell("PageHeight", "11").shape(sketched(1, "0.35", "0.2").cell("FillPattern", "2"));
    let written = saved(&one_page(page));
    let back = read(&written.bytes, &Limits::default()).unwrap();
    assert!(back.report.notes.is_empty(), "{:?}", back.report.notes);
    let shape = back.doc.pages.get(0).unwrap().shapes.get(0).unwrap().clone();
    let number = |name: &str| shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
    assert_eq!((number("SketchEnabled"), number("SketchLineChange"), number("FillPattern")), (Some(1.), Some(0.175), Some(2.)));
}

/// A sketch of the amount a scene opens with is rough from the middle of the two changes of a scene; one of another amount from the middle of those of
/// `shape.sketch`.
#[test]
fn a_sketch_of_a_scenes_amount_is_rough_from_the_middle_of_a_scenes_changes() {
    let moved = |id: u32, amount: &str, line: &str| sketched(id, line, "0.2").cell("SketchAmount", amount).cell("SketchSeed", "12");
    let page = letter()
        .shape(moved(1, "8", "0.1"))
        .shape(moved(2, "8", "0.1374"))
        .shape(moved(3, "8", "0.1375"))
        .shape(moved(4, "8", "0.175"))
        .shape(moved(5, "5", "0.2"))
        .shape(moved(6, "12", "0.2"));
    assert_eq!(roughnesses(&saved(&one_page(page))), [1, 1, 2, 2, 1, 1]);
}

/// A shape that `shape.sketch` turned on is written as before.
#[test]
fn a_shape_sketched_by_the_command_is_written_with_roughness_one() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.sketch", json!({"page": 1, "ids": [id], "on": true}));
    assert_eq!(roughnesses(&saved(doc(&s))), [1]);
}

/// A scene opened and saved with no change keeps each `roughness`, and opens again with the same cells.
#[test]
fn a_scene_opened_and_saved_keeps_each_roughness() {
    let given = [0.0, 0.5, 1.0, 1.5, 2.0];
    let elements: Vec<Value> = given
        .iter()
        .zip(0..)
        .map(|(roughness, at)| {
            json!({"id": format!("r{at}"), "type": "rectangle", "x": at * 100, "y": 0, "width": 80, "height": 40, "roughness": roughness})
        })
        .collect();
    let mut doc = opened(&json!(elements));
    let mut first_cells = None;
    for trip in 1..=2 {
        let written = again(&doc);
        assert_eq!(roughnesses(&written), [0, 1, 1, 2, 2], "trip {trip}");
        doc = written.back.doc;
        let cells: Vec<_> = (0..given.len())
            .map(|at| {
                let shape = doc.pages.get(0).unwrap().shapes.get(at).unwrap();
                ["SketchAmount", "SketchLineChange"].map(|name| shape.sheet.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number()))
            })
            .collect();
        assert_eq!(first_cells.get_or_insert_with(|| cells.clone()), &cells, "trip {trip}");
    }
}
