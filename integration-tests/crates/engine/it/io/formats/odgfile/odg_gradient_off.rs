//! A gradient that a shape turns off stays off through a save as `.odg` and a new open, where the gradient comes from a Quick Style or from a style of
//! another program's drawing: the fill shows what it showed before the save, and another program sees it too.

use diacraft_engine::Session;
use diacraft_testkit_base::parts::Part;
use serde_json::{Value, json};

use super::odg_theme_look::with_the_look;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, P1, open_bytes_in, rect_on, without_ours};

/// The fill of shape `id` on the page `page`, as `shape.formatting` says it.
fn fill_of(s: &mut Session, id: u64, page: u64) -> Value {
    let shape = run(s, "shape.formatting", json!({ "ids": [id], "page": page }))["shapes"][0].clone();
    json!({ "fill": shape["fill"], "fill_pattern": shape["fill_pattern"], "gradient": shape["gradient"] })
}

fn first_page(s: &Session) -> u64 {
    u64::from(s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id)
}

fn reopened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    s
}

/// Whether a program that reads the markup of the file `name` alone, without DiaCraft's own parts, shows a gradient on shape `id`.
fn another_program_shows_a_gradient(dir: &Dir, name: &str, id: u64) -> bool {
    let mut plain = open_bytes_in(dir, "plain.odg", &without_ours(&dir.read(name)));
    let page = first_page(&plain);
    !fill_of(&mut plain, id, page)["gradient"].is_null()
}

/// The three ways a person takes a gradient off a shape.
fn ways_off() -> [(&'static str, &'static str, Value); 3] {
    [
        ("gradient off", "shape.gradient", json!({ "on": false })),
        ("pattern 2", "shape.format", json!({ "fill_pattern": 2 })),
        ("pattern 24", "shape.format", json!({ "fill_pattern": 24 })),
    ]
}

fn with_ids(mut params: Value, id: u64, page: u64) -> Value {
    params["ids"] = json!([id]);
    params["page"] = json!(page);
    params
}

#[test]
fn a_gradient_taken_off_a_shape_with_a_gradient_quick_style_stays_off_in_an_odg_made_of_the_drawing() {
    for (way, command, params) in ways_off() {
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let page = first_page(&s);
        run(&mut s, "theme.apply", json!({ "theme": "inkstone", "page": page }));
        let id = run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 3.0, "y": 6.0 }))["id"].as_u64().unwrap();
        run(&mut s, "shape.quick_style", json!({ "ids": [id], "page": page, "row": 3, "column": 3 }));
        assert!(!fill_of(&mut s, id, page)["gradient"].is_null(), "{way}: the Quick Style gives a gradient");
        run(&mut s, command, with_ids(params.clone(), id, page));
        let before = fill_of(&mut s, id, page);
        assert!(before["gradient"].is_null(), "{way}: {before}");
        let path = dir.path("a.odg");
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = reopened(&path);
        let at = first_page(&back);
        assert_eq!(fill_of(&mut back, id, at), before, "{way}");
        assert!(!another_program_shows_a_gradient(&dir, "a.odg", id), "{way}");
    }
}

/// A rectangle that follows a style with a gradient, and one over that style that says it is filled solid.
fn over_a_gradient_style() -> Drawing {
    let mut drawing = Drawing::new().page(&format!(
        "{}{}",
        rect_on("follows", "Follows", (1.0, 1.0, 3.0, 2.0), ""),
        rect_on("solid", "Solid", (6.0, 1.0, 3.0, 2.0), "")
    ));
    drawing.common = concat!(
        r##"<draw:gradient draw:name="G1" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:angle="0"/>"##,
        r##"<style:style style:name="Std" style:family="graphic"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="G1" draw:stroke="solid" svg:stroke-width="0.05cm"/></style:style>"##,
    )
    .to_owned();
    drawing.auto = format!(
        "{}{}{P1}",
        r#"<style:style style:name="follows" style:family="graphic" style:parent-style-name="Std"><style:graphic-properties svg:stroke-width="0.1cm"/></style:style>"#,
        r##"<style:style style:name="solid" style:family="graphic" style:parent-style-name="Std"><style:graphic-properties draw:fill="solid" draw:fill-color="#00ff00"/></style:style>"##
    );
    drawing
}

fn shape_id(s: &Session, name: &str) -> u64 {
    u64::from(crate::support::odg_build::id_of(s.document().unwrap(), 0, name))
}

