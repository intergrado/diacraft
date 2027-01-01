//! The patterns of the drawing in the window: New Pattern... in the folders of Drawing Explorer, the dialog, the menu of a pattern's row, the question before one in use is deleted, and the
//! patterns at the end of the lists of fills, dashes and line ends of the Format Shape pane and of the ribbon.

mod edit_shape;

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use egui::{Key, Modifiers};
use serde_json::{Value, json};

use diacraft_ui_egui::DiacraftApp;
use diacraft_ui_egui::render_worker::bundled_drawer;

use crate::edit::text::editing::{edit_window_on, key, type_text};
use crate::files::fixture;
use crate::stencils::stencils::{Textures, paint, save_png};
use crate::support::{Rest, TempDir, Window, click, elements_named, fast_window_with, move_to, run_command};

/// Tall enough that the lists of the pane are drawn whole.
const SIZE: [f32; 2] = [1280.0, 1600.0];

/// The rectangle and the line of [`window`].
const BOX: u32 = 1;
const LINE: u32 = 2;

/// The rows of the menu of a pattern, in their order.
const PATTERN_ROWS: [&str; 9] =
    ["cutpattern", "copypattern", "pastepattern", "deletepattern", "duplicatepattern", "patternproperties", "editpattern", "sheet", "rename"];

/// Draws a rectangle and a line on the page, and opens Drawing Explorer.
fn drawn_in(mut w: Window) -> Window {
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]]}));
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 4.0], [5.0, 4.0]]}));
    run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
    w.rest();
    w
}

fn window() -> Window {
    drawn_in(edit_window_on(diacraft_testkit::fixtures::landscape_session(), SIZE))
}

