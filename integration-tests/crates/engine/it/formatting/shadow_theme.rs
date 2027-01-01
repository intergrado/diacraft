//! A shadow that follows the theme, as the Format Painter passes it on:
//! `shape.formatting` says which shadow cells a shape takes from the theme and the numbers the theme's call reads (`shadow_theme`), and `shape.shadow` with `theme` writes those
//! cells as the call `THEMEVAL()` on another shape, so that it draws the same shadow and follows a later theme change. The theme part is composed here: every entry of its
//! effect list holds an outer shadow, or none.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, WriteOrigin};
use diacraft_engine::Session;
use diacraft_testkit::theme::{ThemeXml, effect, srgb_clr};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::formatting::shape_cells::format::{local, number, px, render};
use crate::{blank_session, check_session, run};

const CELLS: [&str; 8] = [
    "ShdwForegnd",
    "ShdwForegndTrans",
    "ShdwPattern",
    "ShapeShdwType",
    "ShapeShdwOffsetX",
    "ShapeShdwOffsetY",
    "ShapeShdwScaleFactor",
    "ShapeShdwBlur",
];

/// A theme part numbered `scheme` whose six effect entries hold an outer shadow of 3 points blur and 9 points away at 45 degrees, or none.
fn part(scheme: u32, shadow: bool) -> ThemeXml {
    let colour = srgb_clr("203040", &[("alpha", 60_000)]);
    let one = effect(shadow.then_some((38_100, 114_300, 2_700_000, colour.as_str())));
    ThemeXml { scheme, effects: vec![one; 6], ..ThemeXml::default() }
}

fn set_page(d: &mut Document, name: &str, value: &str) -> Result<(), diacraft_engine::EngineError> {
    d.write_cell(
        &diacraft_doc::SheetRef::Page(1),
        &CellAddr::direct(name),
        CellEdit::Cell(Cell::constant(diacraft_doc::Value::from_text(value))),
        WriteOrigin::Drawing,
    )
    .map(|_| ())
    .map_err(|e| diacraft_engine::EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
}

/// A drawing whose page selects the theme numbered 40 (a shadow in every entry), which holds the part numbered 41 (no shadow) too, with two rectangles dropped after that.
fn made() -> (Session, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({"theme": "tidepool", "page": 1}));
    let (with, without) = (part(40, true).part(), part(41, false).part());
    s.edit("test: the composed themes", |d: &mut Document| {
        d.themes.push(with.clone());
        d.themes.push(without.clone());
        for name in ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex", "ConnectorSchemeIndex", "FontSchemeIndex"] {
            set_page(d, name, "40")?;
        }
        Ok(())
    })
    .unwrap();
    let source = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let target = drop_shape(&mut s, "rectangle", 8.0, 4.0);
    (s, source, target)
}

/// The page's effect scheme changed to the part numbered `scheme`.
fn switch_effects(s: &mut Session, scheme: u32) {
    s.edit("test: another theme", |d: &mut Document| set_page(d, "EffectSchemeIndex", &scheme.to_string())).unwrap();
}

fn look(s: &mut Session, id: u32) -> Value {
    run(s, "shape.formatting", json!({"ids": [id]}))["shapes"][0].clone()
}

/// Whether the cell of shape `id` is the theme's call, its own or the one it inherits.
fn themed(s: &mut Session, id: u32, cell: &str) -> bool {
    run(s, "sheet.cell", json!({"id": id, "page": 1, "cell": cell}))["formula"] == json!("THEMEVAL()")
}

/// What the Format Painter sends for a source: the six constants of the look and the theme link.
fn paint_params(l: &Value, target: u32) -> Value {
    let shadow = &l["shadow"];
    json!({
        "ids": [target],
        "on": true,
        "color": shadow["color"], "transparency": shadow["transparency"], "size": shadow["size"], "blur": shadow["blur"],
        "angle": shadow["angle"], "distance": shadow["distance"],
        "theme": l["shadow_theme"],
    })
}

/// A source that takes its shadow from the theme says so, with the cells and the numbers the theme's call reads.
#[test]
fn shape_formatting_says_which_shadow_cells_follow_the_theme_and_the_numbers_they_read() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    let l = look(&mut s, source);
    assert!(l["shadow"].is_object(), "the theme's shadow is drawn: {l}");
    let link = &l["shadow_theme"];
    let cells: Vec<&str> = link["cells"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert_eq!(cells, CELLS, "every cell of the shadow reads the theme: {link}");
    assert_eq!(link["quick"]["QuickStyleEffectsMatrix"], json!(1), "{link}");
    assert_eq!(link["quick"]["QuickStyleShadowColor"], json!(100), "{link}");
    for name in ["ThemeIndex", "ColorSchemeIndex", "EffectSchemeIndex"] {
        assert_eq!(link["quick"][name], json!(65534), "{name}: {link}");
    }
    // A shape with no shadow says nothing of the theme.
    run(&mut s, "shape.shadow", json!({"ids": [target], "on": false}));
    assert!(look(&mut s, target)["shadow"].is_null());
    assert!(look(&mut s, target).get("shadow_theme").is_none());
    assert_eq!(check_session(&s), Ok(()));
}

