//! A pool or a lane that a person gives white is filled whole, as with any other colour, though white is also what the theme answers with none.

use diacraft_doc::{Cell, CellAddr, Resolver, SheetRef, Value};
use diacraft_engine::{ClipboardOffer, Session};
use serde_json::{Value as Json, json};

use super::{Page, WHITE, all_ids, at, of, shape};
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{check_session, run, snapshot};

/// How the colour is given: with no theme, under one, under one that is taken off afterwards, and as the very colour that the theme fills the part with.
const CASES: [&str; 4] = ["no theme", "a theme", "a theme taken off", "the colour of the theme"];

/// The cells that decide what is filled: the colour, the pattern and the gradient of the fill, and the `NoFill` of each figure. A value is read as its number where it has one,
/// for a computed `TRUE` and a written 1 are the same answer.
fn fill_cells(s: &Session, id: u32) -> Vec<(Option<String>, Option<String>)> {
    let sheet = &shape(s, id).sheet;
    let read = |cell: Option<&Cell>| {
        let formula = cell.and_then(|cell| cell.formula.text()).map(str::to_owned);
        let value = cell.and_then(|cell| cell.value.as_ref()).map(|value| value.number().map_or_else(|| value.text().to_owned(), |n| n.to_string()));
        (formula, value)
    };
    let direct = ["FillForegnd", "FillPattern", "FillGradientEnabled"].map(|name| read(sheet.cell(name)));
    let figures = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| read(section.cells.get("NoFill")));
    direct.into_iter().chain(figures).collect()
}

/// Whether the body of a pool or a lane is filled: its second figure, after the bar of the heading. (The divider of a pool, which comes next, is a line alone.)
fn fills_its_body(s: &Session, id: u32) -> bool {
    let body = shape(s, id).sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").nth(1);
    body.and_then(|section| section.cells.get("NoFill")).and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(0.0)
}

/// The `Geometry2.NoFill` of shape `id`, read through its master and styles.
fn body_no_fill(s: &Session, id: u32) -> Option<f64> {
    let d = doc(s);
    let addr = CellAddr::in_section("Geometry", Some(1), "NoFill");
    Resolver::new(d).resolve(&SheetRef::Shape(at(d, id)), &addr)?.value.cell?.value.as_ref()?.number()
}

/// Whether the part is filled with `colour`, heading and body.
fn is_whole(s: &mut Session, id: u32, colour: &Json) -> bool {
    let pattern = shape(s, id).sheet.cell("FillPattern").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    of(s, id, "fill") == *colour && pattern == Some(1.0) && fills_its_body(s, id)
}

/// White (and the colour of the theme) fills a pool and its lane whole, and the heading of a phase, in each of [`CASES`]. Catches the body left open, and a heading that is gone once the theme is.
#[test]
fn a_white_given_to_a_pool_or_a_lane_fills_it_whole() {
    for case in CASES {
        let mut p = Page::new();
        let ([frame, _, lane], phase) = (p.pool, p.phases[0]);
        if case != "no theme" {
            run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
        }
        let paint = if case == "the colour of the theme" { of(&mut p.s, frame, "fill") } else { json!(WHITE) };
        run(&mut p.s, "shape.format", json!({"ids": [frame, lane, phase], "fill": paint}));
        if case == "a theme taken off" {
            run(&mut p.s, "theme.apply", json!({"theme": "none"}));
        }
        for id in [frame, lane] {
            assert!(is_whole(&mut p.s, id, &paint), "{case}: {id} with {paint}");
        }
        assert_eq!(of(&mut p.s, phase, "fill"), paint, "{case}: the heading of a phase");
        check_session(&p.s).unwrap();
    }
}

