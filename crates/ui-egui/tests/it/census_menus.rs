//! The census's Hyperlink... and Add Comment rows of the shape and lane menus.
//! The pointer is given to the window as a person's would be, and what is checked is the
//! dialog or the pane the row opens and the shape it works on.

use diacraft_ui_egui::ribbon::spec::{CANVAS_MENU, CONNECTOR_MENU, Kind, LANE_MENU};
use egui::{Event, Key, Modifiers, Pos2};
use serde_json::{Value, json};

use crate::editing::{at, drag_tile_to, edit_window, key, shape_ids, type_text};
use crate::support::{Rest, Window, click, move_to, press, run_command};

fn right_click(w: &mut Window, pos: Pos2) {
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        w.input_mut().events.push(Event::PointerButton { pos, button: egui::PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        w.step();
    }
    w.rest();
}

fn is_enabled(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

fn state(w: &Window) -> Value {
    w.state().window_state()
}

/// Both tables hold the two rows after Container, running the commands that exist, and no other row moved (the Copy as draw.io Diagram
/// follows Copy).
#[test]
fn the_shape_and_lane_menus_hold_hyperlink_and_add_comment_after_container() {
    let shape: Vec<&str> = CANVAS_MENU.iter().map(|c| c.id).collect();
    assert_eq!(
        shape,
        [
            "CanvasCut",
            "CanvasCopy",
            // Copy as draw.io Diagram, DiaCraft's own row, after Copy.
            "CanvasCopyDrawio",
            "CanvasPaste",
            "CanvasDuplicate",
            "CanvasGroupMenu",
            "CanvasContainer",
            "CanvasHyperlink",
            "CanvasAddComment",
            "CanvasEditText",
            "CanvasConnectionPoints",
            "CanvasData",
            "CanvasFormatShape",
            "CanvasAltText",
        ]
    );
    let lane: Vec<&str> = LANE_MENU.iter().map(|c| c.id).collect();
    assert_eq!(
        lane,
        [
            "CanvasCut",
            "CanvasCopy",
            // Copy as draw.io Diagram, DiaCraft's own row, after Copy.
            "CanvasCopyDrawio",
            "CanvasPaste",
            "CanvasDuplicate",
            "CanvasGroupMenu",
            "CanvasSwimlane",
            "CanvasContainer",
            "CanvasHyperlink",
            "CanvasAddComment",
            "CanvasEditText",
            "CanvasData",
            "CanvasFormatShape",
            "CanvasAltText",
        ]
    );
    for menu in [CANVAS_MENU, LANE_MENU] {
        let hyperlink = menu.iter().find(|c| c.id == "CanvasHyperlink").unwrap_or_else(|| panic!("CanvasHyperlink is missing"));
        assert_eq!((hyperlink.label, hyperlink.command), ("Hyperlink...", Some("window.hyperlinks")));
        let comment = menu.iter().find(|c| c.id == "CanvasAddComment").unwrap_or_else(|| panic!("CanvasAddComment is missing"));
        assert_eq!((comment.label, comment.command), ("Add Comment", Some("window.newComment")));
        let at = menu.iter().position(|c| c.id == "CanvasContainer").unwrap_or_else(|| panic!("CanvasContainer is missing"));
        assert_eq!(menu[at + 1].id, "CanvasHyperlink", "Hyperlink... follows Container");
        assert_eq!(menu[at + 2].id, "CanvasAddComment", "Add Comment follows Hyperlink...");
    }
}

/// A right click on a lone rectangle and Hyperlink... opens the Hyperlinks dialog for it.
#[test]
fn the_shape_menu_hyperlink_row_opens_the_dialog_for_the_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(is_enabled(&w, "menu.CanvasHyperlink"), "Hyperlink... is a live row of the shape's menu");
    press(&mut w, "menu.CanvasHyperlink");
    w.rest();
    let state = state(&w);
    assert!(state["hyperlinks"].is_object(), "the Hyperlinks dialog is open: {}", state["hyperlinks"]);
    assert_eq!(state["hyperlinks"]["id"].as_u64(), Some(u64::from(id)), "the dialog is for the shape right-clicked");
    assert!(w.state().element("links.address").is_some(), "the dialog's Address box is drawn");
    assert!(w.state().element("links.ok").is_some(), "and its OK button");
}

/// A right click on a rectangle and Add Comment opens the Comments pane with a box whose comment is on that shape.
#[test]
fn the_shape_menu_add_comment_row_opens_the_pane_for_the_shape() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    let id = shape_ids(&w)[0];
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(is_enabled(&w, "menu.CanvasAddComment"), "Add Comment is a live row of the shape's menu");
    press(&mut w, "menu.CanvasAddComment");
    w.rest();
    assert!(state(&w)["panes"].to_string().contains("comments"), "the Comments pane is open: {}", state(&w)["panes"]);
    assert!(w.state().element("comments.compose").is_some(), "the box a comment is typed in");
    type_text(&mut w, "Check this size");
    w.rest();
    press(&mut w, "comments.post");
    w.rest();
    let doc = w.state().session().document().unwrap();
    let comments: Vec<_> = doc.comments.iter().collect();
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0].shape, Some(id), "the comment is on the shape right-clicked");
}

