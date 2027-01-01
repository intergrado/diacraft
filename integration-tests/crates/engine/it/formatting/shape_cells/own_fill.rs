//! **A fill that a person gives stays under a theme with gradients** (`docs/commands/format.md`): the color or the pattern is written with `FillGradientEnabled` 0, whether or not the shape shows a
//! gradient at that moment, since the style that a theme chosen later has it follow turns one on.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_render::View;
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::native_common::pinned;
use crate::{run, snapshot};

pub(crate) const SWITCH: &str = "FillGradientEnabled";

/// Gives a drawing a red shape. → its number.
type Give = fn(&mut Session) -> u32;

/// A theme whose second variant fills with gradients.
pub(crate) fn gradients() -> Value {
    json!({ "theme": "tidepool", "variant": 1 })
}

/// What shape `id` of page 1 holds itself in the cell `name`: its formula, if it has one, and its value.
pub(crate) fn own(d: &Document, id: u32, name: &str) -> Option<(Option<String>, String)> {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let cell = d.shape(&at).unwrap().sheet.cell(name)?;
    Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|value| value.text().to_owned()).unwrap_or_default()))
}

/// The plain 0 that turns a gradient off.
pub(crate) fn off() -> Option<(Option<String>, String)> {
    Some((None, "0".to_owned()))
}

/// How many points of page 1 are drawn in plain red.
pub(crate) fn red(d: &Document) -> usize {
    let view = View::fit_page(d, 1, 60.0).expect("the page has a size");
    let picture = crate::support::untimed::renderer().render(d, 1, &view);
    picture.rgba_premul.as_chunks::<4>().0.iter().filter(|point| **point == [255, 0, 0, 255]).count()
}

/// A rectangle of 2 by 1 in, drawn with a tool.
pub(crate) fn rectangle(s: &mut Session, x: f64) -> u32 {
    id_of(&run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[x, 1.0], [x + 2.0, 2.0]] })))
}

#[test]
fn a_color_given_before_a_theme_with_gradients_is_drawn_after_it() {
    let ways: [(&str, Give); 3] = [
        ("a drawn shape", |s| {
            let id = rectangle(s, 1.0);
            run(s, "shape.format", json!({ "ids": [id], "fill": "#FF0000" }));
            id
        }),
        ("a shape of a stencil", |s| {
            let id = drop_shape(s, "rectangle", 3.0, 3.0);
            run(s, "shape.format", json!({ "ids": [id], "fill": "#FF0000" }));
            id
        }),
        ("the format of the next shape", |s| {
            run(s, "document.next_format", json!({ "fill": "#FF0000" }));
            rectangle(s, 1.0)
        }),
    ];
    for (what, give) in ways {
        let mut s = pinned();
        let id = give(&mut s);
        assert_eq!(own(doc(&s), id, SWITCH), off(), "{what}");
        let before = red(doc(&s));
        assert!(before > 2_000, "{what}: {before} points");
        run(&mut s, "theme.apply", gradients());
        assert_eq!(own(doc(&s), id, SWITCH), off(), "{what}");
        let after = red(doc(&s));
        assert!(after * 10 > before * 9, "{what}: {after} of {before} points are red under the theme");
    }
}

#[test]
fn a_pattern_and_a_color_of_the_theme_are_given_with_the_switch_off_and_undone_with_it() {
    for format in [
        json!({ "fill": "#FF0000" }),
        json!({ "fill_pattern": 5 }),
        json!({ "fill": "#FF0000", "fill_pattern": 5 }),
        json!({ "fill": "theme:accent2" }),
    ] {
        let mut s = pinned();
        let id = rectangle(&mut s, 1.0);
        let before = snapshot(&s);
        let mut params = format.clone();
        params["ids"] = json!([id]);
        run(&mut s, "shape.format", params);
        assert_eq!(own(doc(&s), id, SWITCH), off(), "{format}");
        assert_eq!(own(doc(&s), id, "LineGradientEnabled"), None, "{format}: the line is left");
        run(&mut s, "edit.undo", json!({}));
        assert!(s.document().cloned() == before.document, "{format}: undone in one step");
    }
}

