//! The ribbon's right-click menu opens on the ribbon, the card of a folded group, the body a KeyTip shows and the toolbar, and nowhere under what lies over
//! them: a dialog, a box's list, a context menu, the File view or the list beside Undo. The pointer is given to the window as a person's would be.

use std::sync::Arc;

use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};
use serde_json::json;

use super::quick_access::{bar, press, rect as rect_of, right_click, usable};
use crate::edit::text::editing::{edit_window, edit_window_with, key, three_shapes};
use crate::ribbon::keytips::{alt_tap, linux_window, typed};
use crate::support::{Rest, Window, elements_named, input, move_to, run_command};

/// A right click at `pos`, with the pointer brought there first.
fn right_click_at(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
}

/// The Text dialog's rectangle in the frame, whose controls and shade lie over the ribbon.
fn dialog_rect(w: &Window) -> Rect {
    w.ctx.memory(|m| m.top_modal_layer().and_then(|layer| m.area_rect(layer.id))).expect("a dialog is drawn")
}

/// A window with a font scan that answers at once, so that the Font box and the Text dialog do not wait for the machine's faces.
fn font_window(size: [f32; 2]) -> Window {
    let scan: diacraft_ui_egui::font_list::Scan = Arc::new(|| vec!["Test Sans".to_owned()]);
    edit_window_with(size, move |app| app.with_font_scan(scan))
}

/// The Home tab's controls that are drawn in the last frame, by name and rectangle.
fn ribbon_controls(w: &Window) -> Vec<(String, Rect)> {
    let window = w.ctx.content_rect();
    elements_named(w, "ribbon.Home.")
        .into_iter()
        .filter(|(name, rect, _)| {
            let parts: Vec<&str> = name.split('.').collect();
            let part = parts.get(2).copied().unwrap_or_default();
            parts.len() == 3
                && !matches!(part, "group" | "caption" | "fold" | "changeShape" | "expand" | "collapse")
                && rect.width() > 1.0
                && rect.height() > 1.0
                && window.intersects(*rect)
        })
        .map(|(name, rect, _)| (name, rect))
        .collect()
}

/// Asserts that no row of the ribbon's menu was drawn for the last frame.
fn assert_no_ribbon_menu(w: &Window, what: &str) {
    let opened: Vec<String> = elements_named(w, "menu.Ribbon").into_iter().map(|(name, ..)| name).collect();
    assert!(opened.is_empty(), "{what}: the ribbon's menu opened: {opened:?}");
}

/// The foreground popups open in the last frame: their areas' rectangles.
fn foreground_areas(w: &Window) -> Vec<Rect> {
    w.ctx.memory(|m| {
        m.areas()
            .visible_layer_ids()
            .into_iter()
            .filter(|layer| layer.order == egui::Order::Foreground)
            .filter_map(|layer| m.area_rect(layer.id))
            .collect()
    })
}

/// The rectangle of the open popup that holds the menu row `name`.
fn popup_holding(w: &Window, name: &str) -> Rect {
    let row = rect_of(w, name);
    foreground_areas(w).into_iter().find(|rect| rect.contains_rect(row)).unwrap_or_else(|| panic!("no popup holds {name}: {:?}", foreground_areas(w)))
}

