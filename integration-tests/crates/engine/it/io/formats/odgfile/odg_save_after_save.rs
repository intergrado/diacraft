//! **What a save keeps after another save**: an undo or a turn brings back, or measures anew, what the last file does not hold. Each save is made into the file or as a new one, and the file made is opened again.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::io::formats::odgfile::odg_theme_look::{of_another_vsdx, save_as, save_into, shapes, shown, with_the_look};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of};

/// The look `look` without what says that an effect or a shadow follows the theme (`effects_theme`, `shadow_theme`).
fn visible(mut look: Value) -> Value {
    for shape in look.as_array_mut().unwrap() {
        shape.as_object_mut().unwrap().retain(|name, _| !name.ends_with("_theme"));
    }
    look
}

/// Runs `command` and saves, into the file `0.odg` or as the new file of the number `at`, asserts that nothing is lost and that the file shows what the drawing does, and gives the session that opened it.
fn step(s: &mut Session, dir: &Dir, (command, params): (&str, Value), (at, as_new): (usize, bool), what: &str) -> Session {
    run(s, command, params);
    let name = if as_new { format!("{at}.odg") } else { "0.odg".to_owned() };
    if as_new {
        save_as(s, dir, &name);
    } else {
        save_into(s, &format!("{what}: {command}"));
    }
    let mut back = opened(&dir.path(&name));
    assert_eq!(visible(shown(&mut back)), visible(shown(s)), "{what}: {command}");
    back
}

/// **The places of a group in a group that is turned keep their formulas**: the parts of an organization chart's position stand by formulas of its size. A read measures a member of an upright group from the box of
/// its members and one of a turned group from the group's frame, so a turn or a flip of the group around it measures the members again. (The formulas were lost, or the save was refused.)
#[test]
fn the_places_in_a_group_of_a_turned_group_keep_their_formulas() {
    let turn = |by: f64| ("shape.rotate", json!({ "page": 1, "ids": [23], "by": by }));
    let flip = || ("shape.flip", json!({ "page": 1, "ids": [23], "axis": "horizontal" }));
    for (themed_too, as_new) in [(true, true), (true, false), (false, true)] {
        for steps in [vec![turn(30.0), turn(-30.0)], vec![turn(-90.0)], vec![flip(), flip()], vec![turn(30.0), flip()]] {
            let what = format!("themed: {themed_too}, each save a new file: {as_new}, {steps:?}");
            let dir = Dir::new();
            let mut s = Session::isolated();
            run(&mut s, "file.new", json!({ "template": "organization_chart", "units": "us" }));
            for (master, x, y) in [
                ("assistant", 1.18, 8.52),
                ("dotted-line-report", 2.8, 6.34),
                ("manager", 6.71, 3.5),
                ("vacancy", 3.27, 7.45),
                ("executive", 1.13, 8.61),
            ] {
                run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "orgchart", "master": master, "x": x, "y": y }));
            }
            if !themed_too {
                run(&mut s, "theme.apply", json!({ "theme": "none" }));
            }
            run(&mut s, "file.save_as", json!({ "path": dir.path("0.odg") }));
            let mut s = opened(&dir.path("0.odg"));
            let formulas = |s: &Session| {
                let of = |cell: &str| {
                    shapes(s.document().unwrap())
                        .iter()
                        .filter_map(|shape| shape.sheet.cell(cell)?.formula.text().map(str::to_owned))
                        .collect::<Vec<_>>()
                };
                (of("PinX"), of("PinY"))
            };
            assert_eq!(run(&mut s, "shape.group", json!({ "page": 1, "ids": [5, 10] }))["id"], 23, "{what}");
            let was = formulas(&s);
            assert!(was.0.iter().any(|formula| formula.contains("Width")), "{what}: a place by a formula");
            for (at, edit) in steps.into_iter().enumerate() {
                let mut back = step(&mut s, &dir, edit, (at + 1, as_new), &what);
                assert_eq!(formulas(&back), was, "{what}");
                assert_eq!(shown(&mut back), shown(&mut s), "{what}: the shapes follow the theme");
            }
        }
    }
}

