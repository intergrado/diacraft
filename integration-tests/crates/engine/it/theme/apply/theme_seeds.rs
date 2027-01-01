//! A page that comes to another theme gives its sketched shapes new seeds. The seeds are pinned where a test does not say
//! otherwise.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::theme::PreviewRequest;
use diacraft_engine::{EngineError, Session};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

/// A blank drawing whose seeds are pinned.
fn pinned() -> Session {
    let mut s = blank_session();
    s.pin_sketch_seeds(Some(7));
    s
}

fn sheet_of(d: &Document, page: u32, id: u32) -> SheetRef {
    SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap())
}

/// The seed the shape holds itself: its formula and its number. `None` where it holds none.
fn seed_on(s: &Session, page: u32, id: u32) -> Option<(Option<String>, f64)> {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    match shape.sheet.lookup(&CellAddr::direct("SketchSeed")) {
        Lookup::Found(cell) => Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().and_then(CellValue::number).unwrap())),
        _ => None,
    }
}

fn seed(s: &Session, id: u32) -> Option<(Option<String>, f64)> {
    seed_on(s, 1, id)
}

/// The seed as it was set, a plain 100.
fn hundred() -> Option<(Option<String>, f64)> {
    Some((None, 100.0))
}

/// A seed that a command drew: a whole number from 1 to 65,535 with no formula, and not the 100 the shape held.
fn renewed(held: Option<(Option<String>, f64)>) -> bool {
    matches!(held, Some((None, n)) if n.fract() == 0.0 && (1.0..=65_535.0).contains(&n) && n != 100.0)
}

/// Sketches the shape `id` of page `page` with the seed 100.
fn sketch(s: &mut Session, page: u32, id: u32) {
    run(s, "shape.sketch", json!({"ids": [id], "page": page, "on": true, "seed": 100}));
}

/// A sketched rectangle with the seed 100 on page 1.
fn sketched(s: &mut Session, x: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    sketch(s, 1, id);
    id
}

fn steps(s: &Session) -> usize {
    snapshot(s).undo_steps
}

fn put(s: &mut Session, id: u32, name: &str, cell: Cell) {
    s.edit("test: a cell", |d: &mut Document| {
        let sheet = sheet_of(d, 1, id);
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Cell(cell), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

#[test]
fn another_theme_gives_a_sketched_shape_a_new_seed() {
    let mut s = pinned();
    let id = sketched(&mut s, 3.0);
    let before = steps(&s);
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert!(renewed(seed(&s, id)), "{:?}", seed(&s, id));
    assert_eq!(steps(&s), before + 1, "the seed is part of the theme's own step");
    let drawn = seed(&s, id);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(seed(&s, id), hundred(), "one undo brings the old seed back");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(seed(&s, id), drawn);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn the_same_theme_again_is_no_step() {
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = sketched(&mut s, 3.0);
    let before = steps(&s);
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["changed_pages"], json!([]), "{r}");
    assert!(r.get("seeds_renewed").is_none(), "{r}");
    assert_eq!((steps(&s), seed(&s, id)), (before, hundred()));
}

#[test]
fn a_variant_a_colour_set_and_effects_leave_the_seed() {
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = sketched(&mut s, 3.0);
    for (command, params) in [
        ("theme.variant", json!({"variant": 2})),
        ("theme.color_set", json!({"set": "copper_flake"})),
        ("theme.effects", json!({"scheme": "moonhalo"})),
        ("theme.connectors", json!({"scheme": "moonhalo"})),
        ("theme.embellishment", json!({"level": "high"})),
    ] {
        let r = run(&mut s, command, params);
        assert_eq!(r["changed_pages"], json!([1]), "{command}: it changes the page: {r}");
        assert!(r.get("seeds_renewed").is_none(), "{command}: {r}");
        assert_eq!(seed(&s, id), hundred(), "{command}");
    }
}

#[test]
fn none_takes_the_theme_off_and_renews() {
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = sketched(&mut s, 3.0);
    let r = run(&mut s, "theme.apply", json!({"theme": "none"}));
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert!(renewed(seed(&s, id)), "{:?}", seed(&s, id));
}

#[test]
fn a_color_set_on_a_page_with_no_theme_is_another_theme() {
    let mut s = pinned();
    let id = sketched(&mut s, 3.0);
    let r = run(&mut s, "theme.color_set", json!({"set": "copper_flake"}));
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert!(renewed(seed(&s, id)), "{:?}", seed(&s, id));
}

#[test]
fn a_shape_with_no_seed_of_its_own_gets_none() {
    // The switch for the whole drawing is no theme: it gives no shape a seed.
    let mut s = pinned();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "document.sketch", json!({"on": true}));
    assert_eq!(seed(&s, id), None);
    // Nor does a theme on a shape that draws no sketch.
    run(&mut s, "document.sketch", json!({"on": false}));
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(r.get("seeds_renewed").is_none(), "{r}");
    assert_eq!(seed(&s, id), None);
}

#[test]
fn a_theme_with_the_sketch_on_gives_a_shape_that_held_none_one() {
    // The sketch is on the drawing's styles, so the rectangle is sketched once the theme is on, and holds no seed of its own.
    let mut s = pinned();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "document.sketch", json!({"on": true}));
    let before = steps(&s);
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert!(renewed(seed(&s, a)), "{:?}", seed(&s, a));
    assert_eq!(steps(&s), before + 1);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    assert!(seed(&s, b).is_none_or(|(_, n)| n == 0.0), "a shape dropped later holds none: {:?}", seed(&s, b));
    run(&mut s, "edit.undo", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(seed(&s, a), None, "undo takes the seed away");
}

#[test]
fn a_seed_of_a_plain_shape_stays() {
    let mut s = pinned();
    let id = sketched(&mut s, 3.0);
    run(&mut s, "shape.sketch", json!({"ids": [id], "on": false}));
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(r.get("seeds_renewed").is_none(), "{r}");
    assert_eq!(seed(&s, id), hundred());
}

#[test]
fn a_member_of_a_group_is_renewed() {
    let mut s = pinned();
    let (a, b) = (sketched(&mut s, 3.0), sketched(&mut s, 6.0));
    run(&mut s, "shape.group", json!({"ids": [a, b], "page": 1}));
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["seeds_renewed"], 2, "{r}");
    assert!(renewed(seed(&s, a)) && renewed(seed(&s, b)), "{:?} {:?}", seed(&s, a), seed(&s, b));
    assert_ne!(seed(&s, a), seed(&s, b), "each gets its own");
}

#[test]
fn a_locked_layer_and_cleared_allow_themes_keep_the_seed() {
    let mut s = pinned();
    let (held, cleared, free) = (sketched(&mut s, 2.0), sketched(&mut s, 4.0), sketched(&mut s, 6.0));
    let (x, y) = (sketched(&mut s, 8.0), sketched(&mut s, 9.5));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [x, y], "page": 1})));
    run(&mut s, "shape.allow_themes", json!({"ids": [cleared, group], "allow": false, "page": 1}));
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [held], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert!(renewed(seed(&s, free)), "{:?}", seed(&s, free));
    for (name, id) in [("a locked layer", held), ("Allow Themes cleared", cleared), ("a member of such a group", x), ("the other member", y)] {
        assert_eq!(seed(&s, id), hundred(), "{name}");
    }
}

