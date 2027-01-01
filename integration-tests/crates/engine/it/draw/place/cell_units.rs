//! The unit that a length of a shape shows in (`docs/commands/shapes.md`; the vector): the `U` of its cell, which a command gives it with `unit`, which a drag and a
//! save keep, and which is the page's for what DiaCraft makes by itself.

use diacraft_doc::{Cell, CellAddr, Owner, ShapeRef, SheetRef, Value as Held};
use diacraft_engine::Session;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::place::endfill_roundtrip::reopened;
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

const CM: f64 = 1.0 / 2.54;

/// A drawing whose page measures in `units`.
fn page_in(units: &str) -> Session {
    let mut s = blank_session();
    run(&mut s, "page.units", json!({"units": units, "page": 1}));
    s
}

/// A page in inches with a rectangle 2 by 1 inches.
fn two_by_one() -> (Session, u32) {
    let mut s = page_in("IN");
    let id = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    run(&mut s, "shape.size", json!({"ids": [id], "width": 2.0, "height": 1.0, "page": 1}));
    (s, id)
}

fn placement(s: &mut Session, id: u32) -> Value {
    run(s, "shape.placement", json!({"ids": [id], "page": 1}))["shapes"][0].clone()
}

/// The length `name` of shape `id` in inches, and the unit it shows in.
fn shown(s: &mut Session, id: u32, name: &str) -> (f64, String) {
    let of = placement(s, id);
    ((of[name].as_f64().unwrap() * 1.0e6).round() / 1.0e6, of["units"][name].as_str().unwrap().to_owned())
}

/// The unit that the shape's own cell `name` holds.
fn own_unit(s: &Session, id: u32, name: &str) -> Option<String> {
    let shape = doc(s).page(1).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap().clone();
    shape.sheet.cell(name).unwrap_or_else(|| panic!("{id} has no {name} of its own")).unit.as_deref().map(str::to_owned)
}

fn size(s: &mut Session, id: u32, width: f64, unit: Option<&str>) -> Value {
    run(s, "shape.size", json!({"ids": [id], "width": width, "unit": unit, "page": 1}))
}

fn steps(s: &Session) -> usize {
    s.history().unwrap().undo_len()
}

/// The vector: a length keeps the unit it was given, whatever sizes it next.
#[test]
fn a_length_shows_in_the_unit_it_was_given_until_another_is_named() {
    let (mut s, id) = two_by_one();
    assert_eq!(shown(&mut s, id, "width"), (2.0, "IN".to_owned()));
    let before = steps(&s);
    size(&mut s, id, 1.0, Some("CM"));
    assert_eq!((shown(&mut s, id, "width"), steps(&s)), ((1.0, "CM".to_owned()), before + 1));
    assert_eq!(shown(&mut s, id, "height").1, "IN", "the height was not named");
    size(&mut s, id, 3.0 * CM, None);
    assert_eq!(shown(&mut s, id, "width"), (1.181_102, "CM".to_owned()), "a command that names no unit leaves it");
    run(&mut s, "shape.resize", json!({"id": id, "x": 1.0, "y": 1.0, "width": 2.0, "height": 1.0, "page": 1}));
    assert_eq!(shown(&mut s, id, "width"), (2.0, "CM".to_owned()), "a drag of a handle changes the number alone");
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s, id, "width"), (2.0, "IN".to_owned()));
}

/// The same length in another unit is a change and a step; in the unit it has it is none.
#[test]
fn a_unit_alone_is_a_step_and_the_unit_a_length_has_is_none() {
    let (mut s, id) = two_by_one();
    let before = steps(&s);
    size(&mut s, id, 2.0, Some("CM"));
    assert_eq!((shown(&mut s, id, "width"), steps(&s)), ((2.0, "CM".to_owned()), before + 1));
    size(&mut s, id, 2.0, Some("CM"));
    size(&mut s, id, 2.0, None);
    assert_eq!(steps(&s), before + 1);
}

#[test]
fn what_is_no_unit_of_length_is_refused_and_changes_nothing() {
    let (mut s, id) = two_by_one();
    let before = doc(&s).clone();
    for unit in [json!("deg"), json!("DL"), json!("ed"), json!(""), json!("furlong"), json!(3), json!({"width": "CM"})] {
        let refused = s.execute("shape.size", &json!({"ids": [id], "width": 1.0, "unit": unit, "page": 1})).unwrap_err().to_string();
        assert!(refused.contains("unit"), "{unit}: {refused}");
    }
    assert!(*doc(&s) == before);
}