/// A new drawing with a shape that shows no words, through a `.vsdx` file in which the shape's master follows the theme by a style of its own (`Normal`, based on `Theme`) and holds `cells`.
pub(super) fn normal_shape(dir: &Dir, cells: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": "us" }));
    run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": 2.0, "y": 9.0 }));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 0 }));
    run(&mut s, "file.save_as", json!({ "path": dir.path("made.vsdx") }));
    let made = dir.read("made.vsdx");
    let archive = diacraft_container::zip::Archive::read(&made, &diacraft_container::Limits::default()).unwrap();
    let named = |end: &str| archive.entries().iter().map(|entry| &*entry.name).find(|name| name.ends_with(end)).unwrap().to_owned();
    let (document, master) = (named("/document.xml"), named("/masters/master1.xml"));
    let changed = |bytes: &[u8], part: &str, from: &str, to: &str| {
        let text = entry_text(bytes, part);
        assert!(text.contains(from), "{from} in {text}");
        with_entry(bytes, part, text.replacen(from, to, 1).as_bytes())
    };
    let normal = "<StyleSheet ID=\"3\" Name=\"Normal\" NameU=\"Normal\" LineStyle=\"1\" FillStyle=\"1\" TextStyle=\"1\"/></StyleSheets>";
    let made = changed(&made, &document, "</StyleSheets>", normal);
    let of_normal = format!("LineStyle=\"3\" FillStyle=\"3\" TextStyle=\"3\">{cells}");
    dir.write("normal.vsdx", &changed(&made, &master, "LineStyle=\"1\" FillStyle=\"1\" TextStyle=\"1\">", &of_normal));
    opened(&dir.path("normal.vsdx"))
}

/// **A quick style that is undone after a save is saved again**, a plain one (row 1) and one with a gradient (rows 3 and 4), under a master that turns the gradient off and one that says nothing of it: the shape then
/// holds the switch no more, and the data says so beside the plain fill. (The save was refused, and each one after it.) **So is another theme on a shape that shows no words**: the look of the words typed there later
/// rides in the data. The file shows the look of such a shape, which follows no later theme in it: its style is not the theme's own.
#[test]
fn a_quick_style_is_undone_and_a_theme_changed_on_a_shape_of_a_style_based_on_the_theme() {
    for cells in ["<Cell N=\"FillGradientEnabled\" V=\"0\"/>", ""] {
        for (row, as_new) in [(1, false), (1, true), (3, true), (4, false), (4, true)] {
            let what = format!("row {row}, each save a new file: {as_new}, the master holds {cells:?}");
            let dir = Dir::new();
            let mut s = normal_shape(&dir, cells);
            let was = shown(&mut s);
            run(&mut s, "shape.quick_style", json!({ "page": 1, "ids": [1], "row": row, "column": 5 }));
            assert_ne!(shown(&mut s)[0]["fill"], was[0]["fill"], "{what}: the quick style gives a color");
            assert_eq!(shown(&mut s)[0]["gradient"].is_null(), row == 1, "{what}");
            save_as(&mut s, &dir, "0.odg");
            let switch = |s: &Session| shapes(s.document().unwrap())[0].sheet.cell("FillGradientEnabled").cloned();
            let edits = [
                ("edit.undo", json!({})),
                ("shape.shadow", json!({ "page": 1, "ids": [1], "preset": "bottom_right" })),
                ("shape.shadow", json!({ "page": 1, "ids": [1], "on": false })),
                ("theme.apply", json!({ "theme": "cinderglow", "variant": 2 })),
            ];
            for (at, edit) in edits.into_iter().enumerate() {
                let back = step(&mut s, &dir, edit, (at + 1, as_new), &what);
                // (Under a master that says nothing the file gives the shape the look as its own, the switch among it, as every save of such a shape does.)
                if !cells.is_empty() {
                    assert_eq!(switch(&back), switch(&s), "{what}: the switch is the master's");
                }
                if at == 0 {
                    assert_eq!(shown(&mut s), was, "{what}: the undo gives the look back");
                }
            }
            let said = run(&mut s, "file.save", json!({}));
            with_the_look(&said);
        }
    }
}

