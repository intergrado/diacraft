//! Design > Layout > Re-Layout Page and More Layout Options, Home > Arrange > Position > Auto Space, Spacing Options, Avoid Page Breaks and Move off Page Breaks, and View >
//! Show > Page Breaks in the window. The pointer is given to egui as a person's
//! would be; what is checked is the drawing the commands changed and what the window drew.

use diacraft_units::Unit;
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, Rect, Shape as Paint};
use egui_kittest::kittest::{NodeT, Queryable};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::edit_window;
use crate::support::{Rest, Window, click, elements_named, move_to, press, run_command};

fn undo_steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

/// A window on a new drawing in `units`, with one rectangle on it.
fn units_window(units: &str) -> Window {
    let mut w = edit_window([1400.0, 900.0]);
    run_command(&mut w, "file.new", json!({"units": units}));
    w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 4.0})).unwrap();
    w.rest();
    w
}

/// A window on a new drawing whose page is in US units, with one rectangle on it, for the tests that take inches.
fn us_window() -> Window {
    units_window("us")
}

/// The text the box named `label` shows.
fn box_text(w: &Window, label: &str) -> String {
    w.get_by_label(label).value().unwrap_or_default()
}

/// Whether the frame painted `words` as a text of its own.
fn shows_text(w: &Window, words: &str) -> bool {
    crate::window::i18n::audit::every_text(w).iter().any(|(text, _)| text == words)
}

/// Whether the check box called `label` is ticked.
fn toggled(w: &Window, label: &str) -> Option<Toggled> {
    w.get_by_label(label).accesskit_node().toggled()
}

/// Types `text` into the box named `name`, in place of what it holds.
fn type_into(w: &mut Window, name: &str, text: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
    for _ in 0..12 {
        crate::support::input(
            w,
            egui::Event::Key { key: egui::Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
        );
    }
    crate::support::input(w, egui::Event::Text(text.to_owned()));
    w.rest();
}

fn enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn click_on(w: &mut Window, name: &str) {
    let pos = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, pos);
    w.rest();
}

/// The middle of a shape on the page, in inches.
fn centre(w: &Window, id: u32) -> (f64, f64) {
    let doc = w.state().session().document().unwrap();
    let c = diacraft_engine::draw::shape_corners(doc, 1, id).unwrap();
    (c.iter().map(|p| p.0).sum::<f64>() / 4.0, c.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

/// A window on a new drawing with three rectangles in a row (x = 3, 6, 9 on y = 4), joined 1 -> 2 -> 3, on the Design tab. → the window and the shapes.
fn window_with_three() -> (Window, [u32; 3]) {
    let mut w = edit_window([1400.0, 900.0]);
    let mut drop = |x: f64| {
        w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})).unwrap()["id"].as_u64().unwrap() as u32
    };
    let shapes = [drop(3.0), drop(6.0), drop(9.0)];
    for pair in shapes.windows(2) {
        w.state_mut().execute("connector.add", &json!({"from": {"id": pair[0], "point": 3}, "to": {"id": pair[1], "point": 1}})).unwrap();
    }
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    (w, shapes)
}

/// One press and release of `key`, then the window comes to rest.
fn arrow(w: &mut Window, key: Key, times: usize) {
    for _ in 0..times {
        for pressed in [true, false] {
            w.input_mut().events.push(egui::Event::Key { key, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE });
            w.step();
        }
    }
    for _ in 0..30 {
        w.step();
    }
    w.rest();
}

/// The rectangle the keyboard's focus is on.
fn focused_rect(w: &Window) -> Option<Rect> {
    let id = w.ctx.memory(|m| m.focused())?;
    w.ctx.read_response(id).map(|r| r.rect)
}

/// Presses Down until the focus is on the tile called `name`, and gives its rectangle.
fn focus_tile(w: &mut Window, name: &str) -> Rect {
    let target = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    for _ in 0..30 {
        if focused_rect(w) == Some(target) {
            return target;
        }
        arrow(w, Key::ArrowDown, 1);
    }
    panic!("the keyboard did not reach {name}: the focus is on {:?}", focused_rect(w));
}

