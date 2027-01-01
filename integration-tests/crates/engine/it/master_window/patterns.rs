//! The patterns a person makes: `pattern.new`, `pattern.properties`, `pattern.duplicate` and `pattern.list`, a pattern drawn in its master's window, and the shapes that take one of the drawing
//! or of an open stencil file with `shape.format {pattern_stencil}`. Those that go are in `patterns/gone.rs`.
//!
//! Each test names the wrong result it catches.

mod garden_tiles;
mod gone;
mod tiles;

use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Master, Owner, ShapeRef, SheetRef};
use diacraft_engine::{EngineError, Session};
use diacraft_render::Renderer;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::{Value, json};

use crate::draw::shapes::edit::doc;
use crate::stencil::store::stencil_open::{CT_STENCIL, Dir, box_cells, ids};
use crate::{blank_session, check_session, run, snapshot};

/// The rectangle and the line of [`session`].
const BOX: u32 = 1;
const LINE: u32 = 2;

/// Page 1 in pixels, 100 to the inch.
struct Picture(diacraft_render::Rendered);

impl Picture {
    fn of(s: &Session) -> Picture {
        let view = diacraft_render::View::fit_page(doc(s), 1, 100.0).unwrap();
        Picture(crate::support::untimed::renderer().render(doc(s), 1, &view))
    }

    /// The pixel at (`x`, `y`) inches from the lower left corner of the page.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a place on the page is a small positive number")]
    fn at(&self, x: f64, y: f64) -> [u8; 4] {
        let Picture(made) = self;
        let (column, row) = ((x * 100.0) as usize, made.height as usize - 1 - (y * 100.0) as usize);
        made.rgba_premul.as_chunks::<4>().0[row * made.width as usize + column]
    }
}

/// A session with an empty drawing of one page.
fn session() -> Session {
    let mut s = blank_session();
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 4.0], [5.0, 4.0]]}));
    s
}

fn master(s: &Session, name: &str) -> Arc<Master> {
    doc(s).masters.iter().find(|m| m.name.as_deref() == Some(name)).cloned().unwrap_or_else(|| panic!("no master {name}"))
}

/// A new pattern of `kind` called `name` with an ellipse a quarter inch wide drawn in it.
fn drawn_pattern(s: &mut Session, kind: &str, name: &str) -> u64 {
    let id = run(s, "pattern.new", json!({"kind": kind, "name": name}))["id"].as_u64().unwrap();
    draw_in(s, name, "ellipse", [[4.0, 5.0], [4.25, 5.25]]);
    id
}

/// Opens the pattern `name` in its window, draws a shape there and updates it.
fn draw_in(s: &mut Session, name: &str, tool: &str, points: [[f64; 2]; 2]) -> Value {
    run(s, "master.edit", json!({ "master": name }));
    run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points}));
    run(s, "master.close", json!({ "update": true }))
}

/// The formula and the value of the cell `cell` of the shape `id` of page 1.
fn cell(s: &Session, id: u32, cell: &str) -> (Option<String>, Option<String>) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    let held = shape.sheet.cell(cell);
    let formula = held.and_then(|c| if let FormulaSlot::Local(f) = &c.formula { Some(f.source.to_string()) } else { None });
    (formula, held.and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()))
}

/// What page 1 looks like.
fn picture(s: &Session) -> Vec<u8> {
    diacraft_svg::export_page(&mut Renderer::new(), doc(s), 1, &diacraft_svg::SvgOptions::default()).expect("the SVG").bytes
}

/// The message of a refusal in words, with the session left as it was.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert!(snapshot(s) == before, "{command}: a refusal changes nothing");
    assert_eq!(check_session(s), Ok(()));
    match e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg,
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

/// Catches a pattern that is no pattern by its flags, one that is hidden, one with a shape in it, and more than one step.
#[test]
fn a_new_pattern_is_an_empty_master_with_the_flags_of_its_kind_in_one_step() {
    let mut s = session();
    let steps = snapshot(&s).undo_steps;
    let answer = run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    assert_eq!(
        (&answer["name"], &answer["kind"], &answer["mode"], &answer["scaled"]),
        (&json!("Dots"), &json!("fill"), &json!("repeated"), &json!(false))
    );
    let made = master(&s, "Dots");
    assert_eq!(made.pattern_flags, Some(4));
    assert_eq!(made.name_u.as_deref(), Some("Dots"));
    assert!(made.shapes.is_empty() && !made.hidden() && made.unique_id.is_some() && made.raw.get("BaseID").is_some());
    let after = snapshot(&s);
    assert_eq!((after.undo_steps, after.next_undo.as_deref()), (steps + 1, Some("New Custom Pattern")));
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s).masters.is_empty(), "one Undo takes it away");
}