/// A click on the row called `name`, and the window comes to rest: a menu row that opens a list opens it as well.
fn click_row(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    click(w, at);
    w.rest();
}

// ----: one Group submenu in the shape and lane menus ----------------------------------------------------------------

/// Both tables hold one Group menu in place of the Group and Ungroup rows, and its items are the Home tab's five.
#[test]
fn the_shape_and_lane_menus_hold_one_group_submenu_in_place_of_group_and_ungroup() {
    for menu in [CANVAS_MENU, LANE_MENU] {
        let group = menu.iter().find(|c| c.id == "CanvasGroupMenu").unwrap_or_else(|| panic!("CanvasGroupMenu is missing"));
        assert_eq!(group.label, "Group");
        assert_eq!(group.kind, Kind::Menu);
        let items: Vec<&str> = group.items.iter().map(|c| c.id).collect();
        assert_eq!(
            items,
            ["ObjectsGroup", "ObjectsUngroup", "ObjectsAddToGroup", "ObjectsRemoveFromGroup", "ObjectsConvertToGroup"],
            "the Home tab's Group menu, item for item"
        );
        assert!(!menu.iter().any(|c| c.id == "CanvasUngroup"), "Ungroup is no row of its own");
        assert!(!menu.iter().any(|c| c.id == "CanvasGroup"), "and neither is Group");
    }
}

/// A right click on one of two selected rectangles, Group, then Group in its list, makes one group.
#[test]
fn the_group_submenu_of_the_shape_menu_groups_the_two_rectangles() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    click_row(&mut w, "menu.CanvasGroupMenu");
    assert!(w.state().element("menu.ObjectsGroup").is_some(), "the Group list is open");
    assert!(is_enabled(&w, "menu.ObjectsGroup"));
    click_row(&mut w, "menu.ObjectsGroup");
    assert_eq!(shape_ids(&w).len(), 1, "two rectangles became one group");
    assert_eq!(w.state().selection().len(), 1, "the group is selected");
    assert!(!ids.contains(&w.state().selection()[0]), "a new shape");
}

// ----: the short menu of a click on no shape ------------------------------------------------------------------------

