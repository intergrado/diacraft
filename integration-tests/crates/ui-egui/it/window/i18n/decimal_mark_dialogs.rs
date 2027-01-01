//! The decimal mark of the person's region (`docs/commands/window.md`) in the dialogs and on the File view: a walk through every dialog finds no point in a
//! number, what is typed with a comma is written as it is with a point, OK writes nothing that nobody typed, and the state that a program reads is the same in every region.

use std::path::PathBuf;

use diacraft_ui_egui::render_worker::bundled_drawer;
use diacraft_ui_egui::{DIALOGS, DiacraftApp};
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use super::audit::every_text;
use crate::edit::draw::lock_ghost::{drop_at, execute, select};
use crate::edit::text::editing::{drag_tile_to, edit_window, frame_of, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::help::help_map::open;
use crate::panes::panes::click_on;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, Window, fast_window_with, in_region, press, run_command};

const SIZE: [f32; 2] = [1280.0, 900.0];

/// The dialogs whose numbers are versions.
const OF_VERSIONS: [&str; 2] = ["licenses_window", "splash"];

/// The units that stand after a number.
const UNITS: [&str; 12] = ["in", "mm", "cm", "ft", "pt", "deg", "x", "\u{d7}", "%", "\u{b0}", "inches", "percent"];

/// The first number of `text` with `mark` between two digits that stands alone or before a unit: `Letter: 8.5 in x 11 in`, and no version (`BPMN 2.0`, `0.3.1`).
fn number_with(mark: char, text: &str) -> Option<String> {
    let is_of_a_number = |c: char| c.is_ascii_digit() || c == '.' || c == ',';
    let mut rest = text;
    while let Some(from) = rest.find(is_of_a_number) {
        let run: String = rest[from..].chars().take_while(|c| is_of_a_number(*c)).collect();
        let after = rest[from + run.len()..].trim_start();
        let word: String = after.chars().take_while(|c| c.is_alphabetic()).collect();
        let is_measured = after.is_empty() || UNITS.contains(&word.as_str()) || after.starts_with(['%', '\u{b0}', '\u{d7}']);
        let parts: Vec<&str> = run.split(mark).collect();
        if let [whole, decimals] = parts.as_slice()
            && [whole, decimals].iter().all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()))
            && is_measured
        {
            return Some(run);
        }
        rest = &rest[from + run.len()..];
    }
    None
}

/// The painted texts with a number that has `mark`.
fn numbers_with(mark: char, w: &Window) -> Vec<String> {
    every_text(w).into_iter().map(|(text, _)| text).filter(|text| number_with(mark, text).is_some()).collect()
}