#[test]
fn a_guarded_seed_stays() {
    let mut s = pinned();
    let (guarded, free) = (sketched(&mut s, 3.0), sketched(&mut s, 6.0));
    put(&mut s, guarded, "SketchSeed", Cell::with_formula("GUARD(100)", Some(CellValue::from_text("100"))));
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert_eq!(seed(&s, guarded), Some((Some("GUARD(100)".to_owned()), 100.0)));
    assert!(renewed(seed(&s, free)), "{:?}", seed(&s, free));
}

#[test]
fn a_preview_shows_the_old_wobble() {
    let mut s = pinned();
    let id = sketched(&mut s, 3.0);
    let shown = s.preview_theme(1, &PreviewRequest::Theme { id: "tidepool".to_owned(), variant: 0 }).unwrap().document;
    let shape = shown.shape(&shown.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    assert_eq!(shape.sheet.cell("SketchSeed").and_then(|c| c.value.as_ref()).and_then(CellValue::number), Some(100.0));
    assert_eq!(seed(&s, id), hundred());
}

#[test]
fn scope_all_renews_only_the_pages_that_changed() {
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let first = sketched(&mut s, 3.0);
    run(&mut s, "page.add", json!({"name": "Second"}));
    let page = doc(&s).pages.get(1).unwrap().id;
    let second = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0})));
    sketch(&mut s, page, second);
    let r = run(&mut s, "theme.apply", json!({"theme": "tidepool", "scope": "all"}));
    assert_eq!(r["changed_pages"], json!([page]), "{r}");
    assert_eq!(r["seeds_renewed"], 1, "{r}");
    assert_eq!(seed(&s, first), hundred(), "the page that had the theme keeps its seed");
    assert!(renewed(seed_on(&s, page, second)), "the page that came to it gets a new one: {:?}", seed_on(&s, page, second));
}

/// The seeds are not pinned: three tries from the same drawing draw three numbers.
#[test]
fn an_undo_and_a_second_try_give_another_seed() {
    let mut s = blank_session();
    let id = sketched(&mut s, 3.0);
    let mut seen = Vec::new();
    for _ in 0..3 {
        run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
        seen.push(seed(&s, id).unwrap().1);
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(seed(&s, id), hundred());
    }
    assert!(seen[0] != seen[1] && seen[1] != seen[2] && seen[0] != seen[2], "{seen:?}");
}

#[test]
fn a_command_says_how_many_seeds_it_renewed_only_when_it_renewed_some() {
    let mut s = pinned();
    drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let r: Value = run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(r.get("seeds_renewed").is_none(), "{r}");
}