/// A shadow set by hand on a drawing with no theme is constants: it says nothing of the theme.
#[test]
fn a_shadow_of_constants_says_nothing_of_the_theme() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    run(&mut s, "shape.shadow", json!({"ids": [id], "preset": "bottom", "blur": 9}));
    let l = look(&mut s, id);
    assert!(l["shadow"].is_object() && l.get("shadow_theme").is_none(), "{l}");
}

/// The vector of the row: a themed shadow painted onto a shape with none of its own is the call `THEMEVAL()` there, drawn as the source's is, and neither draws a shadow once
/// the theme's entry has none. Two undos put the drawing back.
#[test]
fn a_themed_shadow_is_painted_as_a_theme_link_and_follows_the_theme_afterwards() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut s, "shape.shadow", json!({"ids": [target], "on": false}));
    assert!(look(&mut s, target)["shadow"].is_null(), "the target holds ShdwPattern 0 of its own and draws none");
    let steps = s.history().map_or(0, |h| h.undo_len());
    let start = look(&mut s, target);
    let l = look(&mut s, source);
    let answer = run(&mut s, "shape.shadow", paint_params(&l, target));
    assert_eq!(answer["formatted"], json!(1), "{answer}");
    assert_eq!(s.history().map_or(0, |h| h.undo_len()), steps + 1, "one undo step");
    for name in CELLS {
        assert!(themed(&mut s, target, name), "{name} is the theme's call on the target: {:?}", local(doc(&s), target, name));
    }
    assert_eq!(
        number(&local(doc(&s), target, "QuickStyleEffectsMatrix").unwrap()),
        1.0,
        "the entry the theme reads is the source's, written because the target's style says another"
    );
    assert!(
        local(doc(&s), target, "ShdwPattern").is_none(),
        "the 0 the target held is out: its styles call the theme in ShdwPattern, and it reads the call"
    );
    let painted = look(&mut s, target);
    assert_eq!(painted["shadow"], l["shadow"], "it draws the source's shadow now");
    assert_eq!(painted["shadow_theme"], l["shadow_theme"], "and takes the theme the way the source does");
    // The same call again is no step.
    assert_eq!(run(&mut s, "shape.shadow", paint_params(&l, target))["formatted"], json!(0));

    // A theme whose entry holds no shadow: neither shape draws one.
    switch_effects(&mut s, 41);
    assert!(look(&mut s, source)["shadow"].is_null(), "the source follows the theme");
    assert!(look(&mut s, target)["shadow"].is_null(), "so does the target: {}", look(&mut s, target));
    // And back: both draw the theme's shadow again.
    switch_effects(&mut s, 40);
    assert_eq!(look(&mut s, target)["shadow"], look(&mut s, source)["shadow"]);

    // Undo, the two theme changes and then the paint, puts the target back as it was.
    while s.history().map_or(0, |h| h.undo_len()) > steps {
        run(&mut s, "edit.undo", json!({}));
    }
    assert_eq!(look(&mut s, target), start, "back to the start");
    assert!(!themed(&mut s, target, "ShdwPattern"), "ShdwPattern 0 of its own again");
    assert_eq!(check_session(&s), Ok(()));
}

/// A setting a person gave the source by hand is a constant on the source, and so on the target: only the cells that read the theme are the call.
#[test]
fn a_cell_the_source_holds_as_a_constant_is_painted_as_one() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut s, "shape.shadow", json!({"ids": [source], "color": "#ff0000"}));
    run(&mut s, "shape.shadow", json!({"ids": [target], "on": false}));
    let l = look(&mut s, source);
    let cells: Vec<&str> = l["shadow_theme"]["cells"].as_array().unwrap().iter().filter_map(Value::as_str).collect();
    assert!(!cells.contains(&"ShdwForegnd") && cells.contains(&"ShdwPattern"), "{cells:?}");
    assert_eq!(l["shadow"]["color"], json!("#ff0000"));
    run(&mut s, "shape.shadow", paint_params(&l, target));
    assert!(themed(&mut s, target, "ShdwPattern") && themed(&mut s, target, "ShapeShdwBlur"));
    assert!(!themed(&mut s, target, "ShdwForegnd"), "{:?}", local(doc(&s), target, "ShdwForegnd"));
    let painted = look(&mut s, target);
    assert_eq!(painted["shadow"]["color"], json!("#ff0000"), "{painted}");
    assert_eq!(painted["shadow"], l["shadow"]);
    switch_effects(&mut s, 41);
    assert!(look(&mut s, target)["shadow"].is_null(), "the shadow follows the theme, its colour was only a setting of it");
}