/// The numbers.
#[test]
fn every_kind_and_mode_has_its_flags() {
    let mut s = session();
    for (kind, mode, plain, scaled) in [
        ("fill", "repeated", 4, 16388),
        ("fill", "centered", 4100, 20484),
        ("fill", "stretched", 8196, 24580),
        ("line", "bent", 1, 65),
        ("line", "straight", 17, 81),
        ("line", "once", 33, 97),
        ("line", "on_top", 49, 113),
        ("line_end", "turned", 2, 1026),
        ("line_end", "upright", 258, 1282),
    ] {
        for (on, flags) in [(false, plain), (true, scaled)] {
            let id = run(&mut s, "pattern.new", json!({"kind": kind, "mode": mode, "scaled": on}))["id"].as_u64().unwrap();
            let made = doc(&s).master(u32::try_from(id).unwrap()).unwrap();
            assert_eq!(made.pattern_flags, Some(flags), "{kind} {mode} {on}");
        }
    }
    let names: Vec<&str> = doc(&s).masters.iter().take(3).filter_map(|m| m.name.as_deref()).collect();
    assert_eq!(names, ["Pattern", "Pattern.1", "Pattern.2"], "with no name given each has one of its own");
}

#[test]
fn a_new_pattern_of_another_kind_or_mode_or_a_name_that_is_taken_is_refused() {
    let mut s = session();
    assert_eq!(refused(&mut s, "pattern.new", json!({})), "missing `kind`");
    assert_eq!(refused(&mut s, "pattern.new", json!({"kind": "weave"})), "`kind` must be fill, line or line_end; not `weave`");
    let words = refused(&mut s, "pattern.new", json!({"kind": "line", "mode": "centered"}));
    assert!(words.contains("bent, straight, once, on_top") && words.contains("centered"), "{words}");
    run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    assert_eq!(refused(&mut s, "pattern.new", json!({"kind": "line", "name": "dots"})), "another master of the drawing is called dots");
    assert!(refused(&mut s, "pattern.new", json!({"kind": "line", "name": ""})).contains("1 to 255 characters"));
}

/// A pattern is drawn in its master's window; a shape takes it by name, and follows a later change of it. Catches a picture that stays as it was.
#[test]
fn a_shape_takes_a_pattern_of_the_drawing_and_follows_its_change() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    let plain = picture(&s);
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    assert_eq!(cell(&s, BOX, "FillPattern"), (Some("USE(\"Dots\")".to_owned()), Some("254".to_owned())));
    let dotted = picture(&s);
    assert_ne!(dotted, plain, "the fill shows the pattern");
    assert_eq!(doc(&s).masters.len(), 1, "no second master came");

    draw_in(&mut s, "Dots", "rectangle", [[0.0, 0.0], [0.1, 0.1]]);
    assert_ne!(picture(&s), dotted, "the shape follows the change");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(picture(&s), dotted, "and its undo");
}

/// The lines take a line pattern and a line end the same way, each in the cells it belongs to.
#[test]
fn a_line_takes_a_line_pattern_and_line_ends_of_the_drawing() {
    let mut s = session();
    drawn_pattern(&mut s, "line", "Beads");
    drawn_pattern(&mut s, "line_end", "Knob");
    let named = |name: &str| (Some(format!("USE(\"{name}\")")), Some("254".to_owned()));
    let mut seen = vec![picture(&s)];
    for (key, name, cell_name, step) in [
        ("line_pattern_master", "Beads", "LinePattern", "Line Style"),
        ("begin_arrow_master", "Knob", "BeginArrow", "Line Ends"),
        ("end_arrow_master", "Knob", "EndArrow", "Line Ends"),
    ] {
        run(&mut s, "shape.format", json!({"ids": [LINE], "pattern_stencil": "document", key: name}));
        assert_eq!(cell(&s, LINE, cell_name), named(name), "{key}");
        assert_eq!(snapshot(&s).next_undo.as_deref(), Some(step), "{key}");
        let now = picture(&s);
        assert!(!seen.contains(&now), "{key} is seen");
        seen.push(now);
    }
    let look = run(&mut s, "shape.formatting", json!({"ids": [LINE]}))["shapes"][0].clone();
    assert_eq!(
        (&look["line_pattern_master"], &look["begin_arrow_master"], &look["end_arrow_master"]),
        (&json!("Beads"), &json!("Knob"), &json!("Knob"))
    );
}

