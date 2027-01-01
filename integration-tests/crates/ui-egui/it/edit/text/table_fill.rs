//! The colour squares of a menu while a table of an OpenDocument drawing is selected: a table keeps the fills and lines of its cells, so they are greyed and say why.

use diacraft_engine::formatting::{Rgb, look_of};
use egui::{Key, Modifiers};
use egui_kittest::kittest::{NodeT as _, Queryable as _};
use serde_json::json;

use super::editing::{key, type_text};
use super::table_cells::{double_click, open, place};
use crate::support::{Rest, Window, elements_named, press, run_command};
use crate::window::mini_toolbar::mini_toolbar::right_click;

const WHY: &str = "A table of an OpenDocument drawing keeps its own fills and lines. Ungroup it to change them.";

/// The tip of the standard colour Red.
const RED_SQUARE: &str = "Red (#e53935)";

/// The rows of the Fill and the Line menu, under the colour squares.
const FILL_ROWS: [(&str, &str); 4] =
    [("FillGradientMenu", "Gradient"), ("FillPatternMenu", "Pattern"), ("FillTransparencyMenu", "Transparency"), ("FillDialog", "Fill Options...")];

const LINE_ROWS: [(&str, &str); 6] = [
    ("LineWeightGallery", "Weight"),
    ("LineTransparencyMenu", "Transparency"),
    ("LinePatternGallery", "Dashes"),
    ("DecorativeDashMenu", "Decorative Dashes"),
    ("LineArrowsGallery", "Arrows"),
    ("LineDialog", "Line Options..."),
];

/// Presses the control named `element`, which opens a menu.
fn open_menu(w: &mut Window, element: &str) {
    press(w, element);
    w.rest();
}

/// The description a screen reader reads of each control labelled `label`, which the tip of a greyed control is.
fn described(w: &Window, label: &str) -> Vec<String> {
    w.query_all_by_label(label).map(|node| node.accesskit_node().description().unwrap_or_default().to_string()).collect()
}

#[test]
fn the_colour_squares_and_rows_of_a_table_are_greyed_and_say_why() {
    let (mut w, table, _, _dir) = open();
    w.state_mut().select(&[table]);
    w.rest();
    for (button, key_name, none) in [("FillColorGallery", "fill", "No Fill"), ("LineColorGallery", "line", "No Line")] {
        open_menu(&mut w, &format!("ribbon.Home.{button}"));
        let squares = elements_named(&w, &format!("palette.{key_name}."));
        assert!(squares.len() > 30, "{button}: {squares:?}");
        let usable: Vec<_> = squares.iter().filter(|(_, _, enabled)| *enabled).collect();
        assert!(usable.is_empty(), "{button}: {usable:?}");
        for label in [RED_SQUARE, "Use Default", none, "More Colors..."] {
            let said = described(&w, label);
            assert!(!said.is_empty() && said.iter().all(|why| why.contains(WHY)), "{button}, {label}: {said:?}");
        }
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

/// The colour buttons with a left half of their own are those of the toolbar that a right click on words brings up.
#[test]
fn the_left_half_of_a_colour_button_over_the_words_of_a_cell_is_greyed_with_the_reason() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(1, 2));
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]));
    key(&mut w, Key::A, Modifiers::COMMAND);
    type_text(&mut w, "one two");
    for _ in 0..3 {
        key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    }
    let caret = w.state().edited_text_caret_rect(5).expect("the words are drawn");
    right_click(&mut w, caret.center());
    for (button, name) in [("FillColorGallery", "Fill"), ("LineColorGallery", "Line")] {
        let element = format!("ribbon.mini.{button}.main");
        let main = w.state().element(&element).unwrap_or_else(|| panic!("{element} is not drawn"));
        assert!(!main.enabled, "{button}");
        let said: Vec<String> = w
            .query_all_by_label(name)
            .filter(|node| main.rect.contains(node.rect().center()))
            .map(|node| node.accesskit_node().description().unwrap_or_default().to_string())
            .collect();
        assert!(!said.is_empty() && said.iter().all(|why| why.contains(WHY)), "{button}: {said:?}");
    }
    let font = w.state().element("ribbon.mini.FontColorGallery.main").expect("the left half of Font Color");
    assert!(font.enabled, "the words of a cell have a colour of their own");
}

#[test]
fn the_colour_squares_of_a_box_work() {
    let (mut w, _, _, _dir) = open();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2.0, "y": 2.0 }));
    let square = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    w.state_mut().select(&[square]);
    w.rest();
    open_menu(&mut w, "ribbon.Home.FillColorGallery");
    let squares = elements_named(&w, "palette.fill.");
    assert!(squares.len() > 30 && squares.iter().all(|(_, _, enabled)| *enabled), "{squares:?}");
    press(&mut w, "palette.fill.standard.#e53935");
    w.rest();
    let doc = w.state().session().document().unwrap();
    assert_eq!(look_of(doc, page, &[square]).unwrap()[0].fill, Some(Rgb(0xE5, 0x39, 0x35)));
}