/// An instance of a master made from a BPMN pool takes a white fill on the bodies and headings of its frame and lane, which it inherits from the master.
#[test]
fn a_filled_instance_of_a_pool_master_fills_its_body() {
    let mut p = Page::new();
    let pool = p.pool;
    run(&mut p.s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": pool, "name": "Pool master"}));
    let dropped = id_of(&run(&mut p.s, "shape.drop", json!({"stencil": "document", "master": "Pool master", "page": 1, "x": 6.0, "y": 3.0})));
    let ids: Vec<u32> = {
        let d = doc(&p.s);
        let at = at(d, dropped);
        let shape = d.shape(&at).unwrap();
        std::iter::once(dropped).chain(shape.children.iter().map(|child| child.id)).collect()
    };
    run(&mut p.s, "shape.format", json!({"ids": [dropped], "fill": WHITE}));
    let mut bodies = 0;
    for id in ids {
        if let Some(value) = body_no_fill(&p.s, id) {
            assert_eq!(value, 0.0, "Geometry2.NoFill of the body of {id} of an instance filled white");
            assert_eq!(of(&mut p.s, id, "open_body"), json!(false), "the body of {id} is filled");
            bodies += 1;
        }
    }
    assert!(bodies >= 2, "the frame and the lane have a body");
    check_session(&p.s).unwrap();
}

/// Use Default with a pattern in one command fills the body of a pool that was already filled whole.
#[test]
fn use_default_with_a_pattern_in_one_command_fills_the_body_of_a_pool() {
    for theme in [None, Some("tidepool")] {
        let mut p = Page::new();
        let [frame, _, lane] = p.pool;
        if let Some(theme) = theme {
            run(&mut p.s, "theme.apply", json!({"theme": theme}));
        }
        run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
        run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": "default", "fill_pattern": 5}));
        for id in [frame, lane] {
            assert_eq!(body_no_fill(&p.s, id), Some(0.0), "{theme:?}: Geometry2.NoFill of {id}");
        }
        check_session(&p.s).unwrap();
    }
}

/// A white pool stays white when it is made larger, when a lane is put beside another and given white too, and when the drawing is saved and opened again.
#[test]
fn a_white_pool_stays_whole_after_a_resize_a_lane_beside_it_and_a_save() {
    let mut p = Page::new();
    let [frame, _, lane] = p.pool;
    let white = json!(WHITE);
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
    run(&mut p.s, "shape.resize", json!({"id": frame, "x": 9.0, "y": 3.0, "width": 9.0, "height": 2.5}));
    run(&mut p.s, "swimlane.resize", json!({"id": lane, "size": 1.75}));
    for id in [frame, lane] {
        assert!(is_whole(&mut p.s, id, &white), "resized: {id}");
    }
    let new = id_of(&run(&mut p.s, "swimlane.insert", json!({"lane": lane})));
    assert!(!fills_its_body(&p.s, new), "a new lane has the fill of a fresh one");
    run(&mut p.s, "shape.format", json!({"ids": [new], "fill": WHITE}));
    for id in [frame, lane, new] {
        assert!(is_whole(&mut p.s, id, &white), "a lane beside it: {id}");
    }
    let dir = Dir::new();
    for file in ["white.vsdx", "white.odg", "white.diacraft"] {
        run(&mut p.s, "file.save_as", json!({"path": dir.path(file)}));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({"path": dir.path(file)}));
        for id in [frame, lane, new] {
            assert!(is_whole(&mut back, id, &white), "{file}: {id}");
        }
        run(&mut back, "swimlane.resize", json!({"id": lane, "size": 2.0}));
        assert!(is_whole(&mut back, lane, &white), "{file}: laid out again");
    }
}