/// Types `text` in the box `name`, in place of what it holds.
fn fill(w: &mut Window, name: &str, text: &str) {
    click_on(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
}

fn german() -> Window {
    in_region("de-DE", || edit_window(SIZE))
}

/// A window of a person in Germany with a rectangle 1.5 by 0.75 inches at (4, 5), selected.
fn german_with_a_rectangle() -> (Window, u32) {
    let mut w = german();
    let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
    execute(&mut w, "shape.size", json!({"ids": [id], "width": 1.5, "height": 0.75, "page": 1}));
    select(&mut w, &[id]);
    (w, id)
}

fn state(w: &Window, key: &str) -> Value {
    w.state().window_state()[key].clone()
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn number(value: &Value) -> f64 {
    value.as_f64().unwrap_or_else(|| panic!("{value} is no number"))
}

#[test]
fn the_look_for_a_number_knows_a_length_from_a_version() {
    for text in ["8.5", "Letter:  8.5 in x 11 in", "Width: 1.5 in", "33.3%", "22.5\u{b0}", "250.00 \u{d7} 140.00 mm"] {
        assert!(number_with('.', text).is_some(), "{text}");
        assert!(number_with(',', &text.replace('.', ",")).is_some(), "{text}");
    }
    for text in ["BPMN 2.0 Rule Set", "0.3.1", "Page-1", "3 ft. 6 in.", "28.11.2026", "Sheet.5", "ft. 12"] {
        assert_eq!(number_with('.', text), None, "{text}");
    }
}

/// Each dialog, on each of its tabs, as a person in Germany opens it: the boxes, the lists, the notes and all that is behind it.
#[test]
fn no_dialog_shows_a_point_in_a_number_where_the_person_writes_a_comma() {
    let (mut with_a_point, mut with_a_comma) = (Vec::new(), Vec::new());
    let mut looked_at = 0;
    for dialog in DIALOGS.iter().filter(|dialog| !OF_VERSIONS.contains(&dialog.id)) {
        let tabs: Vec<Option<&str>> = if dialog.tabs.is_empty() { vec![None] } else { dialog.tabs.iter().copied().map(Some).collect() };
        for tab in tabs {
            let Some(w) = in_region("de-DE", || open(dialog.id, tab)) else { continue };
            looked_at += 1;
            with_a_point.extend(numbers_with('.', &w).into_iter().map(|text| format!("{} {}: {text}", dialog.id, tab.unwrap_or_default())));
            if !numbers_with(',', &w).is_empty() {
                with_a_comma.push(dialog.id);
            }
        }
    }
    assert!(with_a_point.is_empty(), "write these with `regional` of `panes::measure`:\n{}", with_a_point.join("\n"));
    assert!(looked_at > 80, "the dialogs were opened: {looked_at}");
    with_a_comma.dedup();
    let expected = ["fit_curve", "offset", "page_setup", "relayout", "spacing"];
    assert!(expected.iter().all(|id| with_a_comma.contains(id)), "the numbers are there: {with_a_comma:?}");
}

/// The panes with a shape selected, and each section of the effects.
#[test]
fn no_pane_shows_a_point_in_a_number_where_the_person_writes_a_comma() {
    let (mut w, id) = german_with_a_rectangle();
    execute(&mut w, "shape.format", json!({"ids": [id], "page": 1, "weight": 0.75, "rounding": 0.25, "fill_transparency": 12.5}));
    let mut with_a_point = Vec::new();
    let mut look = |w: &Window, at: &str| with_a_point.extend(numbers_with('.', w).into_iter().map(|text| format!("{at}: {text}")));
    for pane in
        ["size_position", "format_shape", "pan_zoom", "drawing_explorer", "shape_data", "shape_data_sets", "comments", "accessibility", "issues"]
    {
        run_command(&mut w, "window.pane", json!({"pane": pane, "shown": true}));
        look(&w, pane);
        if pane == "format_shape" {
            assert!(["0,75 pt", "Medium rounding, 0,25 in", "12,5%"].iter().all(|text| numbers_with(',', &w).iter().any(|shown| shown == text)));
        }
        run_command(&mut w, "window.pane", json!({"pane": pane, "shown": false}));
    }
    for section in ["Shadow", "Reflection", "Glow", "Soft Edges", "3-D Format", "3-D Rotation"] {
        run_command(&mut w, "format.options", json!({"section": section}));
        look(&w, section);
    }
    assert!(with_a_point.is_empty(), "write these with `regional` of `panes::measure`:\n{}", with_a_point.join("\n"));
}

#[test]
fn the_file_view_shows_the_paper_and_the_templates_with_the_comma() {
    let mut w = german();
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    let texts = numbers_with(',', &w);
    assert!(!every_text(&w).iter().any(|(text, _)| text.contains("8.5")), "the paper is 8,5 by 11 inches");
    assert!(every_text(&w).iter().any(|(text, _)| text.contains("8,5")), "{texts:?}");
    assert_eq!(numbers_with('.', &w), Vec::<String>::new());
}

/// Page Setup: the custom size, the custom scale and the page's size in the drawing.
#[test]
fn page_setup_reads_both_marks() {
    let mut w = german();
    run_command(&mut w, "window.pageSetup", json!({"tab": "Page Size"}));
    press(&mut w, "pagesetup.size.custom");
    w.rest();
    fill(&mut w, "pagesetup.size.width", "8,25");
    fill(&mut w, "pagesetup.size.height", "10.5 in");
    assert_eq!(state(&w, "pageSetupSize")["custom"], json!({"width": "8.25", "height": "10.5 in"}), "a program reads the point");
    press(&mut w, "pagesetup.ok");
    w.rest();
    let setup = execute(&mut w, "page.setup", json!({}));
    assert!(near(number(&setup["width"]), 8.25) && near(number(&setup["height"]), 10.5), "{setup}");

    run_command(&mut w, "window.pageSetup", json!({"tab": "Drawing Scale"}));
    press(&mut w, "pagesetup.scale.custom");
    w.rest();
    // No scale of the list: one of those would be shown as the list has it.
    fill(&mut w, "pagesetup.scale.paper", "0,5");
    fill(&mut w, "pagesetup.scale.drawing", "1,75");
    press(&mut w, "pagesetup.ok");
    w.rest();
    assert_eq!(state(&w, "pageSetup"), Value::Null, "OK takes the two lengths");
    run_command(&mut w, "window.pageSetup", json!({"tab": "Drawing Scale"}));
    let custom = state(&w, "pageSetupScale")["custom"].clone();
    assert_eq!((&custom["paper"], &custom["drawing"]), (&json!("0.5"), &json!("1.75")), "{custom}");
    let texts: Vec<String> = every_text(&w).into_iter().map(|(text, _)| text).collect();
    assert!(texts.iter().any(|text| text == "0,5") && texts.iter().any(|text| text == "1,75"), "{texts:?}");
}

#[test]
fn layout_and_routing_reads_both_marks() {
    let mut w = german();
    let open_tab = |w: &mut Window| run_command(w, "window.pageSetup", json!({"tab": "Layout and Routing"}));
    open_tab(&mut w);
    assert!(numbers_with(',', &w).iter().any(|text| text == "0,6667"), "the root's two thirds: {:?}", numbers_with(',', &w));
    fill(&mut w, "pagesetup.routing.vertical_size.box", "0,5");
    press(&mut w, "pagesetup.routing.spacing");
    w.rest();
    fill(&mut w, "routingspacing.between_shapes.x", "0,625");
    fill(&mut w, "routingspacing.between_shapes.y", "2,54 cm");
    press(&mut w, "routingspacing.ok");
    w.rest();
    press(&mut w, "pagesetup.ok");
    w.rest();
    open_tab(&mut w);
    let routing = state(&w, "pageSetupRouting");
    assert_eq!((&routing["jumps"]["vertical"], &routing["spacing"]["between_shapes"]), (&json!("0.5"), &json!(["0.625", "1"])), "{routing}");
}

/// The Text dialog: a size in points, percentages, lengths and points on four tabs, read again as they were typed.
#[test]
fn the_text_dialog_reads_both_marks() {
    let (mut w, id) = german_with_a_rectangle();
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    select(&mut w, &[id]);
    let typed = [
        ("Font", "textdialog.size", "10,5", "10,5"),
        ("Font", "textdialog.transparency", "12,5%", "12,5%"),
        ("Character", "textdialog.scale", "87,5", "87,5%"),
        ("Paragraph", "textdialog.ind_left", "0,25", "0,25 in"),
        ("Paragraph", "textdialog.space_before", "4.5 pt", "4,5 pt"),
        ("Paragraph", "textdialog.line", "112,5%", "112,5%"),
        ("Text Block", "textdialog.margin.left", "2,5 pt", "2,5 pt"),
        ("Tabs", "textdialog.tabs.default", "0,75", "0,75 in"),
    ];
    for (tab, name, text, _) in typed {
        run_command(&mut w, "window.textDialog", json!({"tab": tab}));
        fill(&mut w, name, text);
    }
    fill(&mut w, "textdialog.tabs.position", "1,5");
    press(&mut w, "textdialog.tabs.add");
    w.rest();
    press(&mut w, "textdialog.ok");
    w.rest();
    assert_eq!(state(&w, "textDialog"), Value::Null, "OK takes them all");
    for (tab, name, _, shown) in typed {
        run_command(&mut w, "window.textDialog", json!({"tab": tab}));
        let texts: Vec<String> = every_text(&w).into_iter().map(|(text, _)| text).collect();
        assert!(texts.iter().any(|text| text == shown), "{name} shows {shown}: {texts:?}");
    }
    let stops: Vec<String> = every_text(&w).into_iter().map(|(text, _)| text).filter(|text| text.starts_with("1,5 in ")).collect();
    assert_eq!(stops.len(), 1, "the tab stop is in the list");
    let size = crate::dialogs::text::text_dialog::held_number(&w, id, Some("Character"), 0, "Size").expect("the shape holds its size");
    assert!(near(size, 10.5 / 72.0), "{size}");
}

#[test]
fn the_font_size_box_of_the_ribbon_reads_both_marks() {
    let (mut w, id) = german_with_a_rectangle();
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    select(&mut w, &[id]);
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    for (typed, points) in [("10,5", 10.5), ("12.5", 12.5)] {
        press(&mut w, "ribbon.Home.FontSize");
        w.rest();
        type_text(&mut w, typed);
        key(&mut w, Key::Enter, Modifiers::NONE);
        let size = crate::dialogs::text::text_dialog::held_number(&w, id, Some("Character"), 0, "Size").expect("the shape holds its size");
        assert!(near(size, points / 72.0), "{typed}: {size}");
        let shown = typed.replace('.', ",");
        assert!(every_text(&w).iter().any(|(text, _)| *text == shown), "{shown}");
    }
}

#[test]
fn the_dialogs_that_arrange_shapes_read_both_marks() {
    let (mut w, id) = german_with_a_rectangle();
    let (x, y, ..) = frame_of(&w, id);
    run_command(&mut w, "arrange.move_shapes", json!({}));
    assert_eq!((&state(&w, "moveDialog")["x"], &state(&w, "moveDialog")["y"]), (&json!("1.5 in"), &json!("0.75 in")));
    fill(&mut w, "move.x", "1,25");
    fill(&mut w, "move.y", "0.5");
    press(&mut w, "move.ok");
    w.rest();
    let moved = frame_of(&w, id);
    assert!(near(moved.0, x + 1.25) && near(moved.1, y + 0.5), "{moved:?}");

    run_command(&mut w, "arrange.array_shapes", json!({}));
    fill(&mut w, "array.rows", "1");
    fill(&mut w, "array.columns", "2");
    fill(&mut w, "array.column_spacing", "2,25 in");
    press(&mut w, "array.ok");
    w.rest();
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    assert!(near(frame_of(&w, ids[1]).0, moved.0 + 2.25), "{:?}", frame_of(&w, ids[1]));

    run_command(&mut w, "operations.offsetDialog", json!({}));
    assert_eq!(state(&w, "offsetDialog"), "0 in");
    fill(&mut w, "offset.distance", "0,125");
    assert_eq!(state(&w, "offsetDialog"), "0.125");
    press(&mut w, "offset.ok");
    w.rest();
    assert_eq!(state(&w, "offsetDialog"), Value::Null, "OK takes the distance");
}

/// A dialog has no shape to ask, and works out a formula of numbers.
#[test]
fn a_formula_in_a_box_of_a_dialog_is_worked_out() {
    let (mut w, id) = german_with_a_rectangle();
    let (x, y, ..) = frame_of(&w, id);
    run_command(&mut w, "arrange.move_shapes", json!({}));
    fill(&mut w, "move.x", "=Height*2");
    press(&mut w, "move.ok");
    w.rest();
    assert!(!state(&w, "moveDialog").is_null(), "a name of a cell is refused, and is not taken for nothing");
    fill(&mut w, "move.x", "=MAX(0,25;1)");
    assert_eq!(state(&w, "moveDialog")["x"], "=MAX(0.25,1)", "a program reads the marks of the engine");
    fill(&mut w, "move.y", "=1 in/4");
    press(&mut w, "move.ok");
    w.rest();
    let moved = frame_of(&w, id);
    assert!(near(moved.0, x + 1.0) && near(moved.1, y + 0.25), "{moved:?}");

    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    fill(&mut w, "textdialog.size", "=21/2");
    press(&mut w, "textdialog.ok");
    w.rest();
    assert_eq!(state(&w, "textDialog"), Value::Null, "OK takes it");
    let size = crate::dialogs::text::text_dialog::held_number(&w, id, Some("Character"), 0, "Size").expect("the shape holds its size");
    assert!(near(size, 10.5 / 72.0), "{size}");
}

#[test]
fn the_dialogs_of_the_page_read_both_marks() {
    // A shape, for a page with none has nothing to lay out.
    let (mut w, _) = german_with_a_rectangle();
    run_command(&mut w, "window.rulerGrid", json!({}));
    fill(&mut w, "rulergrid.ruler_zero.x", "0,25");
    assert_eq!(state(&w, "rulerGrid")["x"]["ruler_zero"], "0.25");
    press(&mut w, "rulergrid.ok");
    w.rest();
    run_command(&mut w, "window.rulerGrid", json!({}));
    assert_eq!(state(&w, "rulerGrid")["x"]["ruler_zero"], "0.25 in");
    press(&mut w, "rulergrid.cancel");
    w.rest();

    run_command(&mut w, "window.spacingOptions", json!({}));
    fill(&mut w, "spacing.horizontal", "0,625");
    press(&mut w, "spacing.ok");
    w.rest();
    let layout = execute(&mut w, "page.layout", json!({}));
    assert!(near(number(&layout["spacing"]["x"]), 0.625), "{layout}");
    run_command(&mut w, "window.relayoutOptions", json!({}));
    assert!(numbers_with(',', &w).iter().any(|text| text == "0,625 in"), "{:?}", numbers_with(',', &w));
}

#[test]
fn the_other_boxes_with_a_number_read_both_marks() {
    let mut w = german();
    run_command(&mut w, "window.options", json!({"tab": "Advanced"}));
    fill(&mut w, "options.min_gap", "2,5");
    press(&mut w, "options.ok");
    w.rest();
    assert!(near(number(&state(&w, "connectionMinGap")), 2.5 / 25.4), "{}", state(&w, "connectionMinGap"));

    run_command(&mut w, "window.headerFooter", json!({}));
    click_on(&mut w, "print.headerFooter.header_margin");
    key(&mut w, Key::A, ctrl());
    type_text(&mut w, "0,75");
    key(&mut w, Key::Enter, Modifiers::NONE);
    if w.state().element("print.headerFooter.ok").is_some() {
        press(&mut w, "print.headerFooter.ok");
        w.rest();
    }
    run_command(&mut w, "window.headerFooter", json!({}));
    assert!(numbers_with(',', &w).iter().any(|text| text.starts_with("0,75")), "{:?}", numbers_with(',', &w));
    assert_eq!(numbers_with('.', &w), Vec::<String>::new());

    let mut w = in_region("de-DE", || open("scenario_settings", None)).expect("the help test opens it");
    // In milliseconds: a time comes back in a unit that holds it whole, an hour and a half as 90 minutes.
    click_on(&mut w, "scenarioset.durationUnit");
    click_on(&mut w, "scenarioset.durationUnit.ms");
    fill(&mut w, "scenarioset.duration", "1,5");
    assert_eq!(state(&w, "scenarioSettings")["duration"], json!({"number": "1.5", "unit": "ms"}));
    press(&mut w, "scenarioset.ok");
    w.rest();
    run_command(&mut w, "window.scenarioSettings", json!({}));
    assert_eq!(state(&w, "scenarioSettings")["duration"], json!({"number": "1.5", "unit": "ms"}));
    assert!(numbers_with(',', &w).iter().any(|text| text == "1,5"), "{:?}", numbers_with(',', &w));
}

#[test]
fn the_gantt_chart_dialog_reads_half_an_hour_with_both_marks() {
    let mut w = german();
    execute(&mut w, "stencil.open", json!({"id": "gantt"}));
    assert!(w.state_mut().show_stencil("gantt"));
    w.rest();
    drag_tile_to(&mut w, "Gantt Chart frame", 3.0, 6.0);
    for (name, typed, hours) in [("day_start", "8,5", 8.5), ("day_end", "16.5", 16.5)] {
        fill(&mut w, &format!("schedule.{name}"), typed);
        assert_eq!(state(&w, "scheduleDialog")["params"][name], json!(hours), "{typed}");
    }
    press(&mut w, "schedule.ok");
    w.rest();
    assert_eq!(state(&w, "scheduleDialog"), Value::Null);
}

/// What OK of a dialog that nobody typed in leaves of the drawing is the same with a comma and with a point.
#[test]
fn ok_with_nothing_typed_leaves_the_same_drawing_in_both_regions() {
    let dialogs = [
        ("window.pageSetup", json!({"tab": "Page Size"}), "pagesetup.ok"),
        ("window.pageSetup", json!({"tab": "Drawing Scale"}), "pagesetup.ok"),
        ("window.pageSetup", json!({"tab": "Layout and Routing"}), "pagesetup.ok"),
        ("window.rulerGrid", json!({}), "rulergrid.ok"),
        ("window.textDialog", json!({"tab": "Font"}), "textdialog.ok"),
        ("window.textDialog", json!({"tab": "Paragraph"}), "textdialog.ok"),
        ("window.spacingOptions", json!({}), "spacing.ok"),
        ("window.relayoutOptions", json!({}), "relayout.ok"),
        ("window.options", json!({"tab": "Advanced"}), "options.ok"),
        ("window.headerFooter", json!({}), "print.headerFooter.ok"),
        ("arrange.move_shapes", json!({}), "move.ok"),
        ("arrange.array_shapes", json!({}), "array.ok"),
        ("operations.offsetDialog", json!({}), "offset.ok"),
        ("operations.fitCurveDialog", json!({}), "fit.ok"),
    ];
    for (command, params, ok) in dialogs {
        let leaves = |tag: &'static str| {
            let mut w = in_region(tag, || edit_window(SIZE));
            let id = drop_at(&mut w, "rectangle", (4.0, 5.0));
            // Numbers with more places than a box shows.
            execute(&mut w, "shape.size", json!({"ids": [id], "width": 4.0 / 3.0, "height": 2.0 / 3.0, "page": 1}));
            select(&mut w, &[id]);
            run_command(&mut w, command, params.clone());
            press(&mut w, ok);
            w.rest();
            // Offset opens with 0, and OK on the 0 says why and leaves the dialog open; every other dialog closes.
            let closes = command != "operations.offsetDialog";
            assert_eq!(w.state().element(ok).is_none(), closes, "{command} {params}: OK in {tag}");
            assert_eq!(w.state().ui_panics(), 0);
            (w.state().session().revision(), w.state().session().document().unwrap().clone())
        };
        let (german, american) = (leaves("de-DE"), leaves("en-US"));
        assert_eq!(german.0, american.0, "{command} {params}: as many commands");
        assert!(german.1 == american.1, "{command} {params}: the same drawing");
    }
}

/// The part of the window state that tells of a dialog has the point in every region.
#[test]
fn a_program_reads_the_same_state_of_a_dialog_in_every_region() {
    for (id, tab, keys) in [
        ("page_setup", Some("page-size"), ["pageSetupSize", "pageSetupPreview"]),
        ("page_setup", Some("drawing-scale"), ["pageSetupScale", "pageSetupPreview"]),
        ("page_setup", Some("layout-and-routing"), ["pageSetupRouting", "pageSetupPreview"]),
        ("ruler_grid", None, ["rulerGrid", "statusBar"]),
        ("array_shapes", None, ["arrayDialog", "statusBar"]),
        ("move_shapes", None, ["moveDialog", "statusBar"]),
        ("offset", None, ["offsetDialog", "statusBar"]),
        ("fit_curve", None, ["fitCurveDialog", "statusBar"]),
        ("scenario_settings", None, ["scenarioSettings", "statusBar"]),
    ] {
        let told = |tag: &'static str| {
            let w = in_region(tag, || open(id, tab)).unwrap_or_else(|| panic!("there is no way to open {id}"));
            keys.map(|key| state(&w, key))
        };
        assert_eq!(told("de-DE"), told("en-US"), "{id}");
    }
}