/// Checks each of `rows` of the open menu: whether it can be pressed, and when it cannot, that its tip says why the table refuses it.
fn check_rows(w: &Window, rows: &[(&str, &str)], enabled: bool) {
    for (row, label) in rows {
        let element = w.state().element(&format!("menu.{row}")).unwrap_or_else(|| panic!("{row} is not drawn"));
        assert_eq!(element.enabled, enabled, "{row}");
        let said: Vec<String> = w
            .query_all_by_label(label)
            .filter(|node| element.rect.contains(node.rect().center()))
            .map(|node| node.accesskit_node().description().unwrap_or_default().to_string())
            .collect();
        assert!(!said.is_empty(), "{row}: no node named {label}");
        assert!(enabled || said.iter().all(|why| why.contains(WHY)), "{row}: {said:?}");
    }
}

#[test]
fn the_rows_under_the_colour_squares_of_a_table_are_greyed_and_say_why() {
    let (mut w, table, _, _dir) = open();
    w.state_mut().select(&[table]);
    w.rest();
    for (button, rows) in [("FillColorGallery", &FILL_ROWS[..]), ("LineColorGallery", &LINE_ROWS[..])] {
        open_menu(&mut w, &format!("ribbon.Home.{button}"));
        check_rows(&w, rows, false);
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
}

#[test]
fn the_effects_of_a_table_are_greyed_and_say_why() {
    let (mut w, table, _, _dir) = open();
    w.state_mut().select(&[table]);
    w.rest();
    let effects = w.state().element("ribbon.Home.ShapeEffectsMenu").expect("Effects").clone();
    assert!(!effects.enabled);
    let said: Vec<String> = w
        .query_all_by_label("Effects")
        .filter(|node| effects.rect.contains(node.rect().center()))
        .map(|node| node.accesskit_node().description().unwrap_or_default().to_string())
        .collect();
    assert!(!said.is_empty() && said.iter().all(|why| why.contains(WHY)), "{said:?}");
}

/// The menu of Fill and of Line on the mini toolbar opens over the words of a cell too, and its rows are greyed like the ribbon's.
#[test]
fn the_menus_of_the_mini_toolbar_over_the_words_of_a_cell_open_with_their_rows_greyed() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(1, 2));
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]));
    key(&mut w, Key::A, Modifiers::COMMAND);
    type_text(&mut w, "one two");
    for _ in 0..3 {
        key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    }
    let caret = w.state().edited_text_caret_rect(5).expect("the words are drawn");
    right_click(&mut w, caret.center());
    let menu = w.state().element("ribbon.mini.FillColorGallery.menu").expect("the arrow of Fill");
    assert!(menu.enabled, "the menu still opens");
    open_menu(&mut w, "ribbon.mini.FillColorGallery.menu");
    check_rows(&w, &FILL_ROWS, false);
}

#[test]
fn the_rows_under_the_colour_squares_of_a_box_work() {
    let (mut w, _, _, _dir) = open();
    let page = w.state().session().document().unwrap().pages.get(0).unwrap().id;
    run_command(&mut w, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 2.0, "y": 2.0 }));
    let square = w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().next_back().unwrap().id;
    w.state_mut().select(&[square]);
    w.rest();
    for (button, rows) in [("FillColorGallery", &FILL_ROWS[..]), ("LineColorGallery", &LINE_ROWS[..])] {
        open_menu(&mut w, &format!("ribbon.Home.{button}"));
        check_rows(&w, rows, true);
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    assert!(w.state().element("ribbon.Home.ShapeEffectsMenu").expect("Effects").enabled);
}

/// The pane that the grayed rows would open has one tab that works for a table, so the command that opens it stays live by name.
#[test]
fn the_alt_text_tab_of_a_table_still_opens_and_writes() {
    let (mut w, table, _, _dir) = open();
    w.state_mut().select(&[table]);
    w.rest();
    assert_eq!(w.state().command_enabled("format.options"), Ok(()));
    run_command(&mut w, "format.options", json!({ "tab": "Alt Text" }));
    let written = w.state_mut().execute("shape.alt_text", &json!({ "id": table, "title": "Prices" })).expect("the alt text of a table");
    assert_eq!(written["title"], "Prices", "{written}");
}

#[test]
fn the_font_color_of_the_words_of_a_cell_works() {
    let (mut w, _, cells, _dir) = open();
    double_click(&mut w, place(1, 2));
    assert_eq!(w.state().edited_text_shape(), Some(cells[4]));
    key(&mut w, Key::A, Modifiers::COMMAND);
    open_menu(&mut w, "ribbon.Home.FontColorGallery.menu");
    assert!(elements_named(&w, "palette.color.").iter().all(|(_, _, enabled)| *enabled));
    press(&mut w, "palette.color.standard.#e53935");
    w.rest();
    type_text(&mut w, "z");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    assert_eq!(look_of(doc, page, &[cells[4]]).unwrap()[0].color, Rgb(0xE5, 0x39, 0x35));
}