/// Use Default gives a white pool back as a fresh one, with a theme and with none, and Undo gives each step back cell by cell.
#[test]
fn use_default_gives_a_white_pool_back_as_a_fresh_one() {
    for theme in [None, Some("tidepool")] {
        let mut p = Page::new();
        let ([frame, _, lane], phase) = (p.pool, p.phases[0]);
        let ids = [frame, lane, phase];
        if let Some(theme) = theme {
            run(&mut p.s, "theme.apply", json!({"theme": theme}));
        }
        let fresh = ids.map(|id| fill_cells(&p.s, id));
        let start = snapshot(&p.s);
        run(&mut p.s, "shape.format", json!({"ids": ids, "fill": WHITE}));
        let white = snapshot(&p.s);
        run(&mut p.s, "shape.format", json!({"ids": ids, "fill": "default"}));
        for (id, fresh) in ids.into_iter().zip(&fresh) {
            assert_eq!(&fill_cells(&p.s, id), fresh, "{theme:?}: {id}");
        }
        for id in [frame, lane] {
            assert!(!fills_its_body(&p.s, id), "{theme:?}: {id}");
        }
        run(&mut p.s, "edit.undo", json!({}));
        assert_eq!(snapshot(&p.s).document, white.document, "{theme:?}: undo of Use Default");
        run(&mut p.s, "edit.undo", json!({}));
        assert_eq!(snapshot(&p.s).document, start.document, "{theme:?}: undo of white");
        check_session(&p.s).unwrap();
    }
}

/// Use Default on a pool that nobody gave a colour changes no cell of its fill, and a resize and a lane leave it open.
#[test]
fn a_pool_that_nobody_coloured_keeps_its_cells() {
    let mut p = Page::new();
    let [frame, _, lane] = p.pool;
    let fresh = [frame, lane].map(|id| fill_cells(&p.s, id));
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": "default"}));
    assert_eq!([frame, lane].map(|id| fill_cells(&p.s, id)), fresh, "Use Default");
    run(&mut p.s, "swimlane.resize", json!({"id": lane, "size": 1.75}));
    for id in [frame, lane] {
        assert!(!fills_its_body(&p.s, id), "laid out again: {id}");
    }
}

/// A Quick Style gives the fill back to the theme, which leaves the body of a pool open, and a colour given afterwards fills it whole again.
#[test]
fn a_quick_style_leaves_the_body_of_a_white_pool_to_the_theme() {
    let mut p = Page::new();
    let [frame, _, lane] = p.pool;
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
    run(&mut p.s, "shape.quick_style", json!({"ids": [frame, lane], "row": 1, "column": 1}));
    for id in [frame, lane] {
        assert!(!fills_its_body(&p.s, id), "after the Quick Style: {id}");
    }
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
    for id in [frame, lane] {
        assert!(is_whole(&mut p.s, id, &json!(WHITE)), "white again: {id}");
    }
}

/// The pools and lanes of the first page: the shapes whose look says whether the body is open.
fn pool_parts(s: &mut Session) -> Vec<u32> {
    all_ids(s).into_iter().filter(|id| of(s, *id, "open_body").is_boolean()).collect()
}

/// Asserts that each of `ids` is white, heading and body.
fn assert_white(s: &mut Session, ids: &[u32], what: &str) {
    for id in ids {
        assert!(is_whole(s, *id, &json!(WHITE)), "{what}: {id}");
    }
}

/// A variant of the theme, Duplicate and a paste into another drawing, with a theme and with none, keep a white pool white.
#[test]
fn a_variant_a_duplicate_and_a_paste_keep_a_white_pool_whole() {
    let mut p = Page::new();
    let [frame, _, lane] = p.pool;
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
    run(&mut p.s, "theme.apply", json!({"theme": "tidepool"}));
    for variant in [1, 2, 3] {
        run(&mut p.s, "theme.variant", json!({"colors": variant, "styles": variant}));
        assert_white(&mut p.s, &[frame, lane], "variant");
    }
    let before = pool_parts(&mut p.s);
    run(&mut p.s, "shape.duplicate", json!({"ids": [frame]}));
    let new: Vec<u32> = pool_parts(&mut p.s).into_iter().filter(|id| !before.contains(id)).collect();
    assert_eq!(new.len(), 2, "the frame and the lane again");
    assert_white(&mut p.s, &new, "Duplicate");
    run(&mut p.s, "edit.copy", json!({"ids": [frame]}));
    let copied = p.s.clipboard_fragment().unwrap().unwrap().fragment;
    for theme in [None, Some("fernwood")] {
        let mut other = Session::isolated();
        run(&mut other, "file.new", json!({}));
        if let Some(theme) = theme {
            run(&mut other, "theme.apply", json!({"theme": theme}));
        }
        other.receive_clipboard(ClipboardOffer::Shapes(&copied)).unwrap();
        run(&mut other, "edit.paste", json!({}));
        let pasted = pool_parts(&mut other);
        assert_eq!(pasted.len(), 2, "{theme:?}: the frame and the lane");
        assert_white(&mut other, &pasted, "pasted");
        check_session(&other).unwrap();
    }
}