/// **A text that an undo brings back after its edit was saved is saved again, with what no markup says**: a tab stop marker and cells of its rows, which the file of the edit has not. (The save was refused, and so was
/// each one after it.) Another program shows the words plain, for the markup says nothing of a transparency that is no share of 0 to 1; DiaCraft reads the cell back with the same value.
#[test]
fn a_text_that_an_undo_brings_back_keeps_what_no_markup_says() {
    const ROWS: &str =
        "<Section N=\"Character\"><Row IX=\"0\"><Cell N=\"Style\" V=\"1\"/></Row><Row IX=\"1\"><Cell N=\"ColorTrans\" V=\"1.5\"/></Row></Section>";
    let text = format!("{ROWS}<Text><cp IX=\"0\"/><tp IX=\"0\"/>He<cp IX=\"1\"/>llo</Text>");
    for (themed_too, as_new) in [(false, false), (false, true), (true, false), (true, true)] {
        let what = format!("themed: {themed_too}, each save a new file: {as_new}");
        let dir = Dir::new();
        let mut made = of_another_vsdx(&dir, &[("<Text>Hello</Text>", &text)]);
        if themed_too {
            run(&mut made, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
        }
        save_as(&mut made, &dir, "0.odg");
        let mut s = opened(&dir.path("0.odg"));
        let held = |s: &Session| {
            let shape = shapes(s.document().unwrap())[0].clone();
            let marker = shape.text.as_ref().unwrap().parts.iter().any(|part| matches!(part, diacraft_doc::TextPart::Tp(_)));
            let rows = shape.sheet.sections.iter().flat_map(|section| section.rows.iter().cloned().collect::<Vec<_>>());
            let transparent: Vec<_> = rows.filter_map(|row| row.cells.get("ColorTrans").cloned()).collect();
            (marker, transparent, shape.text.as_ref().unwrap().parts.clone())
        };
        let was = held(&s);
        assert!(was.0 && was.1.len() == 1, "{what}: the file has them");
        assert_eq!(was.1[0].value.as_ref().and_then(diacraft_doc::Value::number), Some(1.5), "{what}");
        for (at, (command, params)) in [
            ("shape.set_text", json!({ "page": 1, "id": 1, "text": "Bye" })),
            ("edit.undo", json!({})),
            ("shape.format", json!({ "ids": [1], "line": "#ff0000" })),
        ]
        .into_iter()
        .enumerate()
        {
            run(&mut s, command, params);
            let name = if as_new { format!("{}.odg", at + 1) } else { "0.odg".to_owned() };
            if as_new {
                drop(save_as(&mut s, &dir, &name))
            } else {
                save_into(&mut s, &format!("{what}: {command}"))
            }
            let mut back = opened(&dir.path(&name));
            assert_eq!(shown(&mut back), shown(&mut s), "{what}: {command}");
            assert_eq!(held(&back), held(&s), "{what}: {command}");
            assert!(!content_of(&dir.read(&name)).contains("loext:opacity"), "{what}: {command}: the markup says nothing of a transparency");
        }
        assert_eq!(held(&s), was, "{what}: the undo brings them back");
    }
}

/// **The size of a line end keeps its formula when a theme takes the end away, and when an undo brings it back**: the size is in DiaCraft's data, and is judged by the end that the save writes. (The save after the
/// theme was refused.) The arrow is the theme's word and the size a formula of its own.
#[test]
fn the_size_of_an_arrow_keeps_its_formula_under_a_theme_with_no_arrow() {
    for as_new in [false, true] {
        let what = format!("each save a new file: {as_new}");
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "arrows", "master": "Line Arrow", "x": 3.0, "y": 6.0 }));
        for (cell, formula) in [("EndArrow", "THEMEVAL()"), ("EndArrowSize", "1+2")] {
            run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": cell, "formula": formula }));
        }
        save_as(&mut s, &dir, "0.odg");
        let mut s = opened(&dir.path("0.odg"));
        let arrow = |s: &mut Session| shown(s)[0]["end_arrow"].clone();
        assert_eq!(arrow(&mut s), 4, "{what}: an arrow is drawn");
        let edits = [
            ("theme.apply", json!({ "theme": "fernwood", "variant": 3 }), 0),
            ("edit.undo", json!({}), 4),
            ("theme.apply", json!({ "theme": "fernwood", "variant": 3 }), 0),
            ("shape.format", json!({ "ids": [1], "end_arrow": 4 }), 4),
        ];
        for (at, (command, params, drawn)) in edits.into_iter().enumerate() {
            let back = step(&mut s, &dir, (command, params), (at + 1, as_new), &what);
            assert_eq!(arrow(&mut s), drawn, "{what}: {command}");
            let size = shapes(back.document().unwrap())[0].sheet.cell("EndArrowSize").and_then(|cell| cell.formula.text().map(str::to_owned));
            assert_eq!(size.as_deref(), Some("1+2"), "{what}: {command}: the size keeps its formula");
        }
    }
}