#[test]
fn a_pattern_of_another_kind_or_none_is_refused_with_nothing_changed() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "master.new", json!({"name": "Plain"}));
    let format = |key: &str, name: &str| json!({"ids": [LINE], "pattern_stencil": "document", key: name});
    assert_eq!(
        refused(&mut s, "shape.format", format("line_pattern_master", "Dots")),
        "`line_pattern_master`: Dots is no line pattern (see pattern.list)"
    );
    assert!(refused(&mut s, "shape.format", format("fill_pattern_master", "Plain")).contains("Plain is no fill pattern"));
    assert!(refused(&mut s, "shape.format", format("end_arrow_master", "Nothing")).contains("no master `Nothing` in the drawing"));
    let both = json!({"ids": [LINE], "pattern_stencil": "document", "end_arrow_master": "Dots", "end_arrow": 4});
    assert!(refused(&mut s, "shape.format", both).contains("end_arrow_master"));
    // Left out, `pattern_stencil` means the built-in masters, and none of the drawing's.
    drawn_pattern(&mut s, "fill", "My weave");
    assert!(refused(&mut s, "shape.format", json!({"ids": [BOX], "fill_pattern_master": "My weave"})).contains("no built-in master `My weave`"));
}

/// The next shape drawn takes the pattern that was picked with nothing selected.
#[test]
fn the_next_shape_takes_a_pattern_of_the_drawing() {
    let mut s = session();
    drawn_pattern(&mut s, "line", "Beads");
    run(&mut s, "document.next_format", json!({"pattern_stencil": "document", "line_pattern_master": "Beads"}));
    let id = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 6.0], [5.0, 6.0]]}))["id"].as_u64().unwrap();
    assert_eq!(cell(&s, u32::try_from(id).unwrap(), "LinePattern").0.as_deref(), Some("USE(\"Beads\")"));
}

/// An Update of a fill pattern leaves its page as the person has it, and a shape stays where it was drawn.
#[test]
fn the_page_of_a_new_fill_pattern_is_left_as_it_is_at_an_update() {
    let mut s = session();
    run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    let page = |s: &Session| {
        let id = master(s, "Dots").id;
        let read = |name: &str| master_page(doc(s), id, name);
        (read("PageWidth"), read("PageHeight"))
    };
    let near = |(w, h): (f64, f64), (x, y): (f64, f64)| (w - x).abs() < 1.0e-6 && (h - y).abs() < 1.0e-6;
    let before = page(&s);
    run(&mut s, "master.edit", json!({"master": "Dots"}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[4.0, 5.0], [4.25, 5.25]]}));
    run(&mut s, "master.close", json!({"update": true}));
    assert!(near(page(&s), before), "the page stays as it was: {:?} was {before:?}", page(&s));
    let pin = |s: &Session| {
        let at = SheetRef::Shape(ShapeRef::top(Owner::Master(master(s, "Dots").id), 0));
        number(doc(s), &at, "PinX")
    };
    assert!((pin(&s) - 4.125).abs() < 1.0e-6, "the shape stays where it was drawn: {}", pin(&s));

    draw_in(&mut s, "Dots", "rectangle", [[1.0, 0.0], [1.5, 0.5]]);
    assert!(near(page(&s), before), "a later update leaves the page too: {:?}", page(&s));

    run(&mut s, "master.edit", json!({"master": "Dots"}));
    run(&mut s, "page.size", json!({"width": 2.0, "height": 2.0}));
    run(&mut s, "master.close", json!({"update": true}));
    assert!(near(page(&s), (2.0, 2.0)), "the person's own size: {:?}", page(&s));
    draw_in(&mut s, "Dots", "rectangle", [[0.0, 0.0], [0.2, 0.2]]);
    assert!(near(page(&s), (2.0, 2.0)), "which a later update leaves: {:?}", page(&s));
}

