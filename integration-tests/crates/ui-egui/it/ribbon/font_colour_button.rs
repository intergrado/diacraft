//! The Home tab's Font Color split button: its own part gives the colour on its bar, its arrow opens the menu, and the bar shows the
//! colour picked last from that menu.

use diacraft_engine::formatting::{Rgb, ShapeLook, look_of};
use egui::{Color32, Key, Modifiers, Shape};
use serde_json::json;

use crate::edit::text::editing::{click_at, edit_window, key, three_shapes};
use crate::ribbon::keytips::{alt_tap, typed};
use crate::support::{Rest, Window, click, elements_named, press, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

const BUTTON: &str = "ribbon.Home.FontColorGallery";
const MAIN: &str = "ribbon.Home.FontColorGallery.main";
const MENU: &str = "ribbon.Home.FontColorGallery.menu";
const STRIP_BUTTON: &str = "ribbon.mini.FontColorGallery";
const RED: Rgb = Rgb(255, 0, 0);

/// A window on a new drawing with three shapes on it and a theme on the page.
fn themed() -> (Window, Vec<u32>) {
    let mut w = edit_window([1280.0, 900.0]);
    let ids = three_shapes(&mut w);
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    (w, ids)
}

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

fn look(w: &Window, id: u32) -> ShapeLook {
    look_of(w.state().session().document().unwrap(), page_id(w), &[id]).unwrap().remove(0)
}

fn colour(w: &Window, id: u32) -> Rgb {
    look(w, id).color
}

fn select(w: &mut Window, id: u32) {
    w.state_mut().select(&[id]);
    w.rest();
}

fn tap(w: &mut Window, name: &str) {
    press(w, name);
    w.rest();
}

/// The colour of the page's palette swatch whose `pick` word is `pick`.
fn swatch(w: &mut Window, pick: &str) -> Rgb {
    let page = page_id(w);
    let answer = w.state_mut().execute("theme.colors", &json!({"page": page})).unwrap();
    let columns = answer["theme_colors"].as_array().unwrap().iter().flat_map(|c| c["swatches"].as_array().unwrap());
    let hex = columns.into_iter().find(|s| s["pick"] == pick).unwrap_or_else(|| panic!("no swatch {pick}"))["hex"].as_str().unwrap().to_owned();
    Rgb::parse(&hex).unwrap()
}

/// The fill of the colour bar under the icon of the button `name`: the rectangle of 14 by 3.5 points the last frame painted inside it.
fn bar(w: &Window, name: &str) -> Color32 {
    fn walk(shape: &Shape, found: &mut Vec<(egui::Rect, Color32)>) {
        match shape {
            Shape::Rect(r) => found.push((r.rect, r.fill)),
            Shape::Vec(inner) => inner.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    let area = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect;
    let mut rects = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, &mut rects));
    let is_bar = |r: egui::Rect| area.expand(0.5).contains_rect(r) && (r.width() - 14.0).abs() < 0.6 && (r.height() - 3.5).abs() < 0.6;
    let found = rects.into_iter().find(|(rect, fill)| is_bar(*rect) && *fill != Color32::TRANSPARENT);
    found.unwrap_or_else(|| panic!("{name} shows no filled bar")).1
}

fn painted(colour: Rgb) -> Color32 {
    Color32::from_rgb(colour.0, colour.1, colour.2)
}

/// A cell of the open Colors dialog's Standard tab, clicked.
fn pick_a_cell_of_the_dialog(w: &mut Window) {
    let mut cells = elements_named(w, "colors.standard.#");
    cells.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    let (_, rect, _) = cells[30].clone();
    click(w, rect.center());
    w.rest();
}

/// Red in a new window; the theme colour picked from the arrow's menu for another shape is what the button gives next, and its bar shows it.
#[test]
fn v13_the_button_gives_red_and_then_the_theme_colour_picked_last() {
    let (mut w, ids) = themed();
    select(&mut w, ids[0]);
    tap(&mut w, MAIN);
    assert_eq!(colour(&w, ids[0]), RED, "red until a colour is picked");
    assert_eq!(bar(&w, BUTTON), painted(RED));

    select(&mut w, ids[1]);
    tap(&mut w, MENU);
    tap(&mut w, "palette.color.theme:accent2");
    let accent = swatch(&mut w, "theme:accent2");
    assert_eq!(colour(&w, ids[1]), accent);
    assert_eq!(bar(&w, BUTTON), painted(accent));

    select(&mut w, ids[0]);
    assert_eq!(bar(&w, BUTTON), painted(accent), "the bar shows the pick, not the red text selected");
    tap(&mut w, MAIN);
    assert_eq!(colour(&w, ids[0]), accent, "the button gives the pick");

    // It is the theme's colour, and not a fixed one: another theme changes it.
    run_command(&mut w, "theme.apply", json!({"theme": "cinderglow"}));
    let next = swatch(&mut w, "theme:accent2");
    assert_ne!(next, accent);
    assert_eq!(colour(&w, ids[0]), next, "the text follows the theme");
    assert_eq!(bar(&w, BUTTON), painted(next));
}

/// A colour of More Colors... is a pick when OK is pressed, and not when the dialog is cancelled.
#[test]
fn a_colour_of_more_colors_is_picked_by_ok_and_not_by_cancel() {
    let (mut w, ids) = themed();
    select(&mut w, ids[0]);
    let before = colour(&w, ids[0]);
    tap(&mut w, MENU);
    tap(&mut w, "palette.color.more");
    pick_a_cell_of_the_dialog(&mut w);
    tap(&mut w, "colors.cancel");
    assert_eq!(colour(&w, ids[0]), before, "nothing is changed");
    assert_eq!(bar(&w, BUTTON), painted(RED), "and nothing is picked");

    tap(&mut w, MENU);
    tap(&mut w, "palette.color.more");
    pick_a_cell_of_the_dialog(&mut w);
    tap(&mut w, "colors.ok");
    let picked = colour(&w, ids[0]);
    assert_ne!(picked, before);
    assert_eq!(bar(&w, BUTTON), painted(picked));

    select(&mut w, ids[1]);
    tap(&mut w, MAIN);
    assert_eq!(colour(&w, ids[1]), picked, "the button gives it");
}

/// The ribbon and the text strip keep their own colours: a pick from the ribbon's menu leaves the strip's button red.
#[test]
fn a_pick_from_the_ribbons_menu_leaves_the_text_strips_button_red() {
    let (mut w, ids) = themed();
    select(&mut w, ids[0]);
    tap(&mut w, MENU);
    tap(&mut w, "palette.color.theme:accent2");
    let accent = swatch(&mut w, "theme:accent2");

    run_command(&mut w, "shape.set_text", json!({"id": ids[0], "text": "Hello"}));
    select(&mut w, ids[0]);
    click_at(&mut w, 3.0, 6.0);
    key(&mut w, Key::F2, Modifiers::NONE);
    key(&mut w, Key::A, Modifiers::COMMAND);
    let caret = w.state().edited_text_caret_rect(2).expect("the box is drawn");
    right_click(&mut w, caret.center());
    assert_eq!(bar(&w, STRIP_BUTTON), painted(RED), "the strip's own colour");
    assert_eq!(bar(&w, BUTTON), painted(accent), "and the ribbon's");
}

/// The KeyTip FC opens the menu, as it did when the button was a plain menu.
#[test]
fn the_key_tip_fc_opens_the_menu() {
    let (mut w, ids) = themed();
    select(&mut w, ids[0]);
    alt_tap(&mut w);
    for (k, c) in [(Key::H, "h"), (Key::F, "f"), (Key::C, "c")] {
        typed(&mut w, k, c);
    }
    w.rest();
    assert!(w.state().element("palette.color.more").is_some(), "the menu is open");
}

/// A shape locked against formatting refuses the button in the words the command uses, without the command's name.
#[test]
fn a_shape_locked_against_formatting_refuses_the_button_in_the_commands_words() {
    let (mut w, ids) = themed();
    run_command(&mut w, "shape.protect", json!({"ids": [ids[0]], "locks": {"format": true}}));
    select(&mut w, ids[0]);
    let before = colour(&w, ids[0]);
    let refused = w.state_mut().execute("format.text", &json!({"color": "#ff0000"})).unwrap_err().to_string();
    // The status bar says the reason, without the command's name and as a sentence.
    let mut reason = format!("{}.", refused.strip_prefix("`text.format` failed: ").unwrap_or_else(|| panic!("{refused}")));
    reason[..1].make_ascii_uppercase();
    tap(&mut w, MAIN);
    assert_eq!(colour(&w, ids[0]), before);
    assert_eq!(w.state().notice(), Some(reason.as_str()));
}