fn rect_of(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

fn is_drawn(w: &Window, name: &str) -> bool {
    w.state().element(name).is_some()
}

fn press(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    click(w, at);
    w.rest();
}

/// The pointer over `name`, which opens a sub-menu.
fn hover(w: &mut Window, name: &str) {
    let at = rect_of(w, name).center();
    for _ in 0..3 {
        move_to(w, at);
    }
    w.rest();
}

fn right_click(w: &mut Window, name: &str) {
    let rect = rect_of(w, name);
    let pos = egui::pos2(rect.right() - 12.0, rect.center().y);
    move_to(w, pos);
    for pressed in [true, false] {
        w.input_mut().events.push(egui::Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

/// Opens the menu of the row `row` and presses its row `item`.
fn choose(w: &mut Window, row: &str, item: &str) {
    right_click(w, row);
    press(w, &format!("explorer.menu.{item}"));
}

/// The rows of the menu of `row`, in the order they are seen.
fn menu_of(w: &mut Window, row: &str) -> Vec<String> {
    right_click(w, row);
    let mut rows = elements_named(w, "explorer.menu.");
    rows.sort_by(|a, b| a.1.top().total_cmp(&b.1.top()));
    key(w, Key::Escape, Modifiers::NONE);
    rows.into_iter().map(|(name, _, _)| name.trim_start_matches("explorer.menu.").to_owned()).collect()
}

fn dialog(w: &Window) -> Value {
    w.state().window_state()["patternProperties"].clone()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// The masters of the drawing: the name, the flags and whether it has a shape.
fn masters(w: &Window) -> Vec<(String, Option<u32>, bool)> {
    let doc = w.state().session().document().unwrap();
    doc.masters.iter().map(|m| (m.name.as_deref().unwrap_or_default().to_owned(), m.pattern_flags, !m.shapes.is_empty())).collect()
}

fn look(w: &mut Window, id: u32) -> Value {
    w.state_mut().execute("shape.formatting", &json!({"ids": [id], "page": 1})).unwrap()["shapes"][0].clone()
}

/// A pattern of `kind` called `name` with an ellipse in it → its `ID`.
fn pattern(w: &mut Window, kind: &str, name: &str) -> u64 {
    let made = w.state_mut().execute("pattern.new", &json!({"kind": kind, "name": name})).unwrap();
    run_command(w, "master.edit", json!({ "master": name }));
    run_command(w, "shape.draw", json!({"page": 1, "tool": "ellipse", "points": [[4.0, 5.0], [4.25, 5.25]]}));
    run_command(w, "master.close", json!({"update": true}));
    w.rest();
    made["id"].as_u64().unwrap()
}

/// Selects the shape `id` and opens the Format Shape pane in the place of Drawing Explorer, so that its lists have room under their boxes.
fn format_pane(w: &mut Window, id: u32) {
    run_command(w, "window.pane", json!({"pane": "drawing_explorer", "shown": false}));
    run_command(w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    w.state_mut().select(&[id]);
    w.rest();
}

/// The wheel turned over the list under the box `list`, down to its end.
fn to_the_end_of(w: &mut Window, list: &str) {
    let at = rect_of(w, list).center() + egui::vec2(0.0, 80.0);
    move_to(w, at);
    w.input_mut().events.push(egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -4000.0),
        phase: egui::TouchPhase::Move,
        modifiers: Modifiers::NONE,
        source: egui::MouseWheelSource::Unknown,
    });
    // The wheel is smoothed over a few frames.
    for _ in 0..30 {
        w.step();
    }
}

/// The three folders stand in the tree of a drawing with no pattern, and New Pattern... of each opens the dialog with its type and that type's first way chosen.
#[test]
fn new_pattern_of_an_empty_folder_opens_the_dialog_with_the_type_of_the_folder() {
    let mut w = window();
    for (folder, kind, mode) in [("fill_patterns", "fill", "repeated"), ("line_patterns", "line", "bent"), ("line_ends", "line_end", "turned")] {
        let row = format!("explorer.branch.{folder}");
        assert_eq!(menu_of(&mut w, &row), ["newpattern"], "{folder}");
        assert!(!is_drawn(&w, &format!("explorer.toggle.branch.{folder}")), "{folder} has nothing to open");
        choose(&mut w, &row, "newpattern");
        let open = dialog(&w);
        assert_eq!((&open["pattern"], &open["kind"], &open["mode"], &open["scaled"]), (&Value::Null, &json!(kind), &json!(mode), &json!(false)));
        press(&mut w, "pattern.cancel");
        assert!(dialog(&w).is_null());
    }
    assert!(masters(&w).is_empty(), "Cancel makes nothing");
    assert_eq!(w.state().ui_panics(), 0);
}

/// OK makes the pattern in one step, opens its folder and lists it there. Catches a dialog that sends what was not chosen.
#[test]
fn ok_makes_the_pattern_that_was_chosen_and_shows_it_in_its_folder() {
    let mut w = window();
    let before = steps(&w);
    choose(&mut w, "explorer.branch.fill_patterns", "newpattern");
    type_text(&mut w, "Beads");
    press(&mut w, "pattern.kind.line");
    press(&mut w, "pattern.mode.on_top");
    press(&mut w, "pattern.scaled");
    press(&mut w, "pattern.ok");
    assert!(dialog(&w).is_null(), "{}", dialog(&w));
    assert_eq!(masters(&w), [("Beads".to_owned(), Some(113), false)]);
    assert_eq!(steps(&w), before + 1);
    let row = rect_of(&w, "explorer.master.1");
    assert!(row.top() > rect_of(&w, "explorer.branch.line_patterns").top() && row.bottom() < rect_of(&w, "explorer.branch.line_ends").bottom());
}

/// Enter in the box of the name is OK; a name that is taken stays in the dialog with the reason.
#[test]
fn a_name_that_is_taken_keeps_the_dialog_open_and_says_why() {
    let mut w = window();
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    choose(&mut w, "explorer.branch.fill_patterns", "newpattern");
    type_text(&mut w, "dots");
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert!(dialog(&w)["error"].as_str().is_some_and(|why| why == "Another master of the drawing is called dots."), "{}", dialog(&w));
    assert_eq!(masters(&w).len(), 1);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null() && masters(&w).len() == 1);
}

/// Properties... shows what the pattern has and writes what changed, in one step, and none when nothing did.
#[test]
fn properties_of_a_pattern_write_what_was_changed() {
    let mut w = window();
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Dots", "mode": "stretched", "scaled": true}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "fill_patterns", "open": true}));
    let before = steps(&w);
    choose(&mut w, "explorer.master.1", "patternproperties");
    let open = dialog(&w);
    assert_eq!((&open["name"], &open["mode"], &open["scaled"]), (&json!("Dots"), &json!("stretched"), &json!(true)));
    press(&mut w, "pattern.ok");
    assert_eq!((dialog(&w).is_null(), steps(&w)), (true, before), "nothing changed and nothing was sent");

    choose(&mut w, "explorer.master.1", "patternproperties");
    // Another type and back again: the way it covers is its own again.
    press(&mut w, "pattern.kind.line_end");
    assert_eq!(dialog(&w)["mode"], "turned");
    press(&mut w, "pattern.kind.fill");
    assert_eq!(dialog(&w)["mode"], "stretched");
    press(&mut w, "pattern.mode.centered");
    press(&mut w, "pattern.ok");
    assert_eq!((masters(&w)[0].1, steps(&w)), (Some(20484), before + 1));
}

/// The menu of a pattern's row, in its order; Duplicate, and Rename and F2, which name a pattern as they name a master.
#[test]
fn a_pattern_is_copied_and_renamed_from_its_row() {
    let mut w = window();
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Dots"}));
    run_command(&mut w, "master.new", json!({"name": "Plain"}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "fill_patterns", "open": true}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "masters", "open": true}));
    assert_eq!(menu_of(&mut w, "explorer.master.1"), PATTERN_ROWS);
    assert!(!menu_of(&mut w, "explorer.master.2").contains(&"duplicatepattern".to_owned()), "a master is no pattern");
    choose(&mut w, "explorer.master.1", "duplicatepattern");
    assert_eq!(masters(&w).last().unwrap(), &("Dots.1".to_owned(), Some(4), false));
    choose(&mut w, "explorer.master.1", "rename");
    type_text(&mut w, "Spots");
    key(&mut w, Key::Enter, Modifiers::NONE);
    press(&mut w, "explorer.master.3");
    key(&mut w, Key::F2, Modifiers::NONE);
    type_text(&mut w, "Stars");
    key(&mut w, Key::Enter, Modifiers::NONE);
    let names: Vec<String> = masters(&w).into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(names, ["Spots", "Plain", "Stars"], "{:?}", w.state().notice());
}

/// A pattern that no shape has goes at once; for one in use a card asks, Cancel keeps all, and OK takes the pattern out in one step and leaves the cell of the shape.
#[test]
fn delete_pattern_asks_first_where_shapes_have_it() {
    let mut w = window();
    let id = pattern(&mut w, "fill", "Dots");
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Unused"}));
    run_command(&mut w, "shape.format", json!({"ids": [BOX], "page": 1, "pattern_stencil": "document", "fill_pattern_master": id}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "fill_patterns", "open": true}));
    choose(&mut w, "explorer.master.2", "deletepattern");
    assert_eq!(masters(&w).len(), 1, "one that nothing uses is not asked about");

    let before = steps(&w);
    choose(&mut w, "explorer.master.1", "deletepattern");
    assert!(w.state().is_modal_open());
    press(&mut w, "deletepattern.cancel");
    assert_eq!((masters(&w).len(), steps(&w)), (1, before));
    choose(&mut w, "explorer.master.1", "deletepattern");
    press(&mut w, "deletepattern.ok");
    assert!(masters(&w).is_empty() && !w.state().is_modal_open(), "{:?}", w.state().notice());
    let left = look(&mut w, BOX);
    assert_eq!((&left["fill_pattern"], &left["fill_pattern_master"], steps(&w)), (&json!(254), &Value::Null, before + 1));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(look(&mut w, BOX)["fill_pattern_master"], "Dots", "one Undo gives both back");
}

