//! The Behavior dialog's Connector tab: the tabs a selection has, the lists and what OK writes, and a
//! look through every tab that writes nothing.

use diacraft_engine::Session;
use egui::{Key, Modifiers};
use serde_json::json;

use super::double_click::{dialog, doc, drawing, live, next_undo, ok, open, open_on, plain_box, select, steps};
use super::placement::cell;
use crate::edit::text::editing::{key, legacy_drop};
use crate::support::{Rest, Window, elements_named, press, run_command};

/// The tabs drawn, from the left.
fn tabs(w: &Window) -> Vec<String> {
    let mut found: Vec<(f32, String)> = elements_named(w, "behavior.tab.")
        .into_iter()
        .map(|(name, rect, enabled)| {
            assert!(enabled, "{name} is live");
            (rect.left(), name.trim_start_matches("behavior.tab.").to_owned())
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, name)| name).collect()
}

/// A connector has four tabs in the order Behavior, Double-Click, Connector, Placement; a box, and a box with a connector, have three.
#[test]
fn a_connector_has_four_tabs_and_a_box_three() {
    let (mut w, a, _, c, _) = drawing();
    for (ids, want) in [
        (vec![c], vec!["behavior", "double_click", "connector", "placement"]),
        (vec![a], vec!["behavior", "double_click", "placement"]),
        (vec![a, c], vec!["behavior", "double_click", "placement"]),
    ] {
        select(&mut w, &ids);
        open(&mut w);
        assert_eq!(tabs(&w), want, "{ids:?}");
        assert_eq!(dialog(&w)["tab"], json!("behavior"), "the dialog opens on the Behavior tab");
        press(&mut w, "behavior.cancel");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

/// The Connector tab reads the page default, the Direction waits for a style that takes one, and OK writes each list's cell in one step.
#[test]
fn the_connector_tab_writes_its_lists_in_one_step() {
    let (mut w, _, _, c, _) = drawing();
    let before = steps(&w);
    open_on(&mut w, &[c], "connector");
    let shown = dialog(&w)["choices"].clone();
    assert_eq!(
        ["route_style", "appearance", "reroute", "jump_add", "jump_style"].map(|k| shown[k].as_str().unwrap_or("?").to_owned()),
        ["page_default", "page_default", "freely", "as_page", "page_default"]
    );
    assert!(!live(&w, "behavior.list.direction"), "Page Default takes no direction");
    press(&mut w, "behavior.list.route_style");
    press(&mut w, "behavior.list.route_style.org_chart");
    assert!(live(&w, "behavior.list.direction"));
    assert_eq!(dialog(&w)["choices"]["direction"], json!("top_to_bottom"));
    for (list, word) in [("appearance", "curved"), ("reroute", "never"), ("jump_add", "always"), ("jump_style", "gap")] {
        press(&mut w, &format!("behavior.list.{list}"));
        press(&mut w, &format!("behavior.list.{list}.{word}"));
    }
    ok(&mut w);
    let cells = ["ShapeRouteStyle", "ConLineRouteExt", "ConFixedCode", "ConLineJumpCode", "ConLineJumpStyle"];
    assert_eq!(cells.map(|name| cell(&w, c, name)), [3.0, 2.0, 2.0, 2.0, 2.0]);
    assert_eq!((steps(&w), next_undo(&w).as_deref()), (before + 1, Some("Behavior Properties")));
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(cells.map(|name| cell(&w, c, name)), [0.0; 5], "one Undo takes it all back");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn one_ok_over_three_tabs_is_one_step() {
    let (mut w, _, _, c, _) = drawing();
    let before = steps(&w);
    open_on(&mut w, &[c], "behavior");
    press(&mut w, "behavior.box.non_printing");
    press(&mut w, "behavior.tab.double_click");
    press(&mut w, "behavior.choice.double_click.nothing");
    press(&mut w, "behavior.tab.connector");
    press(&mut w, "behavior.list.reroute");
    press(&mut w, "behavior.list.reroute.never");
    ok(&mut w);
    assert_eq!((cell(&w, c, "NonPrinting"), cell(&w, c, "ConFixedCode")), (1.0, 2.0));
    assert_eq!(steps(&w), before + 1);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!((cell(&w, c, "NonPrinting"), cell(&w, c, "ConFixedCode")), (0.0, 0.0));
}

#[test]
fn a_look_through_every_tab_writes_nothing() {
    let (mut w, a, _, c, _) = drawing();
    for id in [a, c] {
        let before = (steps(&w), doc(&w).clone());
        select(&mut w, &[id]);
        open(&mut w);
        for tab in tabs(&w) {
            press(&mut w, &format!("behavior.tab.{tab}"));
        }
        ok(&mut w);
        assert_eq!((steps(&w), doc(&w).clone()), before, "shape {id}");
    }
    open_on(&mut w, &[a], "placement");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog(&w).is_null(), "Escape closes it");
}

/// Pictures of each tab in the light and the dark look, written to the folder `BEHAVIOR_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Behavior dialog's tabs to BEHAVIOR_SHOTS, for a person to look at"]
fn a_look_at_the_tabs() {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let dir = std::path::PathBuf::from(std::env::var_os("BEHAVIOR_SHOTS").expect("BEHAVIOR_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for theme in ["light", "dark"] {
        let textures = Textures::default();
        let app =
            diacraft_ui_egui::DiacraftApp::new(Session::isolated(), None).with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
        let mut w = crate::support::fast_window_with(app, [1100.0, 860.0], textures.clone());
        w.rest();
        run_command(&mut w, "file.new", json!({}));
        run_command(&mut w, "window.theme", json!({"theme": theme}));
        run_command(&mut w, "view.zoom", json!({"percent": 100}));
        let a = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
        let b = legacy_drop(&mut w, "rectangle", 8.0, 6.0);
        let made = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
        let c = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let lone = plain_box(&mut w, 3.0, 2.0);
        let held = plain_box(&mut w, 8.0, 2.0);
        run_command(&mut w, "sheet.set_cell", json!({"id": held, "cell": "Width", "formula": "GUARD(1.5 in)"}));
        let made = w.state_mut().execute("shape.drop", &json!({"master": "walls-shell-structure.wall", "page": 1, "x": 4.0, "y": 8.0})).unwrap();
        let wall = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        w.rest();
        let shot = |w: &Window, name: &str| save_png(&dir.join(format!("{theme}-{name}.png")), paint(w, &textures));
        for (id, tab, name) in [
            (lone, "behavior", "behavior"),
            (held, "behavior", "behavior-of-a-guarded-box"),
            (wall, "behavior", "behavior-of-a-wall"),
            (c, "behavior", "behavior-of-a-connector"),
            (a, "double_click", "double-click"),
            (lone, "placement", "placement"),
            (c, "connector", "connector"),
            (c, "placement", "placement-of-a-connector"),
        ] {
            open_on(&mut w, &[id], tab);
            shot(&w, name);
            press(&mut w, "behavior.cancel");
        }
        run_command(&mut w, "page.add", json!({"name": "Plans"}));
        open_on(&mut w, &[a], "double_click");
        press(&mut w, "behavior.choice.double_click.page");
        press(&mut w, "behavior.list.goto_page");
        press(&mut w, "behavior.list.goto_page.Plans");
        shot(&w, "double-click-go-to-page");
        press(&mut w, "behavior.cancel");
        open_on(&mut w, &[c], "connector");
        press(&mut w, "behavior.list.route_style");
        shot(&w, "connector-style-list");
        key(&mut w, Key::Escape, Modifiers::NONE);
        press(&mut w, "behavior.cancel");
        // A narrow window: the captions wrap and the lists narrow.
        w.set_size(egui::vec2(420.0, 760.0));
        w.rest();
        for (id, tab, name) in [(lone, "placement", "placement-narrow"), (c, "connector", "connector-narrow")] {
            open_on(&mut w, &[id], tab);
            shot(&w, name);
            press(&mut w, "behavior.cancel");
        }
        assert_eq!(w.state().ui_panics(), 0);
    }
}