/// A target that holds a shadow of its own as constants takes the link over them.
#[test]
fn a_target_with_a_shadow_of_constants_follows_the_theme_after_the_paint() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut s, "shape.shadow", json!({"ids": [target], "preset": "top_left", "blur": 9, "color": "#00ff00"}));
    let l = look(&mut s, source);
    run(&mut s, "shape.shadow", paint_params(&l, target));
    assert_eq!(look(&mut s, target)["shadow"], l["shadow"]);
    switch_effects(&mut s, 41);
    assert!(look(&mut s, target)["shadow"].is_null());
}

/// `theme` is checked in words: only the cells of the shadow and the numbers the theme reads, whole, and not with a shadow turned off.
#[test]
fn the_theme_parameter_is_refused_in_words_when_it_names_other_cells_or_odd_numbers() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    let good = look(&mut s, source)["shadow_theme"].clone();
    let before = doc(&s).clone();
    let mut refuse = |theme: Value, extra: Value, words: &str| {
        let mut p = json!({"ids": [target], "theme": theme});
        for (k, v) in extra.as_object().cloned().unwrap_or_default() {
            p[k] = v;
        }
        let e = s.execute("shape.shadow", &p).expect_err(words);
        let msg = crate::bad_params_msg(&e).to_owned();
        assert!(msg.contains(words), "{msg}");
    };
    refuse(json!({"cells": ["FillForegnd"], "quick": {}}), json!({}), "FillForegnd");
    refuse(json!({"cells": ["ShdwPattern"], "quick": {"LineWeight": 1}}), json!({}), "LineWeight");
    refuse(json!({"cells": ["ShdwPattern"], "quick": {"QuickStyleEffectsMatrix": 1.5}}), json!({}), "QuickStyleEffectsMatrix");
    refuse(json!({"cells": ["ShdwPattern"], "quick": {"QuickStyleEffectsMatrix": -1}}), json!({}), "QuickStyleEffectsMatrix");
    refuse(json!({"cells": "ShdwPattern"}), json!({}), "cells");
    refuse(json!("yes"), json!({}), "theme");
    refuse(good, json!({"on": false}), "on");
    assert_eq!(*doc(&s), before, "a refusal changes nothing");
}

/// `theme` alone turns the shadow on, as any shadow setting does, and the target reads the numbers it was given.
#[test]
fn the_theme_alone_turns_a_shadow_on_and_the_numbers_are_the_targets_own() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut s, "shape.shadow", json!({"ids": [target], "on": false}));
    let link = look(&mut s, source)["shadow_theme"].clone();
    run(&mut s, "shape.shadow", json!({"ids": [target], "theme": link}));
    assert!(themed(&mut s, target, "ShdwPattern"));
    assert_eq!(look(&mut s, target)["shadow"], look(&mut s, source)["shadow"]);
    assert_eq!(check_session(&s), Ok(()));
}

/// How many pixels of the strip just right of the shape's box, where only its shadow can fall, are not the page's white.
fn shadow_pixels(s: &Session, id: u32) -> usize {
    let picture = render(s);
    let f = diacraft_engine::draw::shape_frame(doc(s), 1, id).unwrap();
    let mut n = 0;
    let mut y = f.y + 0.02;
    while y < f.y + f.height - 0.2 {
        let mut x = f.x + f.width + 0.02;
        while x < f.x + f.width + 0.10 {
            n += usize::from(px(&picture, x, y) != [255, 255, 255, 255]);
            x += 0.01;
        }
        y += 0.01;
    }
    n
}

/// The picture: the target draws the shadow the source draws, and neither draws one once the theme's entry holds none.
#[test]
fn the_painted_shadow_is_drawn_as_the_sources_is_and_goes_with_the_theme() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut s, "shape.shadow", json!({"ids": [target], "on": false}));
    assert_eq!(shadow_pixels(&s, target), 0, "the target draws none to start with");
    let drawn = shadow_pixels(&s, source);
    assert!(drawn > 50, "the source's shadow falls right of its box: {drawn}");
    let l = look(&mut s, source);
    run(&mut s, "shape.shadow", paint_params(&l, target));
    assert_eq!(shadow_pixels(&s, target), drawn, "the same shadow, pixel for pixel in the strip");
    switch_effects(&mut s, 41);
    assert_eq!((shadow_pixels(&s, source), shadow_pixels(&s, target)), (0, 0), "the theme holds no shadow now");
}

