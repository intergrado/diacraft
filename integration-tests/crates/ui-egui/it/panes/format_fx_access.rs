//! What a screen reader hears of Format Shape's colour boxes, the keyboard's way to each section of the pane, and the icons of the Effects menu.
//! Keys are given to egui as a person's would be, and what is checked is what the window told the accessibility tree and painted.

use egui::accesskit::Role;
use egui::{Key, Modifiers, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::json;

use diacraft_ui_egui::icons::{Badge, Icon};
use diacraft_ui_egui::ribbon::spec::{Ctl, tab_by_label};
use diacraft_ui_egui::theme::Tokens;

use crate::edit::text::editing::{drag_tile_to, edit_window, key};
use crate::panes::formatfx::click_on;
use crate::support::{Rest, Window, run_command};

/// Tall enough that the whole pane is on view.
const TALL: [f32; 2] = [1280.0, 1700.0];

/// A rectangle dropped and selected, with the Format Shape pane open.
fn window_with_a_shape() -> Window {
    let mut w = edit_window(TALL);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    w.rest();
    w
}

fn area(w: &Window, name: &str) -> Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

/// The words a screen reader hears for the button drawn at the pane's element `name`.
fn spoken(w: &Window, name: &str) -> String {
    let at = area(w, name).center();
    let found: Vec<String> = w
        .query_all(By::new().role(Role::Button))
        .filter(|node| node.rect().center().distance(at) < 1.0)
        .filter_map(|node| node.accesskit_node().label())
        .collect();
    assert_eq!(found.len(), 1, "one button at {name}: {found:?}");
    found.concat()
}

// ---- the colour boxes ------------------------------------------------------------------------------------------------------------------

#[test]
fn every_colour_box_says_what_it_is_for_in_each_state_of_the_pane() {
    let mut w = window_with_a_shape();
    // What is pressed to bring the pane to the state, the box, the parameter its choice is sent as and what a screen reader says.
    let table: [(&[&str], &str, &str, &str); 11] = [
        (&[], "pane.format.fill.colour", "fill", "Fill color"),
        (&[], "pane.format.line.colour", "line", "Line color"),
        (&["pane.format.fill.pattern"], "pane.format.fill.colour", "fill", "Pattern foreground"),
        (&[], "pane.format.fill.background", "fill_background", "Pattern background"),
        (&["pane.format.fill.gradient"], "pane.format.fill.gradient.stop.colour", "stop_color", "Color of gradient stop 1"),
        (&["pane.format.fill.gradient.stop.1"], "pane.format.fill.gradient.stop.colour", "stop_color", "Color of gradient stop 2"),
        (
            &["pane.format.line.gradient", "pane.format.line.gradient.stop.1"],
            "pane.format.line.gradient.stop.colour",
            "line_stop_color",
            "Color of line gradient stop 2",
        ),
        (&["pane.format.tab.effects"], "pane.format.shadow.colour", "shadow_color", "Shadow color"),
        (&["pane.format.effects.2"], "pane.format.glow.colour", "glow_colour", "Glow color"),
        (&["pane.format.effects.4"], "pane.format.bevel.depth.colour", "depth_colour", "Depth color"),
        (&[], "pane.format.bevel.contour.colour", "contour_colour", "Contour color"),
    ];
    let mut wrong = Vec::new();
    for (presses, name, parameter, words) in table {
        for press in presses {
            click_on(&mut w, press);
        }
        let heard = spoken(&w, name);
        if heard != words || heard.contains('_') || heard == parameter {
            wrong.push(format!("{name} ({parameter}) says `{heard}`, not `{words}`"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the keyboard ----------------------------------------------------------------------------------------------------------------------

/// The rectangle of the control that has the keyboard.
fn focused_rect(w: &Window) -> Option<Rect> {
    let id = w.ctx.memory(|m| m.focused())?;
    w.ctx.read_response(id).map(|r| r.rect)
}

/// Presses Tab until the keyboard is on the control drawn at the element `name`.
fn tab_to(w: &mut Window, name: &str) {
    for _ in 0..80 {
        key(w, Key::Tab, Modifiers::NONE);
        if focused_rect(w) == Some(area(w, name)) {
            return;
        }
    }
    panic!("Tab did not reach {name}: the keyboard is on {:?}", focused_rect(w));
}

/// Whether the last frame painted a stroke of `accent` round `around`: the focus ring.
fn ringed(w: &Window, around: Rect, accent: egui::Color32) -> bool {
    fn walk(shape: &egui::Shape, around: Rect, accent: egui::Color32) -> bool {
        match shape {
            egui::Shape::Vec(list) => list.iter().any(|shape| walk(shape, around, accent)),
            egui::Shape::Rect(r) => {
                let same_place = around.expand(2.0).contains_rect(r.rect) && r.rect.expand(2.0).contains_rect(around);
                r.stroke.width >= 1.0 && r.stroke.color == accent && same_place
            }
            _ => false,
        }
    }
    w.output().shapes.iter().any(|clipped| walk(&clipped.shape, around, accent))
}

/// With the keyboard on `heading`, Space folds or unfolds its section (`body` is drawn while it is open) and Space again puts it back, the ring staying on the heading.
fn space_folds_and_unfolds(w: &mut Window, heading: &str, body: &str, accent: egui::Color32) {
    assert!(ringed(w, area(w, heading), accent), "{heading} has no focus ring");
    let open = w.state().element(body).is_some();
    key(w, Key::Space, Modifiers::NONE);
    assert_eq!(w.state().element(body).is_some(), !open, "Space folds or unfolds {heading}");
    assert_eq!(focused_rect(w), Some(area(w, heading)), "the keyboard stays on {heading}");
    assert!(ringed(w, area(w, heading), accent), "{heading} keeps its focus ring");
    key(w, Key::Space, Modifiers::NONE);
    assert_eq!(w.state().element(body).is_some(), open, "Space puts {heading} back");
}

#[test]
fn tab_reaches_every_section_heading_space_folds_it_and_the_focus_ring_shows() {
    let mut w = window_with_a_shape();
    let accent = Tokens::get(&w.ctx).accent;
    // The pane's first control is the Fill & Line tab.
    w.get_by_label("Fill & Line").focus();
    w.rest();
    assert_eq!(focused_rect(&w), Some(area(&w, "pane.format.tab.fill_line")));
    for (heading, body) in [("pane.format.fill.heading", "pane.format.fill.solid"), ("pane.format.line.heading", "pane.format.line.solid")] {
        assert!(!ringed(&w, area(&w, heading), accent), "{heading} has no ring before the keyboard is on it");
        tab_to(&mut w, heading);
        space_folds_and_unfolds(&mut w, heading, body, accent);
    }
    // The same from the first control to the Effects tab and down its sections.
    w.get_by_label("Fill & Line").focus();
    w.rest();
    tab_to(&mut w, "pane.format.tab.effects");
    key(&mut w, Key::Space, Modifiers::NONE);
    assert!(w.state().element("pane.format.effects.0").is_some(), "Space on the Effects tab shows it");
    for section in 0..6 {
        let heading = format!("pane.format.effects.{section}");
        tab_to(&mut w, &heading);
        space_folds_and_unfolds(&mut w, &heading, &format!("{heading}.body"), accent);
    }
    assert_eq!(w.state().ui_panics(), 0);
}

// ---- the Effects menu ------------------------------------------------------------------------------------------------------------------

/// The six effects of Home, Shape Styles, Effects.
fn effects_menu() -> &'static [Ctl] {
    let home = tab_by_label("Home").expect("the Home tab");
    home.groups.iter().flat_map(|g| g.top_level()).find(|c| c.id == "ShapeEffectsMenu").expect("the Effects menu").items
}

#[test]
fn no_two_items_of_a_menu_share_an_icon() {
    let items = effects_menu();
    assert_eq!(items.len(), 6, "Shadow, Reflection, Glow, Soft Edges, Bevel and 3-D Rotation");
    let mut shared = Vec::new();
    for (place, item) in items.iter().enumerate() {
        shared.extend(items.iter().skip(place + 1).filter(|other| other.icon == item.icon).map(|other| (item.id, other.id)));
    }
    assert!(shared.is_empty(), "items of the Effects menu with one icon: {shared:?}");
}

/// The "No ..." item of an effect has the drawing of its effect with a stroke over it, and its options item has the drawing itself.
#[test]
fn the_items_of_an_effect_have_its_drawing_and_its_no_item_a_stroke_over_it() {
    let mut wrong = Vec::new();
    for effect in effects_menu() {
        let rows = effect.items.iter().filter(|c| c.command.is_some());
        for row in rows {
            let want = if row.id.ends_with("None") {
                (effect.icon.base, false)
            } else if row.id.ends_with("Dialog") || row.id.ends_with("Options") {
                (effect.icon.base, true)
            } else {
                continue;
            };
            let plain = row.icon.badge == Badge::None;
            if (row.icon.base, plain) != want {
                wrong.push(format!("{} has {:?}, the effect {} has {:?}", row.id, row.icon, effect.id, effect.icon));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ---- pictures --------------------------------------------------------------------------------------------------------------------------

/// Pictures of the open Effects menu and its six menus, and of the icons at 16 and 32 points, light and dark at 100% and 200%, written into the folder
/// `FORMATPANE_SHOTS` names, for a person to look at. Not a test of anything.
#[test]
#[ignore = "writes pictures of the Effects menu to FORMATPANE_SHOTS, for a person to look at"]
fn pictures_of_the_effects_menu() {
    let dir = std::path::PathBuf::from(std::env::var_os("FORMATPANE_SHOTS").expect("FORMATPANE_SHOTS names the folder to write to"));
    std::fs::create_dir_all(&dir).unwrap();
    for ppp in [1.0, 2.0] {
        for theme in ["light", "dark"] {
            let tag = format!("{theme}-{}", (ppp * 100.0) as u32);
            pictures_of_the_menus(&dir, &tag, theme, ppp);
            pictures_of_the_icons(&dir, &tag, theme, ppp);
        }
    }
}

fn pictures_of_the_menus(dir: &std::path::Path, tag: &str, theme: &str, ppp: f32) {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let textures = Textures::default();
    let app = diacraft_ui_egui::DiacraftApp::new(diacraft_testkit::fixtures::landscape_session(), None)
        .with_inline_pictures(diacraft_ui_egui::render_worker::bundled_drawer());
    let mut w = crate::support::fast_window_at_with(app, [1280.0, 700.0], ppp, textures.clone());
    w.rest();
    run_command(&mut w, "window.theme", json!({"theme": theme}));
    run_command(&mut w, "window.tab", json!({"tab": "Home"}));
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4, "y": 4}));
    w.rest();
    click_on(&mut w, "ribbon.Home.ShapeEffectsMenu");
    save_png(&dir.join(format!("menu-{tag}.png")), paint(&w, &textures));
    for effect in effects_menu() {
        click_on(&mut w, &format!("menu.{}", effect.id));
        save_png(&dir.join(format!("menu-{tag}-{}.png", effect.id)), paint(&w, &textures));
    }
}

/// The icon of each effect and of its "No ..." item at 16 and 32 points, usable and quiet, a row for each effect.
fn pictures_of_the_icons(dir: &std::path::Path, tag: &str, theme: &str, ppp: f32) {
    use crate::stencils::stencils::{Textures, paint, save_png};
    let rows: Vec<[Icon; 2]> = effects_menu()
        .iter()
        .map(|effect| [effect.icon, effect.items.iter().find(|c| c.id.ends_with("None")).map_or(effect.icon, |c| c.icon)])
        .collect();
    let tokens = if theme == "dark" { Tokens::dark() } else { Tokens::light() };
    let textures = Textures::default();
    let mut shot =
        egui_kittest::Harness::builder().with_size([232.0, 248.0]).with_pixels_per_point(ppp).renderer(textures.clone()).build_ui(move |ui| {
            ui.painter().rect_filled(ui.ctx().content_rect(), egui::CornerRadius::ZERO, tokens.panel_fill);
            for (line, icons) in rows.iter().enumerate() {
                let y = 8.0 + 40.0 * line as f32;
                for (column, (icon, enabled)) in icons.iter().flat_map(|i| [(i, true), (i, false)]).enumerate() {
                    let x = 8.0 + 56.0 * column as f32;
                    let small = Rect::from_min_size(egui::pos2(x, y + 8.0), egui::vec2(16.0, 16.0));
                    let big = Rect::from_min_size(egui::pos2(x + 18.0, y), egui::vec2(32.0, 32.0));
                    diacraft_ui_egui::icons::paint(ui.painter(), small, *icon, &tokens, enabled);
                    diacraft_ui_egui::icons::paint(ui.painter(), big, *icon, &tokens, enabled);
                }
            }
        });
    shot.run_steps(3);
    save_png(&dir.join(format!("icons-{tag}.png")), paint(&shot, &textures));
}