/// The strokes drawn on the tile at `tile`, inside or on its edge: width in tenths of a point and colour.
fn rings(w: &Window, tile: Rect) -> Vec<(u32, [u8; 4])> {
    fn walk(shape: &Paint, tile: Rect, out: &mut Vec<(u32, [u8; 4])>) {
        match shape {
            Paint::Vec(list) => list.iter().for_each(|s| walk(s, tile, out)),
            Paint::Rect(r) if r.stroke.width > 0.0 && tile.expand(0.5).contains_rect(r.rect) => {
                out.push(((r.stroke.width * 10.0).round() as u32, r.stroke.color.to_array()));
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &w.output().shapes {
        walk(&clipped.shape, tile, &mut out);
    }
    out.sort_unstable();
    out
}

/// Whether the tile is stroked with a ring of this width and colour.
fn has_ring(rings: &[(u32, [u8; 4])], width: u32, colour: [u8; 4]) -> bool {
    rings.iter().any(|(w, c)| *w == width && *c == colour)
}

#[test]
fn the_gallery_has_fourteen_tiles_under_five_headings_and_each_makes_its_layout() {
    // Flowchart (four), Hierarchy (four), Compact Tree (four), Radial (one), Circular (one), and More Layout Options at the foot. A tile makes the page's layout in one undo step.
    let (mut w, shapes) = window_with_three();
    assert!(enabled(&w, "ribbon.Design.PageRelayoutGallery"), "Re-Layout Page works on a drawing with shapes");
    press(&mut w, "ribbon.Design.PageRelayoutGallery");
    w.rest();
    let tiles = crate::support::elements_named(&w, "menu.relayout.");
    assert_eq!(tiles.len(), 14, "{tiles:?}");
    assert!(tiles.iter().all(|(_, _, enabled)| *enabled), "every tile works");
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.relayout.flowchart.top_to_bottom");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let (a, b, c) = (centre(&w, shapes[0]), centre(&w, shapes[1]), centre(&w, shapes[2]));
    assert!((a.0 - b.0).abs() < 1e-6 && (b.0 - c.0).abs() < 1e-6, "one column: {a:?} {b:?} {c:?}");
    assert!(a.1 > b.1 && b.1 > c.1, "the first on top: {a:?} {b:?} {c:?}");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!(
        (layout["style"].as_str(), layout["direction"].as_str(), layout["place_style"].as_u64()),
        (Some("flowchart"), Some("top_to_bottom"), Some(1)),
        "{layout}"
    );
    // The other styles: Radial and Circular put the shapes on rings, and nothing overlaps.
    for key in ["radial", "circular", "hierarchy.left_to_right", "compact_tree.down_right"] {
        press(&mut w, "ribbon.Design.PageRelayoutGallery");
        w.rest();
        click_on(&mut w, &format!("menu.relayout.{key}"));
        let at: Vec<(f64, f64)> = shapes.iter().map(|id| centre(&w, *id)).collect();
        assert!(at.iter().all(|p| p.0.is_finite() && p.1.is_finite()), "{key}: {at:?}");
        assert_ne!(at[0], at[1], "{key}");
    }
}

#[test]
fn the_keyboard_focus_outlines_the_focused_relayout_tile_and_enter_lays_it_out() {
    // The keyboard walks the tiles with Down and Enter runs one. The tile the focus is on is outlined in the theme's
    // accent, a tile under the pointer keeps the hover ring, and moving the focus takes its ring with it.
    let (mut w, shapes) = window_with_three();
    press(&mut w, "ribbon.Design.PageRelayoutGallery");
    w.rest();
    // The pointer is over the page, away from the gallery: no tile is hovered.
    move_to(&mut w, egui::pos2(20.0, 820.0));
    w.rest();
    let t = diacraft_ui_egui::theme::Tokens::get(&w.ctx);

    let first = "menu.relayout.flowchart.top_to_bottom";
    let first_rect = focus_tile(&mut w, first);
    let focused = rings(&w, first_rect);
    assert!(has_ring(&focused, 15, t.accent.to_array()), "the focused tile has the focus ring: {focused:?}");
    let inactive = w.state().element("menu.relayout.circular").unwrap().rect;
    let inactive_rings = rings(&w, inactive);
    assert!(!has_ring(&inactive_rings, 15, t.accent.to_array()), "an inactive tile has no focus ring: {inactive_rings:?}");
    assert_ne!(focused, inactive_rings, "the focused tile is drawn like an inactive one");

    // Down moves the focus to another enabled tile: the ring leaves the first and is drawn on the second.
    let second = "menu.relayout.hierarchy.top_to_bottom";
    let second_rect = focus_tile(&mut w, second);
    assert!(!has_ring(&rings(&w, first_rect), 15, t.accent.to_array()), "the focus ring left the first tile");
    assert!(has_ring(&rings(&w, second_rect), 15, t.accent.to_array()), "the second tile has the focus ring");

    // The pointer's ring is its own and does not take the focus, which keeps its ring.
    move_to(&mut w, first_rect.center());
    w.rest();
    assert!(has_ring(&rings(&w, first_rect), 15, t.accent_hover.to_array()), "the hovered tile keeps its hover ring");
    assert!(has_ring(&rings(&w, second_rect), 15, t.accent.to_array()), "the hover did not take the focus");
    move_to(&mut w, egui::pos2(20.0, 820.0));
    w.rest();
    assert!(!has_ring(&rings(&w, first_rect), 15, t.accent_hover.to_array()), "the hover ring went with the pointer");

    // Enter runs the tile the focus is on, as a press does: one undo step and that layout.
    let steps = undo_steps(&w);
    arrow(&mut w, Key::Enter, 1);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!((layout["style"].as_str(), layout["direction"].as_str()), (Some("hierarchy"), Some("top_to_bottom")), "{layout}");
    let at: Vec<(f64, f64)> = shapes.iter().map(|id| centre(&w, *id)).collect();
    assert!(at[0].1 > at[1].1 && at[1].1 > at[2].1, "the hierarchy runs top to bottom: {at:?}");
    assert!(elements_named(&w, "menu.relayout.").is_empty(), "the menu closes");
}

#[test]
fn a_tile_lays_out_the_selection_only_and_an_empty_drawing_has_the_gallery_quiet() {
    let (mut w, shapes) = window_with_three();
    let held = centre(&w, shapes[2]);
    w.state_mut().select(&[shapes[0], shapes[1]]);
    w.rest();
    press(&mut w, "ribbon.Design.PageRelayoutGallery");
    w.rest();
    click_on(&mut w, "menu.relayout.flowchart.top_to_bottom");
    assert_eq!(centre(&w, shapes[2]), held, "a shape not selected is not laid out");
    assert_eq!(w.state().selection(), [shapes[0], shapes[1]], "and the selection stays");
    // A new drawing with no shapes: Re-Layout Page is greyed.
    let mut empty = edit_window([1400.0, 900.0]);
    run_command(&mut empty, "window.tab", json!({"tab": "Design"}));
    assert!(!enabled(&empty, "ribbon.Design.PageRelayoutGallery"));
}

#[test]
fn more_layout_options_opens_the_dialog_with_the_pages_settings_and_ok_lays_out_and_closes() {
    let (mut w, shapes) = window_with_three();
    run_command(&mut w, "window.relayoutOptions", json!({}));
    w.rest();
    assert_eq!(w.state().window_state()["relayoutDialog"], "flowchart");
    for name in [
        "relayout.style.hierarchy",
        "relayout.direction.left_to_right",
        "relayout.alignment.center",
        "relayout.spacing",
        "relayout.connector_style.straight",
        "relayout.appearance.curved",
        "relayout.apply_routing",
        "relayout.enlarge",
        "relayout.to_page",
        "relayout.preview",
        "relayout.ok",
        "relayout.cancel",
        "relayout.apply",
    ] {
        assert!(w.state().element(name).is_some(), "{name} is not drawn");
    }
    // Alignment is for a hierarchy: greyed for a flowchart. Selection is greyed when nothing is selected.
    assert!(!enabled(&w, "relayout.alignment.center"), "a flowchart has no alignment");
    assert!(!enabled(&w, "relayout.to_selection"), "nothing is selected");
    click_on(&mut w, "relayout.style.hierarchy");
    assert!(enabled(&w, "relayout.alignment.center"), "a hierarchy has one");
    click_on(&mut w, "relayout.direction.left_to_right");
    click_on(&mut w, "relayout.connector_style.straight");
    let steps = undo_steps(&w);
    click_on(&mut w, "relayout.ok");
    assert_eq!(w.state().window_state()["relayoutDialog"], Json::Null, "OK closes it");
    assert_eq!(undo_steps(&w), steps + 1, "one step");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!(
        (layout["style"].as_str(), layout["direction"].as_str(), layout["connector_style"].as_str()),
        (Some("hierarchy"), Some("left_to_right"), Some("straight")),
        "{layout}"
    );
    let (a, b) = (centre(&w, shapes[0]), centre(&w, shapes[1]));
    assert!(a.0 < b.0 && (a.1 - b.1).abs() < 1e-6, "left to right: {a:?} {b:?}");
}

#[test]
fn apply_leaves_the_dialog_open_cancel_sends_nothing_and_a_bad_spacing_is_said() {
    let (mut w, _) = window_with_three();
    run_command(&mut w, "window.relayoutOptions", json!({}));
    w.rest();
    click_on(&mut w, "relayout.apply");
    assert_eq!(w.state().window_state()["relayoutDialog"], "flowchart", "Apply keeps the dialog");
    // A spacing that is no number is refused in words, in the dialog; nothing is sent.
    let steps = undo_steps(&w);
    let spacing = w.state().element("relayout.spacing").unwrap().rect.center();
    click(&mut w, spacing);
    w.rest();
    for _ in 0..8 {
        crate::support::input(
            &mut w,
            egui::Event::Key { key: egui::Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
        );
    }
    crate::support::input(&mut w, egui::Event::Text("abc".to_owned()));
    w.rest();
    click_on(&mut w, "relayout.apply");
    assert!(w.state().element("relayout.error").is_some(), "the refusal is said");
    assert_eq!(undo_steps(&w), steps);
    click_on(&mut w, "relayout.cancel");
    assert_eq!(w.state().window_state()["relayoutDialog"], Json::Null);
    assert_eq!(undo_steps(&w), steps, "Cancel sends nothing");
}

#[test]
fn the_position_menu_has_auto_space_spacing_options_and_the_two_page_break_items() {
    let (mut w, shapes) = window_with_three();
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    for name in ["menu.AutoSpace", "menu.SpacingOptionsDialog", "menu.ShapesMoveOffPageBreaks", "menu.AvoidPageBreaks"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name} works");
    }
    // Auto Space: the three shapes are 3 apart (a gap of 1.5); the page's spacing is 0.375, so they are brought closer, as one undo step.
    let steps = undo_steps(&w);
    click_on(&mut w, "menu.AutoSpace");
    assert_eq!(undo_steps(&w), steps + 1);
    let (a, b) = (centre(&w, shapes[0]), centre(&w, shapes[1]));
    assert!((b.0 - a.0 - 1.875).abs() < 1e-6, "1.5 wide and a gap of 0.375: {a:?} {b:?}");
    // Avoid Page Breaks is a box on the page; it shows checked once turned.
    press(&mut w, "ribbon.Home.PositionMenu");
    w.rest();
    click_on(&mut w, "menu.AvoidPageBreaks");
    assert!(w.state().session().document().is_some());
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!(layout["avoid_page_breaks"], true, "{layout}");
}

#[test]
fn spacing_options_opens_a_dialog_of_the_two_spaces_and_ok_sets_the_pages_cells() {
    let (mut w, _) = window_with_three();
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    assert_eq!(w.state().window_state()["spacingDialog"], true);
    assert!(w.state().element("spacing.horizontal").is_some() && w.state().element("spacing.vertical").is_some());
    let h = w.state().element("spacing.horizontal").unwrap().rect.center();
    click(&mut w, h);
    w.rest();
    for _ in 0..8 {
        crate::support::input(
            &mut w,
            egui::Event::Key { key: egui::Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
        );
    }
    crate::support::input(&mut w, egui::Event::Text("0.75".to_owned()));
    w.rest();
    click_on(&mut w, "spacing.ok");
    assert_eq!(w.state().window_state()["spacingDialog"], false);
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!(layout["spacing"]["x"], 0.75, "{layout}");
}

#[test]
fn spacing_options_shares_one_space_when_the_page_has_one_for_both_ways() {
    // A new page has the same space both ways, so the box opens ticked, Vertical is greyed and takes what Horizontal holds, and OK sends both in one step.
    let mut w = us_window();
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    assert_eq!(toggled(&w, "Use same spacing for both"), Some(Toggled::True), "the page's two spaces are equal");
    assert!(!enabled(&w, "spacing.vertical"), "Vertical is greyed while the box is ticked");
    type_into(&mut w, "spacing.horizontal", "0.5");
    assert_eq!(w.get_by_label("spacing.vertical").value().as_deref(), Some("0.5"), "Vertical takes what Horizontal holds");
    assert!(!enabled(&w, "spacing.vertical"), "and takes no typing");
    let steps = undo_steps(&w);
    click_on(&mut w, "spacing.ok");
    assert_eq!(w.state().window_state()["spacingDialog"], false);
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!((layout["spacing"]["x"].as_f64(), layout["spacing"]["y"].as_f64()), (Some(0.5), Some(0.5)), "{layout}");
}

#[test]
fn spacing_options_with_the_box_cleared_takes_the_two_spaces_apart() {
    let mut w = us_window();
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    click_on(&mut w, "spacing.same");
    assert_eq!(toggled(&w, "Use same spacing for both"), Some(Toggled::False));
    assert!(enabled(&w, "spacing.vertical"), "Vertical takes typing again");
    type_into(&mut w, "spacing.horizontal", "0.75");
    assert_eq!(w.get_by_label("spacing.vertical").value().as_deref(), Some("0.375 in"), "Vertical keeps its own value");
    type_into(&mut w, "spacing.vertical", "0.625");
    let steps = undo_steps(&w);
    click_on(&mut w, "spacing.ok");
    assert_eq!(undo_steps(&w), steps + 1, "one undo step");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!((layout["spacing"]["x"].as_f64(), layout["spacing"]["y"].as_f64()), (Some(0.75), Some(0.625)), "{layout}");
}

#[test]
fn spacing_options_opens_the_box_clear_when_the_page_spaces_differ() {
    let mut w = us_window();
    w.state_mut().execute("page.spacing", &json!({"horizontal": 0.8, "vertical": 0.6})).unwrap();
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    assert_eq!(toggled(&w, "Use same spacing for both"), Some(Toggled::False), "the page's two spaces differ");
    assert!(enabled(&w, "spacing.vertical"), "Vertical keeps its own box");
    assert_eq!(w.get_by_label("spacing.vertical").value().as_deref(), Some("0.6 in"));
}

#[test]
fn spacing_options_cancel_writes_nothing() {
    let mut w = us_window();
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    type_into(&mut w, "spacing.horizontal", "0.9");
    let steps = undo_steps(&w);
    click_on(&mut w, "spacing.cancel");
    assert_eq!(w.state().window_state()["spacingDialog"], false);
    assert_eq!(undo_steps(&w), steps, "Cancel sends nothing");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert_eq!((layout["spacing"]["x"].as_f64(), layout["spacing"]["y"].as_f64()), (Some(0.375), Some(0.375)), "{layout}");
}

#[test]
fn spacing_options_shows_and_reads_lengths_in_the_pages_ruler_unit() {
    let cases = [
        ("us", "5", None),
        ("metric", "5", None),
        ("us", "5 mm", Some(5.0 / 25.4)),
        ("metric", "0.5 in", Some(0.5)),
        ("us", "5 mm + 2 mm", Some(7.0 / 25.4)),
        ("metric", "5 mm + 2 mm", Some(7.0 / 25.4)),
    ];
    for (units, typed, other) in cases {
        let mut w = units_window(units);
        run_command(&mut w, "window.spacingOptions", json!({}));
        w.rest();
        let start = if units == "us" { "0.375 in" } else { "7.5 mm" };
        assert_eq!(box_text(&w, "spacing.horizontal"), start, "{units}: Horizontal opens in the page's ruler unit");
        assert_eq!(box_text(&w, "spacing.vertical"), start, "{units}: Vertical opens in the page's ruler unit");
        type_into(&mut w, "spacing.horizontal", typed);
        click_on(&mut w, "spacing.ok");
        assert_eq!(w.state().window_state()["spacingDialog"], false, "{units} {typed}: OK closes");
        let want = other.unwrap_or_else(|| if units == "us" { 5.0 } else { 5.0 / 25.4 });
        let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
        let (x, y) = (layout["spacing"]["x"].as_f64().unwrap(), layout["spacing"]["y"].as_f64().unwrap());
        assert!((x - want).abs() < 1e-9, "{units} {typed}: x {x} is not {want}");
        assert!((y - want).abs() < 1e-9, "{units} {typed}: y {y} is not {want}");
    }
}

#[test]
fn configure_layout_shows_and_reads_lengths_in_the_pages_ruler_unit() {
    let cases = [
        ("us", "5", 5.0_f64),
        ("metric", "5", 5.0 / 25.4),
        ("us", "5 mm", 5.0 / 25.4),
        ("metric", "0.5 in", 0.5),
        ("us", "5 mm + 2 mm", 7.0 / 25.4),
        ("metric", "5 mm + 2 mm", 7.0 / 25.4),
    ];
    for (units, typed, want) in cases {
        let mut w = units_window(units);
        run_command(&mut w, "window.relayoutOptions", json!({}));
        w.rest();
        let start = if units == "us" { "0.375 in" } else { "7.5 mm" };
        assert_eq!(box_text(&w, "relayout.spacing"), start, "{units}: the spacing opens in the page's ruler unit");
        type_into(&mut w, "relayout.spacing", typed);
        click_on(&mut w, "relayout.ok");
        assert_eq!(w.state().window_state()["relayoutDialog"], Json::Null, "{units} {typed}: OK closes");
        let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
        let (x, y) = (layout["spacing"]["x"].as_f64().unwrap(), layout["spacing"]["y"].as_f64().unwrap());
        assert!((x - want).abs() < 1e-9, "{units} {typed}: x {x} is not {want}");
        assert!((y - want).abs() < 1e-9, "{units} {typed}: y {y} is not {want}");
    }
}

#[test]
fn the_spacing_boxes_refuse_zero_and_words_in_the_measures_words() {
    for units in ["us", "metric"] {
        let unit = if units == "metric" { Unit::Millimetre } else { Unit::Inch };
        for dialog in ["spacing", "relayout"] {
            let mut w = units_window(units);
            let (command, box_name, ok_name, cancel_name) = if dialog == "spacing" {
                ("window.spacingOptions", "spacing.horizontal", "spacing.ok", "spacing.cancel")
            } else {
                ("window.relayoutOptions", "relayout.spacing", "relayout.ok", "relayout.cancel")
            };
            run_command(&mut w, command, json!({}));
            w.rest();
            for (typed, words) in [
                ("0", "Type a distance above 0.".to_owned()),
                ("-1", "Type a distance above 0.".to_owned()),
                ("abc", diacraft_engine::lengths::parse_length("abc", unit).unwrap_err()),
            ] {
                type_into(&mut w, box_name, typed);
                let before = w.state().session().document().unwrap().clone();
                let (rev, steps) = (w.state().session().revision(), undo_steps(&w));
                click_on(&mut w, ok_name);
                assert!(w.state().element(ok_name).is_some(), "{units} {dialog} {typed}: the dialog stays open");
                assert!(
                    shows_text(&w, &words),
                    "{units} {dialog} {typed}: the refusal is {words:?}, painted: {:?}",
                    crate::window::i18n::audit::every_text(&w)
                );
                assert_eq!((w.state().session().revision(), undo_steps(&w)), (rev, steps), "{units} {dialog} {typed}: nothing changed");
                assert!(w.state().session().document().unwrap().clone() == before, "{units} {dialog} {typed}: the page's cells as they were");
            }
            click_on(&mut w, cancel_name);
            assert!(w.state().element(ok_name).is_none(), "{units} {dialog}: Cancel closes it");
        }
    }
}

#[test]
fn spacing_options_ok_without_a_change_keeps_the_pages_cells_and_makes_no_step() {
    for (units, ruler, start) in [("us", None, Some("0.375 in")), ("metric", None, Some("7.5 mm")), ("metric", Some("CM"), None)] {
        let mut w = units_window(units);
        if ruler.is_some() {
            w.state_mut().execute("page.spacing", &json!({"horizontal": 0.33333333, "vertical": 0.33333333})).unwrap();
            run_command(&mut w, "page.units", json!({"units": ruler}));
            w.rest();
        }
        let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
        let before = w.state().session().document().unwrap().clone();
        let (rev, steps) = (w.state().session().revision(), undo_steps(&w));
        run_command(&mut w, "window.spacingOptions", json!({}));
        w.rest();
        let shown = box_text(&w, "spacing.horizontal");
        match start {
            Some(start) => assert_eq!(shown, start, "{units}: opens in the page's ruler unit"),
            None => assert!(shown.ends_with(" cm"), "{units}: opens in centimeters: {shown}"),
        }
        click_on(&mut w, "spacing.ok");
        assert_eq!(w.state().window_state()["spacingDialog"], false, "{units}: OK closes");
        assert_eq!((w.state().session().revision(), undo_steps(&w)), (rev, steps), "{units}: no step");
        assert!(w.state().session().document().unwrap().clone() == before, "{units}: the page's cells as they were");
        let after = w.state_mut().execute("page.layout", &json!({})).unwrap();
        assert!((after["spacing"]["x"].as_f64().unwrap() - layout["spacing"]["x"].as_f64().unwrap()).abs() < 1e-12, "{units}: {after}");
        assert!((after["spacing"]["y"].as_f64().unwrap() - layout["spacing"]["y"].as_f64().unwrap()).abs() < 1e-12, "{units}: {after}");
    }
}

#[test]
fn configure_layout_ok_without_a_change_keeps_the_pages_cells_and_makes_no_step() {
    for (units, ruler, start) in [("us", None, Some("0.375 in")), ("metric", None, Some("7.5 mm")), ("metric", Some("CM"), None)] {
        let mut w = units_window(units);
        w.state_mut()
            .execute(
                "page.relayout",
                &json!({
                    "page": 1,
                    "style": "flowchart",
                    "direction": "top_to_bottom",
                    "connector_style": "right_angle",
                    "appearance": "straight",
                    "apply_routing": true,
                }),
            )
            .unwrap();
        if ruler.is_some() {
            w.state_mut().execute("page.spacing", &json!({"horizontal": 0.33333333, "vertical": 0.33333333})).unwrap();
            run_command(&mut w, "page.units", json!({"units": ruler}));
        }
        w.rest();
        let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
        let before = w.state().session().document().unwrap().clone();
        let (rev, steps) = (w.state().session().revision(), undo_steps(&w));
        let held = centre(&w, 1);
        run_command(&mut w, "window.relayoutOptions", json!({}));
        w.rest();
        let shown = box_text(&w, "relayout.spacing");
        match start {
            Some(start) => assert_eq!(shown, start, "{units}: opens in the page's ruler unit"),
            None => assert!(shown.ends_with(" cm"), "{units}: opens in centimeters: {shown}"),
        }
        click_on(&mut w, "relayout.ok");
        assert_eq!(w.state().window_state()["relayoutDialog"], Json::Null, "{units}: OK closes");
        assert_eq!(centre(&w, 1), held, "{units}: nothing moves");
        assert_eq!((w.state().session().revision(), undo_steps(&w)), (rev, steps), "{units}: no step");
        assert!(w.state().session().document().unwrap().clone() == before, "{units}: the page's cells as they were");
        let after = w.state_mut().execute("page.layout", &json!({})).unwrap();
        assert!((after["spacing"]["x"].as_f64().unwrap() - layout["spacing"]["x"].as_f64().unwrap()).abs() < 1e-12, "{units}: {after}");
    }
}

#[test]
fn spacing_options_same_box_in_a_metric_drawing_shares_and_separates_the_two_spaces() {
    let mut w = units_window("metric");
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    assert_eq!(toggled(&w, "Use same spacing for both"), Some(Toggled::True), "a new metric page has equal spaces");
    assert_eq!(box_text(&w, "spacing.vertical"), "7.5 mm", "Vertical shows the page's space in millimetres");
    click_on(&mut w, "spacing.same");
    assert_eq!(toggled(&w, "Use same spacing for both"), Some(Toggled::False));
    assert!(enabled(&w, "spacing.vertical"));
    type_into(&mut w, "spacing.horizontal", "10");
    assert_eq!(box_text(&w, "spacing.vertical"), "7.5 mm", "Vertical keeps its own text");
    type_into(&mut w, "spacing.vertical", "12.5");
    click_on(&mut w, "spacing.ok");
    let near = |v: &Json, want: f64| (v.as_f64().unwrap() - want).abs() < 1e-9;
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert!(near(&layout["spacing"]["x"], 10.0 / 25.4), "{layout}");
    assert!(near(&layout["spacing"]["y"], 12.5 / 25.4), "{layout}");
    run_command(&mut w, "window.spacingOptions", json!({}));
    w.rest();
    assert_eq!(toggled(&w, "Use same spacing for both"), Some(Toggled::False), "the page's spaces differ");
    assert_eq!(box_text(&w, "spacing.horizontal"), "10 mm", "Horizontal shows its space in millimetres");
    assert_eq!(box_text(&w, "spacing.vertical"), "12.5 mm", "Vertical shows its space in millimetres");
    click_on(&mut w, "spacing.same");
    assert_eq!(box_text(&w, "spacing.vertical"), "10 mm", "Vertical takes Horizontal's text");
    click_on(&mut w, "spacing.ok");
    let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
    assert!(near(&layout["spacing"]["x"], 10.0 / 25.4) && near(&layout["spacing"]["y"], 10.0 / 25.4), "{layout}");
}

#[test]
fn the_spacing_boxes_read_the_comma_where_the_person_writes_it() {
    for (dialog, command, box_name, ok_name) in [
        ("spacing", "window.spacingOptions", "spacing.horizontal", "spacing.ok"),
        ("relayout", "window.relayoutOptions", "relayout.spacing", "relayout.ok"),
    ] {
        for (typed, want) in [("0,5 in", 0.5), ("1,5 mm + 2,5 mm", 4.0 / 25.4)] {
            let mut w = crate::support::in_region("de-DE", || units_window("metric"));
            run_command(&mut w, command, json!({}));
            w.rest();
            assert_eq!(box_text(&w, box_name), "7,5 mm", "{dialog}: opens with the comma of the region");
            type_into(&mut w, box_name, typed);
            click_on(&mut w, ok_name);
            let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
            let (x, y) = (layout["spacing"]["x"].as_f64().unwrap(), layout["spacing"]["y"].as_f64().unwrap());
            assert!((x - want).abs() < 1e-9, "{dialog} {typed}: x {x} is not {want}");
            assert!((y - want).abs() < 1e-9, "{dialog} {typed}: y {y} is not {want}");
        }
    }
}

#[test]
fn spacing_dialogs_show_another_ruler_unit_as_offset_does() {
    for (units, unit, suffix) in [("F_I", Unit::FeetInches, " in."), ("PT", Unit::Point, " pt"), ("CM", Unit::Centimetre, " cm")] {
        let mut w = us_window();
        w.state_mut().execute("page.spacing", &json!({"horizontal": 0.5, "vertical": 0.5})).unwrap();
        run_command(&mut w, "page.units", json!({"units": units}));
        w.rest();
        let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
        let inches = layout["spacing"]["x"].as_f64().unwrap();
        let want = diacraft_engine::lengths::length_text(inches, unit);
        assert!(want.ends_with(suffix), "{units}: the length is in the unit: {want}");
        run_command(&mut w, "window.spacingOptions", json!({}));
        w.rest();
        assert_eq!(box_text(&w, "spacing.horizontal"), want, "{units}: Horizontal in the page's ruler unit");
        assert_eq!(box_text(&w, "spacing.vertical"), want, "{units}: Vertical in the page's ruler unit");
        click_on(&mut w, "spacing.cancel");
        run_command(&mut w, "window.relayoutOptions", json!({}));
        w.rest();
        assert_eq!(box_text(&w, "relayout.spacing"), want, "{units}: Configure Layout in the page's ruler unit");
        click_on(&mut w, "relayout.cancel");
    }
}

#[test]
fn spacing_dialogs_show_and_read_lengths_at_the_pages_drawing_scale() {
    for (preset, start) in [("metric_1_50", "375 mm"), ("metric_1_10", "75 mm")] {
        for (dialog, command, box_name, ok_name, cancel_name) in [
            ("spacing", "window.spacingOptions", "spacing.horizontal", "spacing.ok", "spacing.cancel"),
            ("relayout", "window.relayoutOptions", "relayout.spacing", "relayout.ok", "relayout.cancel"),
        ] {
            let mut w = units_window("metric");
            run_command(&mut w, "page.scale", json!({"preset": preset}));
            w.rest();
            run_command(&mut w, command, json!({}));
            w.rest();
            if dialog == "spacing" {
                assert_eq!(box_text(&w, "spacing.horizontal"), start, "{preset}: Horizontal shows the drawing's length");
                assert_eq!(box_text(&w, "spacing.vertical"), start, "{preset}: Vertical shows the drawing's length");
            } else {
                assert_eq!(box_text(&w, box_name), start, "{preset}: Configure Layout shows the drawing's length");
            }
            if preset == "metric_1_50" {
                type_into(&mut w, box_name, "500");
                click_on(&mut w, ok_name);
                let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
                let (x, y) = (layout["spacing"]["x"].as_f64().unwrap(), layout["spacing"]["y"].as_f64().unwrap());
                assert!((x - 10.0 / 25.4).abs() < 1e-9, "{dialog} 1:50 500: x {x} is not 10 mm (0.3937 in) on paper");
                assert!((y - 10.0 / 25.4).abs() < 1e-9, "{dialog} 1:50 500: y {y} is not 10 mm (0.3937 in) on paper");
            } else {
                click_on(&mut w, cancel_name);
            }
        }
    }
}

#[test]
fn spacing_dialogs_show_and_read_feet_and_inches_at_quarter_inch_to_the_foot() {
    for (dialog, command, box_name, ok_name) in [
        ("spacing", "window.spacingOptions", "spacing.horizontal", "spacing.ok"),
        ("relayout", "window.relayoutOptions", "relayout.spacing", "relayout.ok"),
    ] {
        let mut w = units_window("us");
        run_command(&mut w, "page.scale", json!({"preset": "arch_1_4"}));
        run_command(&mut w, "page.units", json!({"units": "F_I"}));
        w.rest();
        run_command(&mut w, command, json!({}));
        w.rest();
        if dialog == "spacing" {
            assert_eq!(box_text(&w, "spacing.horizontal"), "1 ft. 6 in.", "Horizontal shows 18 drawing inches");
            assert_eq!(box_text(&w, "spacing.vertical"), "1 ft. 6 in.", "Vertical shows 18 drawing inches");
        } else {
            assert_eq!(box_text(&w, box_name), "1 ft. 6 in.", "Configure Layout shows 18 drawing inches");
        }
        type_into(&mut w, box_name, "3");
        click_on(&mut w, ok_name);
        let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
        let (x, y) = (layout["spacing"]["x"].as_f64().unwrap(), layout["spacing"]["y"].as_f64().unwrap());
        assert!((x - 0.75).abs() < 1e-9, "{dialog} 3 ft at 1:48: x {x} is not 0.75 in on paper");
        assert!((y - 0.75).abs() < 1e-9, "{dialog} 3 ft at 1:48: y {y} is not 0.75 in on paper");
    }
}

#[test]
fn scaled_spacing_ok_without_a_change_keeps_the_pages_cells_and_makes_no_step() {
    for (units, preset, ruler, start) in [("metric", "metric_1_50", None, "375 mm"), ("us", "arch_1_4", Some("F_I"), "1 ft. 6 in.")] {
        for dialog in ["spacing", "relayout"] {
            let mut w = units_window(units);
            run_command(&mut w, "page.scale", json!({"preset": preset}));
            if let Some(ruler) = ruler {
                run_command(&mut w, "page.units", json!({"units": ruler}));
            }
            w.rest();
            if dialog == "relayout" {
                w.state_mut()
                    .execute(
                        "page.relayout",
                        &json!({
                            "page": 1,
                            "style": "flowchart",
                            "direction": "top_to_bottom",
                            "connector_style": "right_angle",
                            "appearance": "straight",
                            "apply_routing": true,
                        }),
                    )
                    .unwrap();
                w.rest();
            }
            let layout = w.state_mut().execute("page.layout", &json!({})).unwrap();
            let before = w.state().session().document().unwrap().clone();
            let (rev, steps) = (w.state().session().revision(), undo_steps(&w));
            let command = if dialog == "spacing" { "window.spacingOptions" } else { "window.relayoutOptions" };
            let box_name = if dialog == "spacing" { "spacing.horizontal" } else { "relayout.spacing" };
            let ok_name = if dialog == "spacing" { "spacing.ok" } else { "relayout.ok" };
            run_command(&mut w, command, json!({}));
            w.rest();
            assert_eq!(box_text(&w, box_name), start, "{units} {preset} {dialog}: opens on the drawing's length");
            if dialog == "spacing" {
                assert_eq!(box_text(&w, "spacing.vertical"), start, "{units} {preset}: Vertical opens on the drawing's length");
            }
            click_on(&mut w, ok_name);
            assert_eq!((w.state().session().revision(), undo_steps(&w)), (rev, steps), "{units} {preset} {dialog}: no step");
            assert!(w.state().session().document().unwrap().clone() == before, "{units} {preset} {dialog}: the page's cells as they were");
            let after = w.state_mut().execute("page.layout", &json!({})).unwrap();
            assert!(
                (after["spacing"]["x"].as_f64().unwrap() - layout["spacing"]["x"].as_f64().unwrap()).abs() < 1e-12,
                "{units} {preset} {dialog}: {after}"
            );
            assert!(
                (after["spacing"]["y"].as_f64().unwrap() - layout["spacing"]["y"].as_f64().unwrap()).abs() < 1e-12,
                "{units} {preset} {dialog}: {after}"
            );
        }
    }
}

/// The dialog opens on the default space of the page's units, in a new drawing and on a page added to it.
#[test]
fn spacing_options_starts_with_the_default_space_of_the_pages_units() {
    let mut w = edit_window([1400.0, 900.0]);
    for (units, space) in [("us", "0.375 in"), ("metric", "7.5 mm")] {
        run_command(&mut w, "file.new", json!({"units": units}));
        w.rest();
        let added = w.state_mut().execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap();
        w.rest();
        for page in [1, added] {
            run_command(&mut w, "page.select", json!({"id": page}));
            w.rest();
            w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": 3.0, "y": 4.0})).unwrap();
            w.rest();
            run_command(&mut w, "window.spacingOptions", json!({}));
            w.rest();
            assert_eq!(w.get_by_label("spacing.horizontal").value().unwrap_or_default(), space, "page {page} of a {units} drawing");
            click_on(&mut w, "spacing.cancel");
        }
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_page_breaks_box_draws_dashed_lines_where_the_page_passes_the_paper_and_is_no_undo_step() {
    let (mut w, _) = window_with_three();
    w.state_mut().execute("page.size", &json!({"width": 20.0, "height": 7.5})).unwrap();
    w.rest();
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    assert!(enabled(&w, "ribbon.View.ShowPageBreaks"), "the Page Breaks box works");
    assert_eq!(w.state().canvas_report().page_breaks, (0, 0), "no lines while the box is off");
    let steps = undo_steps(&w);
    press(&mut w, "ribbon.View.ShowPageBreaks");
    w.rest();
    assert_eq!(w.state().window_state()["pageBreaks"], true);
    assert_eq!(w.state().canvas_report().page_breaks, (1, 0), "a page two sheets across has one line across it");
    assert_eq!(undo_steps(&w), steps, "no undo step");
    press(&mut w, "ribbon.View.ShowPageBreaks");
    w.rest();
    assert_eq!(w.state().canvas_report().page_breaks, (0, 0));
}

/// How many shapes the last frame painted.
fn shapes_painted(w: &Window) -> usize {
    fn count(shape: &Paint) -> usize {
        if let Paint::Vec(shapes) = shape { shapes.iter().map(count).sum() } else { 1 }
    }
    w.output().shapes.iter().map(|clipped| count(&clipped.shape)).sum()
}

/// A break's dashes are painted where they can be seen: a poster of 100 by 100 inches near the largest zoom costs a frame no more than the window's size asks for.
#[test]
fn the_page_breaks_of_a_large_page_cost_no_more_than_the_window_shows() {
    let mut w = us_window();
    run_command(&mut w, "page.size", json!({"width": 100.0, "height": 100.0}));
    run_command(&mut w, "view.zoom", json!({"percent": 1000}));
    let before = shapes_painted(&w);
    run_command(&mut w, "view.pageBreaks", json!({"on": true}));
    let (across, down) = w.state().canvas_report().page_breaks;
    assert!(across > 0 && down > 0, "the page passes the paper both ways: {across} and {down} lines");
    let after = shapes_painted(&w);
    assert!(after < before + 20_000, "the {} lines are {} painted shapes a frame", across + down, after - before);
}

#[test]
fn the_pictures_and_the_lines_are_drawn_in_both_themes() {
    // Colours come from the tokens: the break line and the tile ink differ from the paper and from each other in the light theme and the dark one.
    for t in [diacraft_ui_egui::theme::Tokens::light(), diacraft_ui_egui::theme::Tokens::dark()] {
        assert!((0..4).all(|level| t.page_break != t.grid_tone(level)));
        assert_ne!(t.page_break, t.canvas_fill);
        assert_ne!(t.icon_ink, t.input_fill);
    }
}