/// A shadow that is on has only what is given written: its kind stays, be it simple, oblique or inner.
#[test]
fn a_new_transparency_keeps_the_kind_of_the_shadow() {
    let mut kinds = Vec::new();
    for kind in ["1", "2", "3"] {
        let mut s = blank_session();
        let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
        run(&mut s, "shape.shadow", json!({"ids": [id], "preset": "bottom_right"}));
        run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "ShapeShdwType", "formula": kind}));
        run(&mut s, "shape.shadow", json!({"ids": [id], "transparency": 20.0}));
        kinds.push(look(&mut s, id)["shadow"]["kind"].clone());
    }
    assert_eq!(kinds, [json!(1), json!(2), json!(3)], "the kinds of three shadows after a new transparency");
}

/// The shape's own cell `name` is the constant 1.
fn own_one(s: &Session, id: u32, name: &str) -> bool {
    own_number(s, id, name) == Some(1.0)
}

/// The number of the shape's own cell `name` when it is a constant.
fn own_number(s: &Session, id: u32, name: &str) -> Option<f64> {
    local(doc(s), id, name).filter(|cell| cell.formula.text().is_none()).map(|cell| number(&cell))
}

/// A rectangle with the preset's shadow and the kind `kind` (a formula) as its own.
fn shadowed(s: &mut Session, x: f64, kind: &str) -> u32 {
    let id = drop_shape(s, "rectangle", x, 4.0);
    run(s, "shape.shadow", json!({"ids": [id], "preset": "bottom_right"}));
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "ShapeShdwType", "formula": kind}));
    id
}

/// `on` true keeps a simple, an oblique and an inner shadow as they are. One that was taken away comes back as the starting one, which is simple.
#[test]
fn a_shadow_said_to_be_on_keeps_its_kind() {
    let mut kinds = Vec::new();
    for kind in ["1", "2", "3"] {
        let mut s = blank_session();
        let id = shadowed(&mut s, 3.0, kind);
        run(&mut s, "shape.shadow", json!({"ids": [id], "on": true}));
        kinds.push((look(&mut s, id)["shadow"]["kind"].clone(), own_number(&s, id, "ShapeShdwType")));
        run(&mut s, "shape.shadow", json!({"ids": [id], "on": false}));
        run(&mut s, "shape.shadow", json!({"ids": [id], "on": true}));
        assert_eq!(look(&mut s, id)["shadow"]["kind"], json!(1), "taken away and on again, from {kind}");
    }
    let want = [(json!(1), Some(1.0)), (json!(2), Some(2.0)), (json!(3), Some(3.0))];
    assert_eq!(kinds, want, "the kinds after on true");
}

/// A shape with no shadow, one with the page's and one whose kind is no kind get the shape's own simple shadow.
#[test]
fn a_shadow_said_to_be_on_is_simple_where_the_shape_holds_no_other_kind() {
    let mut s = blank_session();
    let plain = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    run(&mut s, "shape.shadow", json!({"ids": [plain], "on": true}));
    assert_eq!(own_number(&s, plain, "ShapeShdwType"), Some(1.0), "no shadow before");
    for kind in ["0", "-3", "99", "1/0"] {
        let mut s = blank_session();
        let id = shadowed(&mut s, 3.0, kind);
        run(&mut s, "shape.shadow", json!({"ids": [id], "on": true}));
        assert_eq!(own_number(&s, id, "ShapeShdwType"), Some(1.0), "a kind of {kind}");
    }
}

/// The Format Painter's call, between two shapes with inner shadows, leaves the second one an inner shadow.
#[test]
fn the_painted_shadow_of_an_inner_shadow_stays_inner() {
    let mut s = blank_session();
    let source = shadowed(&mut s, 3.0, "3");
    let target = shadowed(&mut s, 8.0, "3");
    run(&mut s, "shape.shadow", json!({"ids": [source], "transparency": 25.0, "distance": 9.0}));
    let l = look(&mut s, source);
    let shadow = &l["shadow"];
    let painted = json!({
        "ids": [target], "on": true,
        "color": shadow["color"], "transparency": shadow["transparency"], "size": shadow["size"], "blur": shadow["blur"],
        "angle": shadow["angle"], "distance": shadow["distance"],
    });
    run(&mut s, "shape.shadow", painted);
    assert_eq!(look(&mut s, target)["shadow"], l["shadow"]);
    assert_eq!(own_number(&s, target, "ShapeShdwType"), Some(3.0));
}