/// Every unit a person may type comes back from each of the three formats, on a place and on a size.
#[test]
fn each_format_keeps_the_units_of_a_shape() {
    for file in ["a.vsdx", "a.odg", "a.diacraft"] {
        for unit in ["CM", "MM", "M", "FT", "F_I", "YD", "PT"] {
            let (mut s, id) = two_by_one();
            size(&mut s, id, 1.5, Some(unit));
            run(&mut s, "shape.place", json!({"ids": [id], "x": 3.0, "unit": unit, "page": 1}));
            let dir = Dir::new();
            run(&mut s, "file.save_as", json!({ "path": dir.path(file) }));
            let mut again = reopened(&dir, file);
            for (name, inches) in [("width", 1.5), ("x", 3.0)] {
                let (number, held) = shown(&mut again, id, name);
                assert!((number - inches).abs() < 1.0e-4 && held == unit, "{file}: {name} is {number} in {held}, not {inches} in {unit}");
            }
            assert_eq!(shown(&mut again, id, "height").1, "IN", "{file}, {unit}: no other cell has it");
        }
    }
}

/// On a page in millimetres what DiaCraft makes says millimetres in its cells, so that another program shows them too.
#[test]
fn what_diacraft_makes_has_the_unit_of_its_page() {
    for (page_units, code) in [("MM", "MM"), ("CM", "CM"), ("F_I", "F_I"), ("IN_F", "IN"), ("IN", "IN")] {
        let mut s = page_in(page_units);
        let dropped = drop_shape(&mut s, "rectangle", 4.0, 4.0);
        let drawn =
            run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}))["id"].as_u64().unwrap() as u32;
        let line = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 6.0], [3.5, 6.0]]}))["id"].as_u64().unwrap() as u32;
        for (id, cells) in
            [(dropped, &["PinX", "PinY"][..]), (drawn, &["PinX", "PinY", "Width", "Height"]), (line, &["BeginX", "BeginY", "EndX", "EndY"])]
        {
            for cell in cells {
                assert_eq!(own_unit(&s, id, cell).as_deref(), Some(code), "{page_units}: {cell} of {id}");
            }
        }
        for id in [drawn, line] {
            let units = placement(&mut s, id)["units"].clone();
            assert!(units.as_object().unwrap().values().all(|unit| unit == page_units), "{page_units}: {units}");
        }
        // The masters that DiaCraft drops on a metric page are in millimetres, and a shape shows its size in the unit of its master.
        let by_master = if matches!(page_units, "MM" | "CM") { "MM" } else { page_units };
        let units = placement(&mut s, dropped)["units"].clone();
        assert_eq!(units, json!({"x": page_units, "y": page_units, "width": by_master, "height": by_master}));
    }
}

/// An inch typed on a page in millimetres is told from the one DiaCraft writes by itself, in the drawing, in a copy and in a file. A drawing that says `IN` for all its places, as those made
/// before this did, shows the unit of the page.
#[test]
fn an_inch_that_was_asked_for_stays_an_inch_on_a_page_in_millimetres() {
    let mut s = page_in("MM");
    let id = drop_shape(&mut s, "rectangle", 4.0, 4.0);
    size(&mut s, id, 2.0, Some("IN"));
    assert_eq!(shown(&mut s, id, "width"), (2.0, "IN_F".to_owned()));
    assert_eq!(own_unit(&s, id, "Width").as_deref(), Some("IN_F"));
    let copy = run(&mut s, "shape.duplicate", json!({"ids": [id], "page": 1}))["ids"][0].as_u64().unwrap() as u32;
    assert_eq!((shown(&mut s, copy, "width").1.as_str(), shown(&mut s, copy, "x").1.as_str()), ("IN_F", "MM"));
    for file in ["b.vsdx", "b.odg", "b.diacraft"] {
        let dir = Dir::new();
        run(&mut s, "file.save_as", json!({ "path": dir.path(file) }));
        let mut again = reopened(&dir, file);
        assert_eq!((shown(&mut again, id, "width").1.as_str(), shown(&mut again, id, "x").1.as_str()), ("IN_F", "MM"), "{file}");
    }
    s.edit("an older drawing", |d| {
        let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0] });
        for (name, inches) in [("PinX", "4"), ("PinY", "4")] {
            let cell = Cell::constant(Held::from_text(inches)).with_unit("IN");
            d.write_cell(&sheet, &CellAddr::direct(name), diacraft_doc::CellEdit::Cell(cell), diacraft_doc::WriteOrigin::Drawing).unwrap();
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(shown(&mut s, id, "x").1, "MM");
}

/// A shape of a master in millimetres shows its size in them on a page in inches, before it has a size of its own and after.
#[test]
fn a_shape_of_a_master_in_millimetres_stays_in_them_on_a_page_in_inches() {
    let block = ShapeBuilder::new(5).cell_u("Width", "1.5748031496063", "MM").cell_u("Height", "0.78740157480315", "MM");
    let master = MasterBuilder::new().name("Block").shape(block);
    let shape = ShapeBuilder::new(1).master(1).cell("PinX", "4").cell("PinY", "4");
    let mut s = blank_session();
    s.edit("build", |d| {
        *d = DocBuilder::new()
            .master(1, master)
            .page(1, PageBuilder::new().name("Page-1").cell("PageWidth", "8.5").cell("PageHeight", "11").shape(shape))
            .build();
        Ok(())
    })
    .unwrap();
    run(&mut s, "page.units", json!({"units": "IN", "page": 1}));
    assert_eq!((shown(&mut s, 1, "width").1.as_str(), shown(&mut s, 1, "x").1.as_str()), ("MM", "IN"));
    size(&mut s, 1, 2.0, None);
    assert_eq!((shown(&mut s, 1, "width"), own_unit(&s, 1, "Width").as_deref()), ((2.0, "MM".to_owned()), Some("MM")));
}