#[test]
fn a_gradient_taken_off_a_shape_of_an_opened_drawing_stays_off_after_the_save() {
    for (way, command, params) in ways_off() {
        for name in ["Follows", "Solid"] {
            let dir = Dir::new();
            let mut s = open_bytes_in(&dir, "a.odg", &over_a_gradient_style().bytes());
            let (id, page) = (shape_id(&s, name), first_page(&s));
            run(&mut s, command, with_ids(params.clone(), id, page));
            let before = fill_of(&mut s, id, page);
            assert!(before["gradient"].is_null(), "{way}, {name}: {before}");
            run(&mut s, "file.save", json!({}));
            let mut back = reopened(&dir.path("a.odg"));
            let at = first_page(&back);
            assert_eq!(fill_of(&mut back, id, at), before, "{way}, {name}");
            assert!(!another_program_shows_a_gradient(&dir, "a.odg", id), "{way}, {name}");
        }
    }
}

#[test]
fn an_undo_after_a_save_brings_the_gradient_of_the_style_back_into_the_file() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", &over_a_gradient_style().bytes());
    let (id, page) = (shape_id(&s, "Follows"), first_page(&s));
    let first = fill_of(&mut s, id, page);
    assert!(!first["gradient"].is_null(), "the style gives a gradient: {first}");
    run(&mut s, "shape.gradient", json!({ "ids": [id], "page": page, "on": false }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(fill_of(&mut s, id, page), first);
    run(&mut s, "file.save", json!({}));
    let mut back = reopened(&dir.path("a.odg"));
    let at = first_page(&back);
    assert_eq!(fill_of(&mut back, id, at), first);
    assert!(another_program_shows_a_gradient(&dir, "a.odg", id));
}

/// The ways a person changes the fill of a shape, and a theme with a gradient and one without.
fn fill_edits() -> Vec<(&'static str, &'static str, Value)> {
    let stops = json!([{ "position": 0, "color": "#ff0000" }, { "position": 1, "color": "#00ff00" }]);
    let cell = |cell: &str, formula: &str| json!({ "id": 1, "cell": cell, "formula": formula });
    vec![
        ("gradient off", "shape.gradient", json!({ "on": false })),
        ("gradient on", "shape.gradient", json!({ "on": true, "kind": "linear", "stops": stops })),
        ("no fill", "shape.format", json!({ "fill": "none" })),
        ("red", "shape.format", json!({ "fill": "#ff0000" })),
        ("pattern 1", "shape.format", json!({ "fill_pattern": 1 })),
        ("pattern 12", "shape.format", json!({ "fill_pattern": 12 })),
        ("the cell of pattern 0", "sheet.set_cell", cell("FillPattern", "0")),
        ("the cell of pattern 33", "sheet.set_cell", cell("FillPattern", "33")),
        ("the switch off", "sheet.set_cell", cell("FillGradientEnabled", "0")),
        ("the switch on", "sheet.set_cell", cell("FillGradientEnabled", "1")),
        ("a theme with a gradient", "theme.apply", json!({ "theme": "inkstone", "variant": 1 })),
        ("a theme with none", "theme.apply", json!({ "theme": "fernwood", "variant": 3 })),
    ]
}

/// **A shape that follows another program's style with a gradient takes any change of its fill, and after a save and a new open any other**: each save into the file is made with the look, and the file opened again
/// shows the fill.
fn a_fill_over_a_gradient_style_changes_twice(part: Part) {
    let mut misses = Vec::new();
    for (first, second) in part.of(fill_edits().into_iter().flat_map(|first| fill_edits().into_iter().map(move |second| (first.clone(), second)))) {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &over_a_gradient_style().bytes());
        let mut done = String::new();
        for (name, command, params) in [first, second] {
            let (id, page) = (shape_id(&s, "Follows"), first_page(&s));
            done = format!("{done}, {name}");
            let mut params = params;
            params["page"] = json!(page);
            match command {
                "theme.apply" => {}
                "sheet.set_cell" => params["id"] = json!(id),
                _ => params["ids"] = json!([id]),
            }
            run(&mut s, command, params);
            let shown = fill_of(&mut s, id, page);
            match s.execute("file.save", &json!({})) {
                Ok(said) => with_the_look(&said),
                Err(e) => {
                    misses.push(format!("{done}: {e}"));
                    break;
                }
            }
            s = reopened(&dir.path("a.odg"));
            let page = first_page(&s);
            let found = fill_of(&mut s, id, page);
            if found != shown {
                misses.push(format!("{done}: {found} for {shown}"));
                break;
            }
        }
    }
    assert!(misses.is_empty(), "{} misses:\n{}", misses.len(), misses.join("\n"));
}
diacraft_testkit_base::in_parts!(a_fill_over_a_gradient_style_changes_twice: part_1, part_2, part_3, part_4);