/// One circle of 0.2 inch in the middle of the page fills a rectangle of 2 by 1 with ten across and five down, and the change of its colour reaches every one with nothing done to the
/// rectangle. Catches a tile as big as the page of the window, which shows one circle or none, and one with the width of
/// the outline in it.
#[test]
fn one_small_circle_fills_a_rectangle_with_one_every_fifth_of_an_inch() {
    let mut s = session();
    run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    let page = |s: &Session| {
        let id = master(s, "Dots").id;
        let read = |name: &str| master_page(doc(s), id, name);
        (read("PageWidth"), read("PageHeight"))
    };
    let before = page(&s);
    let dress = |s: &mut Session, colour: &str| {
        run(s, "master.edit", json!({"master": "Dots"}));
        if doc(s).pages.get(0).unwrap().shapes.is_empty() {
            run(s, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[4.0, 5.0], [4.2, 5.2]]}));
        }
        let id = doc(s).pages.get(0).unwrap().shapes.get(0).unwrap().id;
        run(s, "shape.format", json!({"ids": [id], "fill": colour}));
        run(s, "master.close", json!({"update": true}));
    };
    dress(&mut s, "#FF0000");
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    assert!(
        (page(&s).0 - before.0).abs() < 1.0e-6 && (page(&s).1 - before.1).abs() < 1.0e-6,
        "the page stays as it was: {:?} was {before:?}",
        page(&s)
    );
    let held = cell(&s, BOX, "FillPattern");
    for (colour, seen) in [("#FF0000", [255, 0, 0, 255]), ("#0000FF", [0, 0, 255, 255])] {
        dress(&mut s, colour);
        let picture = Picture::of(&s);
        for column in 0..10 {
            for row in 0..5 {
                let (x, y) = (1.0 + 0.2 * f64::from(column), 1.0 + 0.2 * f64::from(row));
                assert_eq!(picture.at(x + 0.1, y + 0.1), seen, "{colour}: the circle {column}, {row}");
                assert_ne!(picture.at(x + 0.01, y + 0.01), seen, "{colour}: the corner between the circles at {column}, {row}");
            }
        }
    }
    assert_eq!(cell(&s, BOX, "FillPattern"), held);
}

/// A line pattern that is made a fill pattern keeps its page at the next Update; with two loose shapes the fill repeats the page, whose corner leaves them outside a box away from it.
#[test]
fn a_line_pattern_made_a_fill_pattern_keeps_its_page_at_the_next_update() {
    let mut s = session();
    drawn_pattern(&mut s, "line", "Dots");
    run(&mut s, "pattern.properties", json!({"pattern": "Dots", "kind": "fill"}));
    let before = master_page(doc(&s), master(&s, "Dots").id, "PageWidth");
    let plain = Picture::of(&s).0.rgba_premul;
    draw_in(&mut s, "Dots", "rectangle", [[4.0, 5.0], [4.5, 5.5]]);
    let width = master_page(doc(&s), master(&s, "Dots").id, "PageWidth");
    assert!((width - before).abs() < 1.0e-6, "the page stays as it was: {width} was {before}");
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    assert!(Picture::of(&s).0.rgba_premul == plain, "the two loose shapes stand outside the fill, so the page's tile draws nothing in it");
}

/// A pattern of one level line has a tile of its length and an inch high, with the line at its lower edge, and its page stays as it was.
#[test]
fn a_level_line_is_a_tile_an_inch_high() {
    let mut s = session();
    run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Rules"}));
    let id = master(&s, "Rules").id;
    let before = [master_page(doc(&s), id, "PageWidth"), master_page(doc(&s), id, "PageHeight")];
    draw_in(&mut s, "Rules", "line", [[4.0, 5.0], [4.05, 5.0]]);
    let size = [master_page(doc(&s), id, "PageWidth"), master_page(doc(&s), id, "PageHeight")];
    assert!((size[0] - before[0]).abs() < 1.0e-6 && (size[1] - before[1]).abs() < 1.0e-6, "the page stays as it was: {size:?} was {before:?}");
    let own = diacraft_render::TileColours { first: diacraft_color::Rgba::WHITE, second: diacraft_color::Rgba::BLACK };
    let tile = diacraft_render::fill_tile_picture(doc(&s), "Rules", 100, own).expect("a fill pattern's tile");
    assert!((tile.width - 0.05).abs() < 1.0e-6 && (tile.height - 1.0).abs() < 1.0e-6, "{} by {}", tile.width, tile.height);
    let plain = picture(&s);
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Rules"}));
    assert_ne!(picture(&s), plain);
    assert_eq!(cell(&s, BOX, "FillPattern").0.as_deref(), Some("USE(\"Rules\")"));
}