/// The kind a shape shows counts, wherever it comes from: here its style.
#[test]
fn a_shadow_said_to_be_on_keeps_the_kind_that_a_style_gives() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    s.edit("test: the styles' shadow is inner", |d: &mut Document| {
        for style in d.styles.iter().map(|style| style.id).collect::<Vec<_>>() {
            for (name, value) in [("ShdwPattern", "1"), ("ShapeShdwType", "3")] {
                let cell = CellEdit::Cell(Cell::constant(diacraft_doc::Value::from_text(value)));
                d.write_cell(&diacraft_doc::SheetRef::Style(style), &CellAddr::direct(name), cell, WriteOrigin::Drawing).unwrap();
            }
        }
        Ok(())
    })
    .unwrap();
    assert_eq!(own_number(&s, id, "ShapeShdwType"), None, "the style's, not the shape's");
    run(&mut s, "shape.shadow", json!({"ids": [id], "on": true}));
    assert_eq!(own_number(&s, id, "ShapeShdwType"), Some(3.0));
    assert_eq!(look(&mut s, id)["shadow"]["kind"], json!(3));
}

/// The kind a shape shows counts: a theme's skewed shadow is oblique, and it is the shape's own once `on` true is said.
#[test]
fn a_shadow_said_to_be_on_keeps_the_oblique_kind_of_its_theme() {
    let (mut s, source, _) = made();
    let colour = srgb_clr("203040", &[("alpha", 60_000)]);
    let skewed = effect(Some((38_100, 114_300, 2_700_000, colour.as_str()))).replace("rotWithShape=", "sy=\"50000\" rotWithShape=");
    let oblique = ThemeXml { scheme: 42, effects: vec![skewed; 6], ..ThemeXml::default() }.part();
    s.edit("test: a theme with an oblique shadow", |d: &mut Document| {
        d.themes.push(oblique.clone());
        set_page(d, "EffectSchemeIndex", "42")
    })
    .unwrap();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    assert_eq!(look(&mut s, source)["shadow"]["kind"], json!(2), "the theme's");
    run(&mut s, "shape.shadow", json!({"ids": [source], "on": true}));
    assert_eq!(own_number(&s, source, "ShapeShdwType"), Some(2.0));
}

/// `on` true, said in the call, makes the two cells that say there is a shadow the shape's own, so that a theme with no shadow does not take it away.
#[test]
fn a_shadow_said_to_be_on_is_the_shapes_own_and_stays_under_a_theme_with_none() {
    let (mut s, source, _) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    assert!(!own_one(&s, source, "ShdwPattern"), "the theme's");
    assert_eq!(run(&mut s, "shape.shadow", json!({"ids": [source], "on": true}))["formatted"], 1);
    assert!(own_one(&s, source, "ShdwPattern") && own_one(&s, source, "ShapeShdwType"));
    assert_eq!(run(&mut s, "shape.shadow", json!({"ids": [source], "on": true}))["formatted"], 0, "the same call again is no step");
    switch_effects(&mut s, 41);
    assert!(look(&mut s, source)["shadow"].is_object(), "the shadow stays: {}", look(&mut s, source));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_colour_or_a_preset_alone_leaves_the_shadow_with_the_theme() {
    for params in [json!({"color": "#ff0000"}), json!({"preset": "bottom"})] {
        let (mut s, source, _) = made();
        run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
        let mut call = params.clone();
        call["ids"] = json!([source]);
        run(&mut s, "shape.shadow", call);
        assert!(!own_one(&s, source, "ShdwPattern"), "{params}: {:?}", local(doc(&s), source, "ShdwPattern"));
        switch_effects(&mut s, 41);
        assert!(look(&mut s, source)["shadow"].is_null(), "{params}: the shadow goes with the theme");
    }
}

#[test]
fn a_cell_the_theme_link_names_stays_the_call_though_on_is_said() {
    let (mut s, source, target) = made();
    run(&mut s, "shape.quick_style", json!({"ids": [source], "row": 1, "column": 1}));
    run(&mut s, "shape.shadow", json!({"ids": [target], "on": false}));
    let l = look(&mut s, source);
    run(&mut s, "shape.shadow", paint_params(&l, target));
    for name in ["ShdwPattern", "ShapeShdwType"] {
        assert!(themed(&mut s, target, name), "{name}: {:?}", local(doc(&s), target, name));
    }
}