/// Cut asks as Delete does and leaves the shapes as they are, Paste gives the pattern back to them, and a copy made in one drawing is pasted in another. Cut and Copy of a pattern with nothing
/// drawn in it, and Paste of anything else, are gray.
#[test]
fn a_pattern_is_cut_copied_and_pasted_from_its_row() {
    let mut w = window();
    let id = pattern(&mut w, "fill", "Dots");
    run_command(&mut w, "pattern.new", json!({"kind": "line", "name": "Empty"}));
    run_command(&mut w, "shape.format", json!({"ids": [BOX], "page": 1, "pattern_stencil": "document", "fill_pattern_master": id}));
    for branch in ["fill_patterns", "line_patterns"] {
        run_command(&mut w, "window.explorerBranch", json!({ "branch": branch, "open": true }));
    }
    let live = |w: &mut Window, row: &str| {
        right_click(w, row);
        let rows = elements_named(w, "explorer.menu.");
        key(w, Key::Escape, Modifiers::NONE);
        ["cutpattern", "copypattern", "pastepattern"].map(|item| rows.iter().any(|(name, _, on)| *on && name.ends_with(item)))
    };
    assert_eq!(live(&mut w, "explorer.master.2"), [false; 3], "nothing is drawn in it, and nothing was copied");
    assert_eq!(live(&mut w, "explorer.master.1"), [true, true, false]);
    let before = steps(&w);
    choose(&mut w, "explorer.master.1", "cutpattern");
    assert!(w.state().is_modal_open());
    press(&mut w, "deletepattern.ok");
    assert_eq!((masters(&w).len(), look(&mut w, BOX)["fill_pattern"].clone(), steps(&w)), (1, json!(254), before + 1), "{:?}", w.state().notice());
    assert_eq!(live(&mut w, "explorer.master.2"), [false, false, true]);
    choose(&mut w, "explorer.master.2", "pastepattern");
    assert_eq!(masters(&w).last().unwrap(), &("Dots".to_owned(), Some(4), true), "{:?}", w.state().notice());
    assert_eq!(look(&mut w, BOX)["fill_pattern_master"], "Dots", "the shape has it again");

    let pasted = masters(&w).len();
    let id = w.state().session().document().unwrap().masters.iter().next_back().unwrap().id;
    choose(&mut w, &format!("explorer.master.{id}"), "copypattern");
    assert_eq!((masters(&w).len(), steps(&w)), (pasted, before + 2), "a copy changes nothing");
    crate::drawings::strip::beside(&mut w);
    run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
    run_command(&mut w, "pattern.new", json!({"kind": "fill", "name": "Other"}));
    run_command(&mut w, "window.explorerBranch", json!({"branch": "fill_patterns", "open": true}));
    choose(&mut w, "explorer.master.1", "pastepattern");
    let names: Vec<String> = masters(&w).into_iter().map(|(name, _, _)| name).collect();
    assert_eq!(names, ["Other", "Dots"], "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Pattern fill grid ends with the drawing's own patterns: one with nothing in it is not offered, a press puts one on, its tile is marked by the name shapes know it by.
#[test]
fn the_pattern_fill_grid_offers_the_patterns_of_the_drawing() {
    let mut w = window();
    let id = pattern(&mut w, "fill", "Dots");
    let empty = w.state_mut().execute("pattern.new", &json!({"kind": "fill", "name": "Empty"})).unwrap()["id"].as_u64().unwrap();
    run_command(&mut w, "master.rename", json!({"master": id, "name": "Spots"}));
    format_pane(&mut w, BOX);
    press(&mut w, "pane.format.fill.pattern");
    let tile = |id: u64| format!("pane.format.fill.pattern.master.document.{id}");
    assert!(is_drawn(&w, &tile(id)) && !is_drawn(&w, &tile(empty)));
    assert!(rect_of(&w, &tile(id)).top() > rect_of(&w, "pane.format.fill.pattern.24").top(), "after the numbered ones");
    let before = steps(&w);
    press(&mut w, &tile(id));
    assert_eq!(steps(&w), before + 1, "{:?}", w.state().notice());
    assert_eq!(look(&mut w, BOX)["fill_pattern"], json!(254));
    assert_eq!(masters(&w).len(), 2, "no second master came");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Dash type and the types of the two arrows end with the line patterns and the line ends of the drawing, and the box shows the name of the one the line has.
#[test]
fn the_lists_of_the_line_offer_the_patterns_of_the_drawing() {
    let mut w = window();
    let (beads, knob) = (pattern(&mut w, "line", "Beads"), pattern(&mut w, "line_end", "Knob"));
    format_pane(&mut w, LINE);
    for (list, id, worn) in [
        ("pane.format.line.dash", beads, "line_pattern_master"),
        ("pane.format.line.begin_arrow", knob, "begin_arrow_master"),
        ("pane.format.line.end_arrow", knob, "end_arrow_master"),
    ] {
        press(&mut w, list);
        to_the_end_of(&mut w, list);
        let rows: Vec<String> = elements_named(&w, &format!("{list}.master.")).into_iter().map(|(name, _, _)| name).collect();
        assert_eq!(rows, [format!("{list}.master.document.{id}")], "the patterns of one kind alone");
        press(&mut w, &rows[0]);
        assert!(look(&mut w, LINE)[worn].is_string(), "{list}: {:?}", w.state().notice());
    }
}

/// Home, Line: Dashes has the line patterns before More Lines..., and Begin Arrow and End Arrow end with the line ends.
#[test]
fn the_ribbons_lists_offer_the_patterns_of_the_drawing() {
    let mut w = window();
    let (beads, knob) = (pattern(&mut w, "line", "Beads"), pattern(&mut w, "line_end", "Knob"));
    w.state_mut().select(&[LINE]);
    w.rest();
    press(&mut w, "ribbon.Home.LineColorGallery");
    hover(&mut w, "menu.LinePatternGallery");
    let row = format!("menu.LinePatternGallery.pattern.document.{beads}");
    assert!(rect_of(&w, "menu.LinePattern23").bottom() <= rect_of(&w, &row).top());
    assert!(rect_of(&w, &row).bottom() <= rect_of(&w, "menu.LineDashesMore").top());
    press(&mut w, &row);
    assert_eq!(look(&mut w, LINE)["line_pattern_master"], "Beads", "{:?}", w.state().notice());
    assert!(!is_drawn(&w, &row), "a choice closes the menu");
    for (menu, worn) in [("BeginArrowMenu", "begin_arrow_master"), ("EndArrowMenu", "end_arrow_master")] {
        press(&mut w, "ribbon.Home.LineColorGallery");
        press(&mut w, "menu.LineArrowsGallery");
        press(&mut w, &format!("menu.{menu}"));
        press(&mut w, &format!("menu.{menu}.pattern.document.{knob}"));
        assert_eq!(look(&mut w, LINE)[worn], "Knob", "{menu}: {:?}", w.state().notice());
    }
}

/// A line pattern picked from the ribbon with nothing selected is the next line's.
#[test]
fn a_pattern_picked_with_nothing_selected_is_the_next_shapes() {
    let mut w = window();
    let beads = pattern(&mut w, "line", "Beads");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    press(&mut w, "ribbon.Home.LineColorGallery");
    hover(&mut w, "menu.LinePatternGallery");
    press(&mut w, &format!("menu.LinePatternGallery.pattern.document.{beads}"));
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 6.0], [5.0, 6.0]]}));
    assert_eq!(look(&mut w, 3)["line_pattern_master"], "Beads", "{:?}", w.state().notice());
}