#[test]
fn the_blank_canvas_grid_menu_uses_the_existing_view_snap_and_page_settings() {
    let mut w = edit_window([1280.0, 900.0]);
    run_command(&mut w, "view.grid", json!({"on": true}));
    run_command(&mut w, "snap.set", json!({"snap": false, "grid": true}));
    assert_ne!(w.state().canvas_report().grid_lines, (0, 0), "the grid is drawn at the start");

    let open_grid = |w: &mut Window| {
        let blank = at(w, 3.0, 4.0);
        right_click(w, blank);
        click_row(w, "menu.CanvasGridMenu");
        for name in ["menu.CanvasShowGrid", "menu.CanvasSnapToGrid", "menu.CanvasGridSettings"] {
            assert!(is_enabled(w, name), "{name} is available without the View tab");
        }
    };
    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasShowGrid");
    assert_eq!(state(&w)["grid"], false);
    assert_eq!(w.state().canvas_report().grid_lines, (0, 0));

    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasShowGrid");
    assert_eq!(state(&w)["grid"], true);
    assert_ne!(w.state().canvas_report().grid_lines, (0, 0));

    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasSnapToGrid");
    let snap = w.state_mut().execute("snap.settings", &json!({})).unwrap();
    assert_eq!(snap["grid"], false, "the menu turns off just Snap to Grid");
    assert_eq!(snap["snap"], false, "the master Snap switch is untouched");
    assert_eq!(state(&w)["grid"], true, "the grid stays visible");

    run_command(&mut w, "page.add", json!({"name": "Second"}));
    run_command(&mut w, "page.ruler_grid", json!({"page": 2, "grid_x": "fixed", "min_spacing_x": 0.5}));
    run_command(&mut w, "page.select", json!({"id": 2}));
    open_grid(&mut w);
    click_row(&mut w, "menu.CanvasGridSettings");
    let dialog = state(&w)["rulerGrid"].clone();
    assert_eq!(dialog["page"], 2, "the menu opens the settings of the page on view");
    assert_eq!(dialog["x"]["grid"], "fixed");
}

/// A right click on a blank area of a page with one rectangle, nothing selected, gives the short menu: Copy live, Cut greyed, no
/// Group row; a right click on the rectangle still shows Group.
#[test]
fn a_right_click_on_no_shape_opens_the_short_empty_page_menu() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    run_command(&mut w, "edit.select", json!({"ids": []}));
    w.rest();
    let blank = at(&w, 8.5, 2.5);
    right_click(&mut w, blank);
    assert!(is_enabled(&w, "menu.CanvasCopy"), "Copy is live: it takes the page's shapes");
    assert!(!is_enabled(&w, "menu.CanvasCut"), "Cut is greyed with nothing selected");
    assert!(!is_enabled(&w, "menu.CanvasPaste"), "Paste is greyed with an empty clipboard");
    assert!(!is_enabled(&w, "menu.CanvasPasteSpecial"), "Paste Special... is greyed");
    assert!(!is_enabled(&w, "menu.CanvasHyperlink"), "Hyperlink... needs one shape");
    assert!(is_enabled(&w, "menu.CanvasAddComment"), "Add Comment is live on the page");
    assert!(
        w.state().element("menu.CanvasGroupMenu").is_none() && w.state().element("menu.CanvasGroup").is_none(),
        "the short menu has no Group row"
    );
    assert!(w.state().element("menu.CanvasContainer").is_none(), "and no Container row");
    key(&mut w, Key::Escape, Modifiers::NONE);
    let on_shape = at(&w, 4.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasGroupMenu").is_some(), "the rectangle's menu still has Group");
    assert!(w.state().element("menu.CanvasGridMenu").is_none(), "Grid belongs to the blank drawing area's menu");
}

// ----: the ribbon's right-click menu --------------------------------------------------------------------------------