/// Pictures of a German's window: Size & Position with the status bar and the rulers, three dialogs and the Print view, light and dark. Not a test of anything.
#[test]
#[ignore = "writes pictures of the decimal comma to MARK_SHOTS, for a person to look at"]
fn a_look_at_the_decimal_comma() {
    let dir = PathBuf::from(std::env::var_os("MARK_SHOTS").expect("MARK_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for (theme, size) in [("light", SIZE), ("dark", SIZE), ("light", [640.0, 520.0])] {
        let textures = Textures::default();
        let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
        let mut w = in_region("de-DE", || fast_window_with(app, size, textures.clone()));
        w.rest();
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        let id = drop_at(&mut w, "rectangle", (4.25, 5.0));
        execute(&mut w, "shape.size", json!({"ids": [id], "width": 1.5, "height": 0.75, "page": 1}));
        execute(&mut w, "shape.rotate", json!({"ids": [id], "angle": 22.5, "page": 1}));
        run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
        select(&mut w, &[id]);
        run_command(&mut w, "view.zoom", json!({"percent": 200}));
        run_command(&mut w, "window.pane", json!({"pane": "size_position", "shown": true}));
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{}-{name}.png", size[0])), paint(w, &textures));
        shot(&w, "1-size-and-position");
        for (name, command, params) in [
            ("2-page-size", "window.pageSetup", json!({"tab": "Page Size"})),
            ("3-routing", "window.pageSetup", json!({"tab": "Layout and Routing"})),
            ("4-text-paragraph", "window.textDialog", json!({"tab": "Paragraph"})),
            ("5-move-shapes", "arrange.move_shapes", json!({})),
            ("6-headers-and-footers", "window.headerFooter", json!({})),
        ] {
            run_command(&mut w, command, params);
            shot(&w, name);
            key(&mut w, Key::Escape, Modifiers::NONE);
        }
        run_command(&mut w, "window.backstage", json!({"page": "Print"}));
        shot(&w, "7-print");
        assert_eq!(w.state().ui_panics(), 0);
    }
}