/// A line pattern's page is no tile and stays as it was.
#[test]
fn the_page_of_a_line_pattern_is_left_as_it_is() {
    let mut s = session();
    run(&mut s, "pattern.new", json!({"kind": "line", "name": "Beads"}));
    let before = master_page(doc(&s), master(&s, "Beads").id, "PageWidth");
    draw_in(&mut s, "Beads", "ellipse", [[4.0, 5.0], [4.25, 5.25]]);
    assert_eq!(master_page(doc(&s), master(&s, "Beads").id, "PageWidth"), before);
}

fn number(d: &Document, sheet: &SheetRef, name: &str) -> f64 {
    diacraft_doc::Resolver::new(d)
        .resolve(sheet, &diacraft_doc::CellAddr::direct(name))
        .and_then(|f| f.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("no {name}"))
}

fn master_page(d: &Document, master: u32, name: &str) -> f64 {
    number(d, &SheetRef::Master(master), name)
}

/// A rename, by `master.rename` and by `pattern.properties`, keeps the pattern on the shapes that have it.
#[test]
fn a_renamed_pattern_stays_on_its_shapes() {
    let mut s = session();
    let id = drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": id}));
    let dotted = picture(&s);
    run(&mut s, "master.rename", json!({"master": id, "name": "Spots"}));
    assert_eq!(picture(&s), dotted, "master.rename");
    let answer = run(&mut s, "pattern.properties", json!({"pattern": "Spots", "name": "Polka"}));
    assert_eq!((&answer["name"], &answer["changed"]), (&json!("Polka"), &json!(true)));
    assert_eq!(picture(&s), dotted, "pattern.properties");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Master Properties"));
    // The pattern is still found by the name it is shown by.
    run(&mut s, "shape.format", json!({"ids": [LINE], "pattern_stencil": "document", "fill_pattern_master": "Polka"}));
    assert_eq!(cell(&s, LINE, "FillPattern").0, cell(&s, BOX, "FillPattern").0);
}

/// Properties change how a pattern covers, on every shape that has it, and leave a bit nobody knows; the type of one in use stays.
#[test]
fn the_properties_of_a_pattern_change_its_flags_and_not_the_type_of_one_in_use() {
    let mut s = session();
    let id = u32::try_from(drawn_pattern(&mut s, "fill", "Dots")).unwrap();
    s.edit("an unknown bit", |d| {
        Arc::make_mut(d.masters.get_mut(0).unwrap()).pattern_flags = Some(4 | 0x8000);
        Ok(())
    })
    .unwrap();
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": id}));
    let repeated = picture(&s);
    let answer = run(&mut s, "pattern.properties", json!({"pattern": id, "mode": "centered", "scaled": true}));
    assert_eq!((&answer["mode"], &answer["scaled"]), (&json!("centered"), &json!(true)));
    assert_eq!(doc(&s).master(id).unwrap().pattern_flags, Some(0x8000 | 4 | 0x1000 | 0x4000));
    assert_ne!(picture(&s), repeated, "the shape shows one copy");
    assert_eq!(cell(&s, BOX, "FillPattern").0.as_deref(), Some("USE(\"Dots\")"));

    let steps = snapshot(&s).undo_steps;
    let again = run(&mut s, "pattern.properties", json!({"pattern": id, "mode": "centered"}));
    assert_eq!((again["changed"].as_bool(), snapshot(&s).undo_steps), (Some(false), steps), "the same again is no step");

    let words = refused(&mut s, "pattern.properties", json!({"pattern": id, "kind": "line"}));
    assert_eq!(words, "Dots is used by 1 shape in this drawing: its type stays");
    assert_eq!(refused(&mut s, "pattern.properties", json!({"pattern": id})), "Give at least one of name, kind, mode and scaled.");
    run(&mut s, "shape.format", json!({"ids": [BOX], "fill_pattern": 1}));
    run(&mut s, "pattern.properties", json!({"pattern": id, "kind": "line_end"}));
    assert_eq!(doc(&s).master(id).unwrap().pattern_flags, Some(0x8000 | 2 | 1024), "of another type the mode is the first, and scaled stays");
}