/// A right click on the ribbon's tab row and body opens its menu: the two rows that run work and the two that need a Quick Access Toolbar
/// that can change are greyed. Customize the Ribbon... opens the Options dialog on Customize Ribbon, and Collapse the Ribbon folds the ribbon
/// away to the tab row.
#[test]
fn a_right_click_on_the_ribbon_opens_its_menu_and_its_two_live_rows_work() {
    let mut w = edit_window([1280.0, 900.0]);
    // The tab row: a right click on Home opens the four rows in the order.
    let tab = w.state().element("tab.Home").expect("the Home tab is drawn").rect.center();
    right_click(&mut w, tab);
    let names = ["menu.RibbonAddToQuickAccess", "menu.RibbonCustomize", "menu.RibbonCollapse", "menu.RibbonHideQuickAccess"];
    for name in names {
        assert!(w.state().element(name).is_some(), "{name} is a row of the ribbon's menu");
    }
    let y = |w: &Window, name: &str| w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y;
    assert!(y(&w, names[0]) < y(&w, names[1]) && y(&w, names[1]) < y(&w, names[2]) && y(&w, names[2]) < y(&w, names[3]), "the rows are in order");
    assert!(!is_enabled(&w, "menu.RibbonAddToQuickAccess"), "Add to Quick Access Toolbar has no command yet, so it is greyed");
    assert!(is_enabled(&w, "menu.RibbonCustomize"), "Customize the Ribbon... works");
    assert!(is_enabled(&w, "menu.RibbonCollapse"), "Collapse the Ribbon works");
    assert!(!is_enabled(&w, "menu.RibbonHideQuickAccess"), "Hide Quick Access Toolbar has no command yet, so it is greyed");
    key(&mut w, Key::Escape, Modifiers::NONE);

    // The body: Customize the Ribbon... opens Options on Customize Ribbon.
    let caption = w.state().element("ribbon.Home.caption.GroupClipboard").expect("the Home tab's first group has its caption").rect.center();
    right_click(&mut w, caption);
    press(&mut w, "menu.RibbonCustomize");
    w.rest();
    assert_eq!(state(&w)["options"].as_str(), Some("Customize Ribbon"), "the Options dialog is open on Customize Ribbon");
    assert!(w.state().element("options.ok").is_some(), "and the dialog is drawn");
    run_command(&mut w, "window.options", json!({"close": true}));

    // A second right click, and Collapse the Ribbon folds the ribbon to the tab row.
    right_click(&mut w, caption);
    press(&mut w, "menu.RibbonCollapse");
    w.rest();
    assert_eq!(state(&w)["ribbonCollapsed"].as_bool(), Some(true), "the ribbon is folded");
    assert!(w.state().element("ribbon.Home.caption.GroupClipboard").is_none(), "the body is gone");
    assert!(w.state().element("tab.Home").is_some(), "the tab row stays");
}

// ----: the shape menu's connector rows when the selection holds a connector -----------------------------------------

/// The connector menu's four routing rows, in its order: what a shape menu ends with when the selection holds a connector and another shape.
const CONNECTOR_ROWS: [&str; 4] =
    ["ConnectorRightAngleConnector", "ConnectorStraightConnector", "ConnectorCurvedConnector", "ConnectorResetConnector"];

fn page_id(w: &Window) -> u32 {
    w.state().session().document().unwrap().pages.get(0).unwrap().id
}

/// A rectangle dropped at `(x, y)` and a connector glued to it, running four inches to its right; both selected. → the two ids.
fn rectangle_with_a_connector(w: &mut Window, x: f64, y: f64) -> (u32, u32) {
    drag_tile_to(w, "Rectangle", x, y);
    let rectangle = shape_ids(w)[0];
    let page = page_id(w);
    let answer = w.state_mut().execute("connector.add", &json!({"from": {"id": rectangle}, "to": {"x": x + 4.0, "y": y}, "page": page})).unwrap();
    w.rest();
    let connector = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    run_command(w, "edit.select", json!({"ids": [rectangle, connector]}));
    w.rest();
    (rectangle, connector)
}

fn row_y(w: &Window, name: &str) -> f32 {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center().y
}

/// A rectangle with its glued connector selected, and a right click on the rectangle, gives the shape menu followed by Right-Angle
/// Connector, Straight Connector, Curved Connector and Reset Connector.
#[test]
fn v10_a_rectangle_and_its_glued_connector_end_the_shape_menu_with_the_four_connector_rows() {
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    assert_eq!(w.state().selection(), &[rectangle, connector], "the rectangle and its connector are selected");
    w.rest();
    let on_rectangle = at(&w, 4.0, 5.0);
    right_click(&mut w, on_rectangle);
    for name in ["menu.CanvasCut", "menu.CanvasGroupMenu", "menu.CanvasFormatShape", "menu.CanvasData"] {
        assert!(w.state().element(name).is_some(), "{name} is a row of the shape menu");
    }
    for name in CONNECTOR_ROWS {
        assert!(w.state().element(&format!("menu.{name}")).is_some(), "{name} follows the shape menu's rows");
    }
    let mut above = row_y(&w, "menu.CanvasData");
    for name in CONNECTOR_ROWS {
        let y = row_y(&w, &format!("menu.{name}"));
        assert!(y > above, "{name} is below the row above it: the shape menu ends with the connector rows");
        above = y;
    }
}