/// The patterns of an open stencil file join the lists, come into the drawing when one is picked, and leave the lists when the stencil is closed.
#[test]
fn the_grid_offers_the_patterns_of_an_open_stencil_file() {
    let dir = TempDir::new("pattern-stencil");
    let tile = r##"<Cell N="PinX" V="0.25"/><Cell N="PinY" V="0.25"/><Cell N="Width" V="0.5"/><Cell N="Height" V="0.5"/><Cell N="LocPinX" V="0.25"/><Cell N="LocPinY" V="0.25"/><Cell N="FillForegnd" V="#ff0000"/><Cell N="FillPattern" V="1"/><Section N="Geometry" IX="0"><Row T="Ellipse" IX="1"><Cell N="X" V="0.25"/><Cell N="Y" V="0.25"/><Cell N="A" V="0.4"/><Cell N="B" V="0.25"/><Cell N="C" V="0.25"/><Cell N="D" V="0.4"/></Row></Section>"##;
    let weave = MasterSpec::new(1, "Weave").attrs(r#" PatternFlags="4""#).shapes(&shape(5, tile));
    let content_type = "application/vnd.ms-visio.stencil.main+xml"; // brand-ok: a content type the format defines
    let bytes = VsdxBuilder::new().document_type(content_type).master(weave).page(PageSpec::new(1, "Page-1").without_part()).build();
    let path = dir.file("weaves.vssx");
    std::fs::write(&path, bytes).unwrap();
    let mut w = window();
    run_command(&mut w, "stencil.open", json!({"path": path.to_str().unwrap()}));
    format_pane(&mut w, BOX);
    press(&mut w, "pane.format.fill.pattern");
    let tiles = elements_named(&w, "pane.format.fill.pattern.master.file-");
    assert_eq!(tiles.len(), 1, "{tiles:?}");
    let tile = tiles[0].0.clone();
    press(&mut w, &tile);
    assert_eq!(look(&mut w, BOX)["fill_pattern_master"], "Weave", "{:?}", w.state().notice());
    let stencil = tile.trim_start_matches("pane.format.fill.pattern.master.").split('.').next().unwrap().to_owned();
    run_command(&mut w, "stencil.close", json!({ "id": stencil }));
    w.rest();
    assert!(!is_drawn(&w, &tile), "the file's pattern left the grid");
    assert!(is_drawn(&w, "pane.format.fill.pattern.master.document.1"), "and the drawing has its own copy");
}

/// A window on a drawing with hidden masters and hidden patterns, with a visible pattern of each kind drawn in it, and the id of its page's shape.
fn hidden_and_visible_patterns() -> (Window, u32, u64, u64, u64) {
    let dir = TempDir::new("pattern-hidden-lists");
    let path = fixture::write(dir.path(), "hidden.vsdx", &super::drawing_with_hidden_masters());
    let mut session = Session::new();
    session.execute("file.open", &json!({"path": path.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(session, SIZE);
    let id = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
    run_command(&mut w, "shape.format", json!({"ids": [id], "page": 1, "fill": "#ffffff", "line": "#000000"}));
    let dots = pattern(&mut w, "fill", "Dots");
    let beads = pattern(&mut w, "line", "Beads");
    let hook = pattern(&mut w, "line_end", "Hook");
    (w, id, dots, beads, hook)
}

/// The Format Shape pane's lists of fill patterns, dashes and line ends show the drawing's visible patterns and leave hidden ones out.
#[test]
fn the_format_shape_lists_leave_hidden_patterns_out() {
    let (mut w, id, dots, beads, hook) = hidden_and_visible_patterns();
    format_pane(&mut w, id);
    press(&mut w, "pane.format.fill.pattern");
    assert!(is_drawn(&w, &format!("pane.format.fill.pattern.master.document.{dots}")), "a visible fill pattern is offered");
    assert!(!is_drawn(&w, "pane.format.fill.pattern.master.document.4"), "the hidden fill pattern is left out");
    for (list, visible, hidden) in
        [("pane.format.line.dash", beads, 5), ("pane.format.line.begin_arrow", hook, 6), ("pane.format.line.end_arrow", hook, 6)]
    {
        press(&mut w, list);
        to_the_end_of(&mut w, list);
        let shown = format!("{list}.master.document.{visible}");
        let gone = format!("{list}.master.document.{hidden}");
        assert!(is_drawn(&w, &shown), "{list}: a visible pattern is offered");
        assert!(!is_drawn(&w, &gone), "{list}: the hidden pattern is left out");
        key(&mut w, Key::Escape, Modifiers::NONE);
        w.rest();
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The ribbon's lists of patterns and line ends show the drawing's visible ones and leave hidden ones out.
#[test]
fn the_ribbons_pattern_lists_leave_hidden_patterns_out() {
    let (mut w, id, _, beads, _) = hidden_and_visible_patterns();
    w.state_mut().select(&[id]);
    w.rest();
    press(&mut w, "ribbon.Home.LineColorGallery");
    hover(&mut w, "menu.LinePatternGallery");
    assert!(is_drawn(&w, &format!("menu.LinePatternGallery.pattern.document.{beads}")), "a visible line pattern is offered");
    assert!(!is_drawn(&w, "menu.LinePatternGallery.pattern.document.5"), "the hidden line pattern is left out");
    for (menu, hidden) in [("BeginArrowMenu", 6), ("EndArrowMenu", 6)] {
        let (mut w, id, _, _, hook) = hidden_and_visible_patterns();
        w.state_mut().select(&[id]);
        w.rest();
        press(&mut w, "ribbon.Home.LineColorGallery");
        press(&mut w, "menu.LineArrowsGallery");
        press(&mut w, &format!("menu.{menu}"));
        assert!(is_drawn(&w, &format!("menu.{menu}.pattern.document.{hook}")), "{menu}: a visible line end is offered");
        assert!(!is_drawn(&w, &format!("menu.{menu}.pattern.document.{hidden}")), "{menu}: the hidden line end is left out");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// Pictures of the folders, the menus, the dialog, the question and the lists, light and dark, for a person to look at.
#[test]
#[ignore = "writes pictures of the drawing's patterns to PATTERN_DUMP, for a person to look at"]
fn a_look_at_the_patterns_of_the_drawing() {
    let dir = std::path::PathBuf::from(std::env::var_os("PATTERN_DUMP").expect("PATTERN_DUMP names the folder to write to"));
    for theme in ["light", "dark"] {
        for (size, width) in [([1600.0, 1000.0], "wide"), ([480.0, 700.0], "narrow")] {
            let textures = Textures::default();
            let app = DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None).with_inline_pictures(bundled_drawer());
            let w = fast_window_with(app, size, textures.clone());
            let mut w = drawn_in(w);
            let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{name}-{width}-{theme}.png")), paint(w, &textures));
            run_command(&mut w, "window.theme", json!({ "theme": theme }));
            let (dots, beads, knob) = (pattern(&mut w, "fill", "Dots"), pattern(&mut w, "line", "Beads"), pattern(&mut w, "line_end", "Knob"));
            run_command(&mut w, "shape.format", json!({"ids": [BOX], "page": 1, "pattern_stencil": "document", "fill_pattern_master": dots}));
            let line = json!({"ids": [LINE], "page": 1, "pattern_stencil": "document", "line_pattern_master": beads, "end_arrow_master": knob, "weight": 8.0});
            run_command(&mut w, "shape.format", line);
            for kind in ["fill", "line", "line_end"] {
                run_command(&mut w, "window.patternProperties", json!({ "kind": kind }));
                w.rest();
                shot(&w, &format!("dialog-new-{kind}"));
                run_command(&mut w, "window.patternProperties", json!({"close": true}));
            }
            run_command(&mut w, "window.patternProperties", json!({ "pattern": dots }));
            w.rest();
            shot(&w, "dialog-properties");
            run_command(&mut w, "window.patternProperties", json!({"close": true}));
            run_command(&mut w, "window.deletePattern", json!({ "pattern": dots }));
            w.rest();
            shot(&w, "question");
            run_command(&mut w, "window.deletePattern", json!({"close": true}));
            if width == "narrow" {
                continue;
            }
            for folder in ["fill_patterns", "line_patterns", "line_ends"] {
                run_command(&mut w, "window.explorerBranch", json!({"branch": folder, "open": true}));
            }
            w.rest();
            right_click(&mut w, "explorer.branch.fill_patterns");
            shot(&w, "menu-folder");
            key(&mut w, Key::Escape, Modifiers::NONE);
            right_click(&mut w, &format!("explorer.master.{dots}"));
            shot(&w, "menu-pattern");
            key(&mut w, Key::Escape, Modifiers::NONE);
            format_pane(&mut w, BOX);
            shot(&w, "pane-fill");
            w.state_mut().select(&[LINE]);
            w.rest();
            for list in ["pane.format.line.dash", "pane.format.line.end_arrow"] {
                press(&mut w, list);
                to_the_end_of(&mut w, list);
                shot(&w, list.rsplit('.').next().unwrap());
                key(&mut w, Key::Escape, Modifiers::NONE);
            }
            press(&mut w, "ribbon.Home.LineColorGallery");
            hover(&mut w, "menu.LinePatternGallery");
            shot(&w, "ribbon-dashes");
            key(&mut w, Key::Escape, Modifiers::NONE);
            run_command(&mut w, "window.pane", json!({"pane": "drawing_explorer", "shown": true}));
            run_command(&mut w, "master.edit", json!({ "master": dots }));
            w.rest();
            shot(&w, "edit-shape");
        }
    }
}