/// The Text dialog's card covers the ribbon at these sizes: a right click on a control under the card and on one under the shade beside it opens no menu, and
/// the dialog stays open.
#[test]
fn quick_access_menu_stays_shut_under_a_dialog() {
    for size in [[1280.0, 900.0], [900.0, 420.0], [640.0, 360.0]] {
        let mut w = font_window(size);
        three_shapes(&mut w);
        run_command(&mut w, "window.textDialog", json!({"tab": "Font"}));
        assert_eq!(w.state().window_state()["textDialog"], json!("Font"), "{size:?}: the Text dialog is open on Font");
        let dialog = dialog_rect(&w);
        let content = w.ctx.content_rect();
        let controls = ribbon_controls(&w);
        let mut under_dialog: Option<(String, Pos2, f32)> = None;
        let mut beside: Option<(String, Pos2)> = None;
        let mut outside: Option<(String, Pos2)> = None;
        for (name, rect) in &controls {
            let hit = rect.intersect(dialog);
            let area = hit.width() * hit.height();
            if hit.width() > 1.0
                && hit.height() > 1.0
                && content.contains(hit.center())
                && under_dialog.as_ref().is_none_or(|(_, _, best)| area > *best)
            {
                under_dialog = Some((name.clone(), hit.center(), area));
            }
            let center = rect.center();
            if content.contains(center) && !dialog.contains(center) {
                if !rect.intersects(dialog) && beside.is_none() {
                    beside = Some((name.clone(), center));
                }
                if outside.is_none() {
                    outside = Some((name.clone(), center));
                }
            }
        }
        let (under_name, under_at, _) = under_dialog.unwrap_or_else(|| panic!("{size:?}: a ribbon control lies under the dialog {dialog:?}"));
        let (shade_name, shade_at) = beside.or(outside).unwrap_or_else(|| panic!("{size:?}: a ribbon control lies beside the dialog {dialog:?}"));

        right_click_at(&mut w, under_at);
        assert_no_ribbon_menu(&w, &format!("{size:?}: on {under_name} under the dialog"));
        assert_eq!(w.state().window_state()["textDialog"], json!("Font"), "{size:?}: the dialog stays open after a click under it");

        right_click_at(&mut w, shade_at);
        assert_no_ribbon_menu(&w, &format!("{size:?}: on {shade_name} under the shade beside the dialog"));
        assert_eq!(w.state().window_state()["textDialog"], json!("Font"), "{size:?}: the dialog stays open after a click on its shade");
        assert_eq!(w.state().ui_panics(), 0);
    }
}