/// Two rectangles with no connector give none of the four; the shape menu is still the one shown.
#[test]
fn two_rectangles_with_no_connector_show_none_of_the_four_connector_rows() {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasCut").is_some(), "the shape menu is shown");
    for name in CONNECTOR_ROWS {
        assert!(w.state().element(&format!("menu.{name}")).is_none(), "{name} needs a connector in the selection");
    }
}

// ----: Data before Format Shape ------------------------------------------------------------------------------------

/// Two selected rectangles and a right click on one put Data immediately before Format Shape, and the lane's menu has the same tail.
/// A selection that holds a connector and another shape still ends with the connector rows, after the shape menu's last row.
#[test]
fn v11_data_sits_immediately_before_format_shape_and_the_connector_rows_still_come_last() {
    let shape: Vec<&str> = CANVAS_MENU.iter().map(|c| c.id).collect();
    let data = shape.iter().position(|id| *id == "CanvasData").unwrap_or_else(|| panic!("CANVAS_MENU has no Data"));
    assert_eq!(shape.get(data + 1), Some(&"CanvasFormatShape"), "Data is immediately before Format Shape");
    let lane: Vec<&str> = LANE_MENU.iter().map(|c| c.id).collect();
    let data = lane.iter().position(|id| *id == "CanvasData").unwrap_or_else(|| panic!("LANE_MENU has no Data"));
    assert_eq!(lane.get(data + 1), Some(&"CanvasFormatShape"), "the lane's Data is immediately before Format Shape");

    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 3.0, 5.0);
    drag_tile_to(&mut w, "Rectangle", 6.0, 5.0);
    let ids = shape_ids(&w);
    assert_eq!(ids.len(), 2);
    run_command(&mut w, "edit.select", json!({"ids": ids}));
    w.rest();
    let on_shape = at(&w, 3.0, 5.0);
    right_click(&mut w, on_shape);
    assert!(w.state().element("menu.CanvasData").is_some(), "Data is a row of the shape menu");
    assert!(w.state().element("menu.CanvasFormatShape").is_some(), "Format Shape is a row of the shape menu");
    assert!(row_y(&w, "menu.CanvasData") < row_y(&w, "menu.CanvasFormatShape"), "Data is drawn above Format Shape");
    key(&mut w, Key::Escape, Modifiers::NONE);

    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, connector) = rectangle_with_a_connector(&mut w, 3.0, 5.0);
    assert_eq!(w.state().selection(), &[rectangle, connector], "the rectangle and its connector are selected");
    w.rest();
    let on_rectangle = at(&w, 3.0, 5.0);
    right_click(&mut w, on_rectangle);
    let mut above = row_y(&w, "menu.CanvasAltText");
    for name in CONNECTOR_ROWS {
        let y = row_y(&w, &format!("menu.{name}"));
        assert!(y > above, "{name} is below the shape menu's last row: the connector rows still come last");
        above = y;
    }
}

/// A connector alone still gives the connector menu, unchanged, and no shape row.
#[test]
fn a_connector_alone_still_gives_the_connector_menu_unchanged() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, connector) = rectangle_with_a_connector(&mut w, 4.0, 5.0);
    run_command(&mut w, "edit.select", json!({"ids": [connector]}));
    w.rest();
    let on_connector = at(&w, 6.0, 5.0);
    right_click(&mut w, on_connector);
    let drawn: Vec<&str> = CONNECTOR_MENU.iter().map(|c| c.id).filter(|id| w.state().element(&format!("menu.{id}")).is_some()).collect();
    let want: Vec<&str> = CONNECTOR_MENU.iter().map(|c| c.id).collect();
    assert_eq!(drawn, want, "the connector menu, row for row");
    for name in ["menu.CanvasCut", "menu.CanvasFormatShape", "menu.CanvasData"] {
        assert!(w.state().element(name).is_none(), "{name} is no row of the connector's menu");
    }
}