#[test]
fn a_style_with_a_fill_holds_the_switch_too() {
    let mut s = pinned();
    let id = rectangle(&mut s, 1.0);
    let style = id_of(&run(&mut s, "style.add", json!({ "name": "Own", "shape_format": { "fill": "#FF0000" } })));
    let cell = doc(&s).style(style).unwrap().sheet.cell(SWITCH).cloned().unwrap();
    assert_eq!(cell.value.unwrap().text(), "0");
    run(&mut s, "style.apply", json!({ "id": style, "ids": [id], "page": 1 }));
    run(&mut s, "theme.apply", gradients());
    assert!(red(doc(&s)) > 2_000);
}

#[test]
fn what_gives_no_fill_writes_what_it_wrote() {
    for format in [
        json!({ "fill": "none" }),
        json!({ "fill_transparency": 30 }),
        json!({ "line": "#FF0000", "weight": 2.0 }),
        json!({ "fill_background": "#00FF00" }),
    ] {
        let mut s = pinned();
        let id = rectangle(&mut s, 1.0);
        let mut params = format.clone();
        params["ids"] = json!([id]);
        run(&mut s, "shape.format", params);
        assert_eq!(own(doc(&s), id, SWITCH), None, "{format}");
    }
    // A gradient turns the switch on, and a color after it off. A Quick Style gives it to the theme.
    let mut s = pinned();
    let id = rectangle(&mut s, 1.0);
    let stops = json!([{ "position": 0, "color": "#00FF00" }, { "position": 1, "color": "#0000FF" }]);
    run(&mut s, "shape.gradient", json!({ "ids": [id], "stops": stops }));
    assert_eq!(own(doc(&s), id, SWITCH).unwrap().1, "1");
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#FF0000" }));
    assert_eq!(own(doc(&s), id, SWITCH), off());
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    run(&mut s, "shape.quick_style", json!({ "ids": [id], "page": 1, "row": 4, "column": 2 }));
    assert_eq!(own(doc(&s), id, SWITCH).unwrap().0.as_deref(), Some("THEMEVAL()"));
    // A color after it takes it back from the theme, under a variant that shows no gradient too.
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#FF0000" }));
    assert_eq!(own(doc(&s), id, SWITCH), off());
}

#[test]
fn a_switch_that_the_shape_holds_off_itself_stays_as_it_is_written() {
    for formula in ["GUARD(0)", "FALSE"] {
        let mut s = pinned();
        let id = rectangle(&mut s, 1.0);
        run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": id, "cell": SWITCH, "formula": formula }));
        let held = own(doc(&s), id, SWITCH);
        run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#FF0000" }));
        assert_eq!(own(doc(&s), id, SWITCH), held, "{formula}");
        assert_eq!(own(doc(&s), id, "FillForegnd").unwrap().1.to_ascii_lowercase(), "#ff0000", "{formula}");
    }
}

/// The sides of a cube are shades of its front: a color given to the cube is written on what holds it, and the shades say nothing of their own.
#[test]
fn the_shades_of_a_group_are_left_to_it() {
    let mut s = pinned();
    let cube = drop_shape(&mut s, "cube", 4.0, 4.0);
    let shades = |s: &Session| -> Vec<(u32, bool)> {
        let d = doc(s);
        let at = d.find_shape(Owner::Page(1), cube).unwrap();
        let members = d.shape(&at).unwrap().children.iter().filter(|member| !member.del);
        members.map(|member| (member.id, member.sheet.cell(SWITCH).is_some())).collect()
    };
    let before = shades(&s);
    run(&mut s, "shape.format", json!({ "ids": [cube], "fill": "#FF0000" }));
    let written: Vec<u32> = shades(&s).into_iter().filter(|(_, held)| *held).map(|(id, _)| id).collect();
    let d = doc(&s);
    for id in &written {
        assert!(own(d, *id, "FillForegnd").is_some_and(|(_, value)| value.eq_ignore_ascii_case("#ff0000")), "member {id} has the color itself");
    }
    assert!(written.len() < before.len(), "{written:?} of {before:?}");
}