/// The Font box's list lies over Bold; a right click in its search box over Bold opens no ribbon menu.
#[test]
fn quick_access_menu_stays_shut_in_the_font_box_list() {
    let mut w = font_window([1280.0, 900.0]);
    three_shapes(&mut w);
    press(&mut w, "ribbon.Home.Font");
    assert!(w.state().element("font.filter").is_some(), "the Font box's list is open");
    let filter = rect_of(&w, "font.filter");
    let bold = rect_of(&w, "ribbon.Home.Bold");
    let over = filter.intersect(bold);
    assert!(over.width() > 1.0 && over.height() > 1.0, "the search box lies over Bold: filter {filter:?}, Bold {bold:?}");
    right_click_at(&mut w, over.center());
    assert_no_ribbon_menu(&w, "in the search box over Bold");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A context menu, the File view and the list beside Undo lie over the ribbon, and a right click on each of them opens no ribbon menu.
#[test]
fn quick_access_menu_stays_shut_below_a_context_menu_the_file_view_and_undo_list() {
    // A context menu over the ribbon: opened near the foot of a short window so that it rises over the ribbon.
    let mut w = edit_window([640.0, 360.0]);
    let controls = ribbon_controls(&w);
    let (_, ctl) = controls
        .iter()
        .filter(|(_, rect)| rect.left() > 8.0 && rect.left() + 240.0 < 640.0)
        .max_by(|a, b| a.1.center().y.total_cmp(&b.1.center().y))
        .cloned()
        .expect("a ribbon control stands above the canvas");
    let canvas = rect_of(&w, "canvas");
    let pointer = Pos2::new(ctl.left() + 1.0, canvas.bottom() - 2.0);
    assert!(canvas.contains(pointer), "the pointer is in the canvas: {pointer:?} {canvas:?}");
    right_click_at(&mut w, pointer);
    assert!(w.state().element("menu.CanvasGridMenu").is_some(), "the context menu is open over the ribbon");
    let menu = popup_holding(&w, "menu.CanvasGridMenu");
    let row = rect_of(&w, "menu.CanvasGridMenu");
    let margin = row.left() - menu.left();
    assert!(margin > 1.0, "the menu has a frame margin left of its rows: {menu:?} {row:?}");
    let edge = Pos2::new(menu.left() + margin / 2.0, ctl.center().y);
    assert!(menu.contains(edge) && ctl.contains(edge), "the menu's margin lies over {ctl:?}: {edge:?} {menu:?}");
    assert!(elements_named(&w, "menu.").iter().all(|(_, rect, _)| !rect.contains(edge)), "the edge is outside the menu's rows");
    right_click_at(&mut w, edge);
    assert_no_ribbon_menu(&w, "on the context menu's margin over the ribbon");

    // The File view covers the ribbon.
    let mut w = edit_window([1280.0, 900.0]);
    let at = rect_of(&w, "ribbon.Home.Bold").center();
    run_command(&mut w, "window.backstage", json!({"page": "Home"}));
    assert_eq!(w.state().window_state()["backstage"], "Home", "the File view is open");
    right_click_at(&mut w, at);
    assert_no_ribbon_menu(&w, "in the File view over the ribbon");
    assert_eq!(w.state().window_state()["backstage"], "Home", "the File view stays open");

    // The list beside Undo lies over the ribbon.
    let mut w = edit_window([1280.0, 900.0]);
    three_shapes(&mut w);
    run_command(&mut w, "window.undoList", json!({}));
    assert!(w.state().window_state()["undoList"].is_object(), "the undo list is open");
    let controls = ribbon_controls(&w);
    let mut over: Option<(String, Pos2, f32)> = None;
    for (undo_name, undo_rect, _) in elements_named(&w, "qat.undo.") {
        for (name, rect) in &controls {
            let hit = undo_rect.intersect(*rect);
            let area = hit.width() * hit.height();
            if hit.width() > 1.0 && hit.height() > 1.0 && over.as_ref().is_none_or(|(_, _, best)| area > *best) {
                over = Some((format!("{undo_name} over {name}"), hit.center(), area));
            }
        }
    }
    let (what, at, _) = over.expect("the undo list lies over a ribbon control");
    right_click_at(&mut w, at);
    assert_no_ribbon_menu(&w, &what);
    assert!(w.state().window_state()["undoList"].is_object(), "the undo list stays open");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The right day's right clicks still open their menus: on the ribbon with nothing over it, on a control of a folded group's card, on a control in the body a
/// KeyTip shows over the page, and on the toolbar. Each menu is for the control right-clicked.
#[test]
fn quick_access_menu_still_opens_on_the_ribbon_folded_card_keytip_body_and_toolbar() {
    // A control of the ribbon with nothing over it.
    let mut w = edit_window([1280.0, 900.0]);
    three_shapes(&mut w);
    right_click(&mut w, "ribbon.Home.Bold");
    assert!(usable(&w, "menu.RibbonAddToQuickAccess"), "on Bold: Add is live");
    press(&mut w, "menu.RibbonAddToQuickAccess");
    assert_eq!(bar(&w).last().map(String::as_str), Some("qat.Bold"), "Add put Bold on the toolbar");

    // A control in the card of a folded group.
    let mut w = linux_window([480.0, 700.0]);
    assert!(w.state().element("ribbon.Home.fold.GroupFont").is_some(), "the Font group is folded at 480");
    assert!(w.state().element("ribbon.Home.Italic").is_none(), "Italic is in the card, not on the ribbon");
    press(&mut w, "ribbon.Home.fold.GroupFont");
    assert!(w.state().element("ribbon.Home.Italic").is_some(), "the card is open");
    right_click(&mut w, "ribbon.Home.Italic");
    assert!(usable(&w, "menu.RibbonAddToQuickAccess"), "on Italic in the card: Add is live");
    press(&mut w, "menu.RibbonAddToQuickAccess");
    assert_eq!(bar(&w).last().map(String::as_str), Some("qat.Italic"), "Add put Italic on the toolbar");

    // A control in the body that a KeyTip shows over the page.
    let mut w = linux_window([1280.0, 900.0]);
    three_shapes(&mut w);
    key(&mut w, Key::F1, Modifiers::COMMAND);
    alt_tap(&mut w);
    typed(&mut w, Key::H, "h");
    assert!(w.state().element("ribbon.Home.Underline").is_some(), "the Home tab is shown over the page");
    right_click(&mut w, "ribbon.Home.Underline");
    assert!(usable(&w, "menu.RibbonAddToQuickAccess"), "on Underline in the KeyTip body: Add is live");
    press(&mut w, "menu.RibbonAddToQuickAccess");
    assert_eq!(bar(&w).last().map(String::as_str), Some("qat.Underline"), "Add put Underline on the toolbar");

    // A button of the toolbar.
    let mut w = linux_window([1280.0, 900.0]);
    right_click(&mut w, "qat.Save");
    assert!(usable(&w, "menu.QuickAccessRemove"), "on Save in the toolbar: Remove is live");
    press(&mut w, "menu.QuickAccessRemove");
    assert!(!bar(&w).iter().any(|b| b == "qat.Save"), "Remove took Save off the toolbar: {:?}", bar(&w));
    assert_eq!(w.state().ui_panics(), 0);
}