/// A cell that names a pattern by its `UniqueID` goes on finding it when the pattern is changed, though a changed master gets a new one.
#[test]
fn a_shape_that_names_a_pattern_by_its_unique_id_follows_a_change() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    let guid = master(&s, "Dots").unique_id.clone().unwrap();
    run(&mut s, "sheet.set_cell", json!({"id": BOX, "page": 1, "cell": "FillPattern", "formula": format!("USE({guid})")}));
    let dotted = picture(&s);
    draw_in(&mut s, "Dots", "rectangle", [[0.0, 0.0], [0.1, 0.1]]);
    assert_ne!(master(&s, "Dots").unique_id.as_deref(), Some(&*guid), "a changed master is another");
    let now = picture(&s);
    assert_ne!(now, dotted, "the shape follows");
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    assert_eq!(picture(&s), now, "and shows the pattern, not a plain fill");
}

/// The copy is a pattern of its own.
#[test]
fn a_duplicate_is_changed_apart_from_its_pattern() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    let answer = run(&mut s, "pattern.duplicate", json!({"pattern": "Dots"}));
    assert_eq!(answer["name"], "Dots.1");
    assert_eq!(snapshot(&s).next_undo.as_deref(), Some("Duplicate"));
    let (was, copy) = (master(&s, "Dots"), master(&s, "Dots.1"));
    assert_eq!((copy.pattern_flags, copy.shapes.len()), (was.pattern_flags, was.shapes.len()));
    assert_ne!(copy.unique_id, was.unique_id);
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "document", "fill_pattern_master": "Dots"}));
    let dotted = picture(&s);
    draw_in(&mut s, "Dots.1", "rectangle", [[0.0, 0.0], [0.1, 0.1]]);
    assert_eq!(picture(&s), dotted, "the shape has the first and not the copy");
    let taken = format!("{}.1", "DOTS");
    assert_eq!(
        refused(&mut s, "pattern.duplicate", json!({"pattern": "Dots", "name": taken})),
        format!("another master of the drawing is called {taken}")
    );
}

#[test]
fn a_pattern_that_is_open_in_a_window_is_neither_changed_nor_deleted() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "master.edit", json!({"master": "Dots"}));
    for (command, params) in [("pattern.properties", json!({"pattern": "Dots", "mode": "centered"})), ("pattern.delete", json!({"pattern": "Dots"}))]
    {
        assert!(refused(&mut s, command, params).contains("is open in a master window"), "{command}");
    }
    run(&mut s, "master.close", json!({"update": false}));
    run(&mut s, "master.new", json!({"name": "Plain"}));
    assert_eq!(refused(&mut s, "pattern.delete", json!({"pattern": "Plain"})), "Plain is a master and no pattern");
}

/// The list has the patterns alone, by kind, says which are empty, and leaves hidden ones out.
#[test]
fn the_list_of_patterns_has_the_drawings_own_by_kind() {
    let mut s = session();
    drawn_pattern(&mut s, "fill", "Dots");
    run(&mut s, "pattern.new", json!({"kind": "line", "name": "Beads", "mode": "on_top"}));
    run(&mut s, "master.new", json!({"name": "Plain"}));
    run(&mut s, "shape.format", json!({"ids": [LINE], "end_marker": diacraft_engine::line_styles::END_DESIGNS[0].id}));
    let listed = run(&mut s, "pattern.list", json!({}));
    let rows = listed["patterns"].as_array().unwrap();
    let said: Vec<(&str, &str, &str, bool)> = rows
        .iter()
        .map(|r| (r["name"].as_str().unwrap(), r["kind"].as_str().unwrap(), r["mode"].as_str().unwrap(), r["empty"].as_bool().unwrap()))
        .collect();
    assert_eq!(said, [("Dots", "fill", "repeated", false), ("Beads", "line", "on_top", true)], "a plain master and the hidden end are not there");
    assert_eq!((&listed["stencil"], &listed["total"]), (&json!("document"), &json!(2)));
    assert_eq!(run(&mut s, "pattern.list", json!({"kind": "line"}))["patterns"].as_array().unwrap().len(), 1);
    assert!(refused(&mut s, "pattern.list", json!({"kind": "dash"})).contains("fill, line or line_end"));
}