/// A line's ends, its length by the unit of its width, and a guide's place.
#[test]
fn a_line_and_a_guide_take_the_unit_of_each_length() {
    let mut s = page_in("IN");
    let line = run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 6.0], [3.5, 6.0]]}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "shape.set_end", json!({"id": line, "end": "end", "x": 4.0, "unit": "CM", "page": 1}));
    assert_eq!((shown(&mut s, line, "width").1.as_str(), &placement(&mut s, line)["units"]["end_x"]), ("IN", &json!("CM")));
    assert_eq!((&placement(&mut s, line)["units"]["end_y"], &placement(&mut s, line)["units"]["begin_x"]), (&json!("IN"), &json!("IN")));
    run(&mut s, "shape.set_length", json!({"id": line, "length": 2.0, "unit": "MM", "page": 1}));
    assert_eq!((shown(&mut s, line, "width").1.as_str(), placement(&mut s, line)["length"].as_f64()), ("MM", Some(2.0)));
    // The route is worked out again, and the unit stays beside the formula.
    run(&mut s, "shape.set_end", json!({"id": line, "end": "end", "x": 5.0, "page": 1}));
    assert_eq!((shown(&mut s, line, "width").1.as_str(), &placement(&mut s, line)["units"]["end_x"]), ("MM", &json!("CM")));

    let guide = run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "guide.move", json!({"id": guide, "pin": {"x": 2.0}, "unit": {"x": "CM"}, "page": 1}));
    assert_eq!((shown(&mut s, guide, "x"), shown(&mut s, guide, "y").1), ((2.0, "CM".to_owned()), "IN".to_owned()));
    let point = run(&mut s, "guide.add", json!({"page": 1, "x": 3.0, "y": 3.0}))["id"].as_u64().unwrap() as u32;
    run(&mut s, "guide.move", json!({"id": point, "x": 3.0, "y": 2.0, "unit": {"y": "MM"}, "page": 1}));
    assert_eq!((shown(&mut s, point, "x").1, shown(&mut s, point, "y")), ("IN".to_owned(), (2.0, "MM".to_owned())));
}

/// A lock puts the value back, and the unit with it.
#[test]
fn a_size_that_a_lock_holds_keeps_its_unit() {
    let (mut s, id) = two_by_one();
    let free = drop_shape(&mut s, "rectangle", 7.0, 4.0);
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "LockWidth", "formula": "1"}));
    run(&mut s, "shape.size", json!({"ids": [id, free], "width": 1.0, "unit": "CM", "page": 1}));
    assert_eq!((shown(&mut s, id, "width"), shown(&mut s, free, "width")), ((2.0, "IN".to_owned()), (1.0, "CM".to_owned())));
}

/// An end of a connector that is let go of, dragged and glued again, and that goes with the shape it is glued to, stays in the unit that was typed for it.
#[test]
fn an_end_that_is_glued_and_let_go_of_keeps_its_unit() {
    let mut s = page_in("IN");
    let (from, to) = (drop_shape(&mut s, "rectangle", 2.0, 4.0), drop_shape(&mut s, "rectangle", 7.0, 4.0));
    let made = run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 8.0}, "to": {"x": 5.0, "y": 8.0}, "page": 1}));
    let line = made["id"].as_u64().unwrap() as u32;
    let units = |s: &mut Session| {
        let units = placement(s, line)["units"].clone();
        ["begin_x", "end_x", "end_y"].map(|name| units[name].as_str().unwrap().to_owned())
    };
    run(&mut s, "shape.set_end", json!({"id": line, "end": "end", "x": 6.0, "unit": "CM", "page": 1}));
    assert_eq!(units(&mut s), ["IN", "CM", "IN"]);
    for target in [json!({"id": to}), json!({"x": 6.0, "y": 7.0}), json!({"id": from}), json!({"id": to})] {
        run(&mut s, "connector.reconnect", json!({"id": line, "end": "end", "target": target, "page": 1}));
        assert_eq!(units(&mut s), ["IN", "CM", "IN"], "{target}");
    }
    run(&mut s, "shape.move", json!({"ids": [to], "dx": 0.5, "dy": 0.5, "page": 1}));
    assert_eq!(units(&mut s), ["IN", "CM", "IN"], "it follows its shape");
}
