//! The names of the steps a person's formats make: the ribbon's buttons and menus pressed, the Format Shape pane's fields typed into, the
//! Text dialog's OK and a Quick Styles tile, as a person would.

use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{edit_window, key, shape_ids, type_text};
use crate::files::saving::ctrl;
use crate::support::{Rest, Window, click, elements_named, move_to, press, run_command};

fn last(w: &Window) -> String {
    w.state().session().history().and_then(|h| h.next_undo_label()).unwrap_or_default().to_owned()
}

/// Presses the control `name` and lets the window come to rest.
fn hit(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

/// The pointer over the control `name`: a submenu opens under it.
fn hover(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    for _ in 0..3 {
        move_to(w, at);
    }
    w.rest();
}

/// The `n`th swatch of the standard colors of the palette of `key`.
fn swatch(w: &mut Window, key: &str, n: usize) {
    let mut swatches = elements_named(w, &format!("palette.{key}.standard.#"));
    swatches.sort_by(|a, b| a.1.min.y.total_cmp(&b.1.min.y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    let (_, rect, _) = swatches.get(n).cloned().unwrap_or_else(|| panic!("the palette of {key} has no swatch {n}"));
    click(w, rect.center());
    w.rest();
}

/// A window wide enough for every group of the Home tab, with a rectangle that shows words, selected.
fn one_rectangle() -> (Window, u32) {
    rectangle_in([1600.0, 900.0])
}

/// The same in a window tall enough that the whole Format Shape pane is drawn.
fn tall_rectangle() -> (Window, u32) {
    rectangle_in([1600.0, 1400.0])
}

fn rectangle_in(size: [f32; 2]) -> (Window, u32) {
    let mut w = edit_window(size);
    run_command(&mut w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0}));
    let id = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "shape.set_text", json!({"id": id, "text": "Hello"}));
    run_command(&mut w, "edit.select", json!({"ids": [id]}));
    (w, id)
}

/// The choices of Home, each with the name its step gets, pressed on what the window holds.
fn home_choices(w: &mut Window) {
    hit(w, "ribbon.Home.FillColorGallery");
    swatch(w, "fill", 5);
    assert_eq!(last(w), "Fill Color", "a swatch of Fill");
    hit(w, "ribbon.Home.LineColorGallery");
    swatch(w, "line", 3);
    assert_eq!(last(w), "Line Color", "a swatch of Line");
    hit(w, "ribbon.Home.LineColorGallery");
    hit(w, "menu.LineWeightGallery");
    hit(w, "menu.LineWeight225");
    assert_eq!(last(w), "Line Weight");
    hit(w, "ribbon.Home.LineColorGallery");
    hover(w, "menu.LinePatternGallery");
    hit(w, "menu.LinePattern4");
    assert_eq!(last(w), "Line Pattern");
    press(w, "ribbon.Home.Bold");
    w.rest();
    assert_eq!(last(w), "Bold");
    press(w, "ribbon.Home.Italic");
    w.rest();
    assert_eq!(last(w), "Italic");
    hit(w, "ribbon.Home.FontSize");
    hit(w, "size.item.24");
    assert_eq!(last(w), "Font Size");
    hit(w, "ribbon.Home.FontSizeIncrease");
    assert_eq!(last(w), "Increase Font Size");
    hit(w, "ribbon.Home.AlignLeft");
    assert_eq!(last(w), "Align Left");
    hit(w, "ribbon.Home.AlignCenter");
    assert_eq!(last(w), "Align Center");
    hit(w, "ribbon.Home.ChangeCaseDialogClassic");
    hit(w, "menu.TextAllCaps");
    assert_eq!(last(w), "All Caps");
}

#[test]
fn the_home_tab_names_each_format_after_its_control() {
    let (mut w, _) = one_rectangle();
    home_choices(&mut w);
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn line_ends_are_line_ends() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "shape.draw", json!({"page": 1, "tool": "line", "points": [[2.0, 4.0], [5.0, 4.0]]}));
    let drawn = *shape_ids(&w).last().unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [drawn]}));
    hit(&mut w, "ribbon.Home.LineColorGallery");
    hit(&mut w, "menu.LineArrowsGallery");
    hit(&mut w, "menu.EndArrowMenu");
    hit(&mut w, "menu.EndArrow4");
    assert_eq!(last(&w), "Line Ends");
}

#[test]
fn the_same_choices_with_nothing_selected_have_the_same_names() {
    let mut w = edit_window([1600.0, 900.0]);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    hit(&mut w, "ribbon.Home.FillColorGallery");
    swatch(&mut w, "fill", 5);
    assert_eq!(last(&w), "Fill Color");
    hit(&mut w, "ribbon.Home.AlignLeft");
    hit(&mut w, "ribbon.Home.AlignCenter");
    assert_eq!(last(&w), "Align Center");
    hit(&mut w, "ribbon.Home.LineColorGallery");
    hover(&mut w, "menu.LinePatternGallery");
    hit(&mut w, "menu.LinePattern4");
    assert_eq!(last(&w), "Line Pattern");
    assert!(shape_ids(&w).is_empty(), "nothing was made");
}

/// Types `text` over what the field `name` holds and presses Enter.
fn type_in(w: &mut Window, name: &str, text: &str) {
    hit(w, name);
    key(w, Key::A, ctrl());
    type_text(w, text);
    key(w, Key::Enter, Modifiers::NONE);
}

#[test]
fn the_format_shape_pane_names_fill_effects_and_line_style() {
    let (mut w, _) = tall_rectangle();
    run_command(&mut w, "window.pane", json!({"pane": "format_shape", "shown": true}));
    type_in(&mut w, "pane.format.fill.transparency", "30");
    assert_eq!(last(&w), "Fill Effects", "a transparency of the fill");
    type_in(&mut w, "pane.format.line.weight", "4");
    assert_eq!(last(&w), "Line Style", "the width of the line");
    hit(&mut w, "pane.format.fill.colour");
    swatch(&mut w, "fill", 2);
    assert_eq!(last(&w), "Fill Effects", "a color of the fill");
    hit(&mut w, "pane.format.line.colour");
    swatch(&mut w, "line", 2);
    assert_eq!(last(&w), "Line Style", "a color of the line");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn the_text_dialog_s_ok_after_a_new_font_is_character_properties() {
    let (mut w, _) = one_rectangle();
    run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
    hit(&mut w, "textdialog.size.list");
    hit(&mut w, "textdialog.size.item.24");
    hit(&mut w, "textdialog.ok");
    assert_eq!(last(&w), "Character Properties");
}

#[test]
fn a_tile_of_quick_styles_is_apply_quick_styles() {
    let (mut w, _) = one_rectangle();
    run_command(&mut w, "theme.apply", json!({"theme": "tidepool"}));
    hit(&mut w, "ribbon.Home.ShapeStylesGallery");
    hit(&mut w, "menu.quickstyle.1.2");
    assert_eq!(last(&w), "Apply Quick Styles");
}