/// Each format keeps the flags, the names and what the shapes name. Catches a pattern that comes back as a plain master, and a shape that lost it.
#[test]
fn a_pattern_and_its_shapes_come_back_from_every_format() {
    let mut s = session();
    let made = [
        ("fill", "Dots", "fill_pattern_master", BOX),
        ("line", "Beads", "line_pattern_master", LINE),
        ("line_end", "Knob", "end_arrow_master", LINE),
    ];
    for (kind, name, key, id) in made {
        drawn_pattern(&mut s, kind, name);
        run(&mut s, "shape.format", json!({"ids": [id], "pattern_stencil": "document", key: name}));
    }
    run(&mut s, "pattern.properties", json!({"pattern": "Knob", "mode": "upright", "scaled": true}));
    run(&mut s, "pattern.new", json!({"kind": "fill", "name": "Empty", "mode": "stretched"}));
    let shown = picture(&s);
    let dir = Dir::new();
    for name in ["patterns.vsdx", "patterns.odg", "patterns.diacraft"] {
        run(&mut s, "file.save_as", json!({"path": dir.path(name)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(name)}));
        let flags: Vec<(String, Option<u32>, bool)> =
            doc(&back).masters.iter().map(|m| (m.name.as_deref().unwrap_or_default().to_owned(), m.pattern_flags, m.shapes.is_empty())).collect();
        let expected = [("Dots", 4, false), ("Beads", 1, false), ("Knob", 1282, false), ("Empty", 8196, true)];
        assert_eq!(flags, expected.map(|(name, flags, empty)| (name.to_owned(), Some(flags), empty)), "{name}");
        for (cell_name, id, used) in [("FillPattern", BOX, "Dots"), ("LinePattern", LINE, "Beads"), ("EndArrow", LINE, "Knob")] {
            assert_eq!(cell(&back, id, cell_name).0, Some(format!("USE(\"{used}\")")), "{name}: {cell_name}");
        }
        assert_eq!(picture(&back), shown, "{name}: the same picture");
        assert_eq!(run(&mut back, "pattern.list", json!({}))["total"], 4, "{name}");
    }
}

/// A stencil file with a fill pattern, a line end and a master that is none.
fn pattern_stencil() -> Vec<u8> {
    let spec = |id: u32, name: &str, flags: u32| {
        let attrs = format!("{} PatternFlags=\"{flags}\"", ids(300 + id, 400 + id));
        MasterSpec::new(id, name).attrs(&attrs).shapes(&shape(5, &box_cells(0.5, 0.5)))
    };
    let page = PageSpec::new(1, "Page-1").without_part();
    VsdxBuilder::new().document_type(CT_STENCIL).master(spec(1, "Weave", 4)).master(spec(2, "Hook", 2)).master(spec(3, "Plain", 0)).page(page).build()
}

/// A pattern of an open stencil file comes into the drawing in the step that puts it on a shape, once.
#[test]
fn a_shape_takes_a_pattern_of_an_open_stencil_file() {
    let mut s = session();
    let dir = Dir::new();
    let path = dir.write("weaves.vssx", &pattern_stencil());
    let stencil = run(&mut s, "stencil.open", json!({ "path": path }))["id"].as_str().unwrap().to_owned();
    let listed = run(&mut s, "pattern.list", json!({ "stencil": stencil }));
    let names: Vec<&str> = listed["patterns"].as_array().unwrap().iter().map(|r| r["name"].as_str().unwrap()).collect();
    assert_eq!(names, ["Weave", "Hook"]);

    let steps = snapshot(&s).undo_steps;
    run(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": stencil, "fill_pattern_master": "Weave"}));
    assert_eq!(cell(&s, BOX, "FillPattern").0.as_deref(), Some("USE(\"Weave\")"));
    assert_eq!((master(&s, "Weave").pattern_flags, snapshot(&s).undo_steps), (Some(4), steps + 1));
    run(&mut s, "shape.format", json!({"ids": [LINE], "pattern_stencil": stencil, "fill_pattern_master": "Weave", "end_arrow_master": "Hook"}));
    assert_eq!(doc(&s).masters.len(), 2, "Weave came once");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert!(doc(&s).masters.is_empty(), "and goes with the step that brought it");
    let words = refused(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": stencil, "fill_pattern_master": "Plain"}));
    assert!(words.contains("Plain is no fill pattern"), "{words}");
    let words = refused(&mut s, "shape.format", json!({"ids": [BOX], "pattern_stencil": "file-99", "fill_pattern_master": "Weave"}));
    assert!(words.contains("no stencil `file-99` is open"), "{words}");
}