/// A pattern or a gradient given alone, as Format Shape gives them, fills the pool whole, and Use Default opens the body again.
#[test]
fn a_pattern_or_a_gradient_given_alone_fills_a_pool_whole() {
    let give: [(&str, Json); 2] = [("shape.format", json!({"fill_pattern": 5})), ("shape.gradient", json!({"on": true}))];
    for theme in [None, Some("tidepool")] {
        for (command, what) in &give {
            let mut p = Page::new();
            let [frame, _, lane] = p.pool;
            if let Some(theme) = theme {
                run(&mut p.s, "theme.apply", json!({"theme": theme}));
            }
            let mut params = what.clone();
            params["ids"] = json!([frame, lane]);
            run(&mut p.s, command, params);
            for id in [frame, lane] {
                assert!(fills_its_body(&p.s, id), "{theme:?}, {what}: {id}");
                assert_eq!(of(&mut p.s, id, "open_body"), json!(false), "{theme:?}, {what}: {id}");
            }
            run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": "default"}));
            for id in [frame, lane] {
                assert!(!fills_its_body(&p.s, id), "{theme:?}, {what}, Use Default: {id}");
            }
            check_session(&p.s).unwrap();
        }
    }
}

/// A transparency or the colour between the marks of a pattern is no fill: given alone to a fresh pool it leaves the body open, and on a white pool it goes over the whole.
#[test]
fn a_transparency_given_alone_leaves_the_body_of_a_pool_as_it_is() {
    let mut p = Page::new();
    let [frame, _, lane] = p.pool;
    let alone = json!({"ids": [frame, lane], "fill_transparency": 40, "fill_background": "#00ff00"});
    run(&mut p.s, "shape.format", alone.clone());
    for id in [frame, lane] {
        assert_eq!(of(&mut p.s, id, "open_body"), json!(true), "a fresh pool: {id}");
    }
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
    run(&mut p.s, "shape.format", alone);
    assert_white(&mut p.s, &[frame, lane], "a white pool");
    for id in [frame, lane] {
        assert_eq!(of(&mut p.s, id, "fill_transparency"), json!(40.0), "{id}");
    }
}

/// A white pool changed to a rectangle is a white rectangle, and only a pool and its lanes say whether their body is open.
#[test]
fn a_white_pool_changed_to_a_rectangle_is_a_white_rectangle() {
    let mut p = Page::new();
    let [frame, list, lane] = p.pool;
    for id in [list, p.lanes[0], p.phases[0], p.beside[0]] {
        assert_eq!(of(&mut p.s, id, "open_body"), Json::Null, "no pool: {id}");
    }
    assert_eq!(of(&mut p.s, lane, "open_body"), json!(true));
    run(&mut p.s, "shape.format", json!({"ids": [frame, lane], "fill": WHITE}));
    assert_eq!(of(&mut p.s, lane, "open_body"), json!(false));
    let answer = run(&mut p.s, "shape.change", json!({"ids": [frame], "master": "rectangle"}));
    let changed = u32::try_from(answer["changed"][0].as_u64().unwrap()).unwrap();
    assert_eq!((of(&mut p.s, changed, "fill"), of(&mut p.s, changed, "open_body")), (json!(WHITE), Json::Null));
    run(&mut p.s, "shape.format", json!({"ids": [changed], "fill": "default"}));
    let cells = fill_cells(&p.s, changed);
    assert_eq!(
        (cells[0].0.as_deref(), cells[3].0.as_deref()),
        (Some("THEMEVAL()"), None),
        "Use Default hands it to the theme as any rectangle, with no formula of a pool"
    );
    assert!(fills_its_body(&p.s, lane), "its lane keeps its fill");
}