/// **The pattern of a fill keeps its formula when a color takes a theme's gradient off, and when an undo brings it back**: the pattern is in DiaCraft's data, and is judged by the kind of fill that the save writes. (The
/// save of the color was refused for a pattern of 5, and the save of the undo left DiaCraft's data as it was for one of 1.)
#[test]
fn the_pattern_of_a_fill_keeps_its_formula_when_a_color_takes_the_gradient_off() {
    for (formula, as_new) in [("IF(1,1,1)", false), ("IF(1,1,1)", true), ("IF(1,5,5)", false), ("IF(1,5,5)", true)] {
        let what = format!("{formula}, each save a new file: {as_new}");
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "arrows", "master": "Line Arrow", "x": 3.0, "y": 6.0 }));
        run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
        run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "FillPattern", "formula": formula }));
        save_as(&mut s, &dir, "0.odg");
        let mut s = opened(&dir.path("0.odg"));
        for (at, edit) in [("shape.format", json!({ "ids": [1], "fill": "#ff0000" })), ("edit.undo", json!({}))].into_iter().enumerate() {
            let command = edit.0;
            let back = step(&mut s, &dir, edit, (at + 1, as_new), &what);
            let pattern = shapes(back.document().unwrap())[0].sheet.cell("FillPattern").and_then(|cell| cell.formula.text().map(str::to_owned));
            assert_eq!(pattern.as_deref(), Some(formula), "{what}: {command}: the pattern keeps its formula");
        }
    }
}

/// **A margin keeps its formula when another margin is set**, and when an undo takes that one back: the four are written together, and the formula is in DiaCraft's data. (The save was refused.)
#[test]
fn a_margin_keeps_its_formula_when_another_one_is_set() {
    for (themed_too, as_new) in [(false, false), (false, true), (true, false), (true, true)] {
        let what = format!("themed: {themed_too}, each save a new file: {as_new}");
        let dir = Dir::new();
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({ "units": "us" }));
        run(&mut s, "shape.drop", json!({ "page": 1, "stencil": "flowchart", "master": "process", "x": 3.0, "y": 6.0 }));
        if themed_too {
            run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 1 }));
        }
        for (cell, formula) in [("LeftMargin", "0.1 in+0.1 in"), ("TopMargin", "IF(1,0.15 in,0)")] {
            run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": 1, "cell": cell, "formula": formula }));
        }
        save_as(&mut s, &dir, "0.odg");
        let mut s = opened(&dir.path("0.odg"));
        let formulas = |s: &Session| {
            let shape = shapes(s.document().unwrap())[0].clone();
            ["LeftMargin", "TopMargin"].map(|name| shape.sheet.cell(name).and_then(|cell| cell.formula.text().map(str::to_owned)))
        };
        let was = formulas(&s);
        assert!(was.iter().all(Option::is_some), "{what}: {was:?}");
        let edits = [
            ("sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "RightMargin", "formula": "0.3 in" })),
            ("edit.undo", json!({})),
            ("sheet.set_cell", json!({ "page": 1, "id": 1, "cell": "BottomMargin", "formula": "0.3 in" })),
        ];
        for (at, edit) in edits.into_iter().enumerate() {
            let back = step(&mut s, &dir, edit, (at + 1, as_new), &what);
            assert_eq!(formulas(&back), was, "{what}: step {at}");
        }
    }
}
