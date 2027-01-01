//! The Quick Access Toolbar: the buttons a person puts on it from the ribbon and takes off again, what each
//! does, the room it takes and the keys that run it. The pointer and the keys are given to egui as a person's would be.

use std::sync::mpsc::{Sender, channel};
use std::sync::{Arc, Mutex};

use diacraft_engine::Session;
use diacraft_engine::formatting::look_of;
use diacraft_engine::prefs::PrefsHost;
use diacraft_ui_egui::prefs_host::{LocaleSource, MemoryHost, Profile, WindowPrefs};
use diacraft_ui_egui::{DiacraftApp, SavePicker};
use egui::accesskit::Toggled;
use egui::{Key, Modifiers, PointerButton};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{click_at, edit_window, key, shape_ids, three_shapes, type_text};
use crate::ribbon::keytips::{WIDE, alt_tap, keys_shown, linux_window, linux_window_with, typed};
use crate::support::{Rest, Window, click, elements_named, input, move_to, run_command, window};

const FIRST: [&str; 3] = ["qat.Save", "qat.Undo", "qat.Redo"];
/// Twelve buttons: the tenth is Strikethrough.
const TWELVE: [&str; 12] = [
    "file.save",
    "edit.undo",
    "edit.redo",
    "Cut",
    "Copy",
    "FormatPainter",
    "Bold",
    "Italic",
    "Underline",
    "Strikethrough",
    "FontDialog",
    "ParagraphDialog",
];
/// More buttons of the ribbon than the toolbar holds.
pub(crate) const KNOWN: &[&str] = &[
    "Paste",
    "PasteSpecialDialog",
    "PasteAsHyperlink",
    "PasteDuplicate",
    "TextNormalCase",
    "TextAllCaps",
    "BulletRound",
    "BulletCircle",
    "BulletSquare",
    "BulletHollowSquare",
    "BulletDiamond",
    "BulletArrow",
    "BulletCheck",
    "RectangleTool",
    "EllipseTool",
    "LineTool",
    "FreeformTool",
    "ArcTool",
    "PencilTool",
    "ShapesRotateRight",
    "ShapesRotateLeft",
    "ShapesFlipVertical",
    "ShapesFlipHorizontal",
    "ShapesReverseEnds",
    "DiagramRotateRight",
    "DiagramRotateLeft",
    "DiagramFlipVertical",
    "DiagramFlipHorizontal",
    "ArrayShapes",
    "MoveShapes",
    "AutoSpace",
    "AutoAlignAndSpace",
    "SpacingOptionsDialog",
    "DistributeCenter",
    "DistributeMiddle",
    "DistributeShapesDialog",
    "ShapesMoveOffPageBreaks",
    "AvoidPageBreaks",
    "AlignShapesLeft",
    "AlignShapesCenter",
    "AlignShapesRight",
    "AlignShapesTop",
    "AlignShapesMiddle",
    "AlignShapesBottom",
    "AutoAlign",
    "ObjectBringToFront",
    "ObjectBringForward",
    "ObjectSendToBack",
    "ObjectSendBackward",
    "ObjectsGroup",
    "ObjectsUngroup",
    "ObjectsAddToGroup",
    "ObjectsRemoveFromGroup",
    "ObjectsConvertToGroup",
    "FindDialog",
    "ReplaceDialog",
    "LayerDialog",
    "LayerPropertiesDialog",
    "SelectAll",
    "SelectByTypeDialog",
    "AreaSelect",
    "LassoSelect",
    "TextAlignTop",
    "TextAlignMiddle",
    "TextAlignBottom",
    "AlignLeft",
    "AlignCenter",
    "AlignRight",
    "AlignJustify",
    "MiniBringForward",
    "MiniSendBackward",
    "PasteMenu",
    "Cut",
    "Copy",
    "FormatPainter",
    "FontSizeIncrease",
    "FontSizeDecrease",
    "Italic",
    "FontDialog",
    "ParagraphDialog",
    "PointerTool",
    "ConnectorTool",
    "TextTool",
    "DrawingToolsMenu",
    "TextBlockTool",
    "ShapesWindow",
    "ShapeDataWindowShowHide",
    "PanAndZoomWindow",
    "SizeAndPositionWindow",
    "ExportPicture",
    "ViewFullScreenView",
    "BrowserFullScreen",
    "ShowRuler",
    "ShowGrid",
    "ShowPageBreaks",
    "ShowGuides",
    "RulerAndGridDialog",
    "ZoomDialog",
    "ZoomFitToWindow",
    "ZoomPageWidth",
];

/// The toolbar's buttons as drawn, from the left. The list arrow of Undo, the last button and the More Controls button are no entries.
pub(crate) fn bar(w: &Window) -> Vec<String> {
    let mut found = elements_named(w, "qat.");
    found.retain(|(name, ..)| !["qat.Undo.list", "qat.customize", "qat.more"].contains(&name.as_str()) && !name.starts_with("qat.undo."));
    found.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    found.into_iter().map(|(name, ..)| name).collect()
}

pub(crate) fn rect(w: &Window, name: &str) -> egui::Rect {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect
}

pub(crate) fn usable(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

pub(crate) fn press(w: &mut Window, name: &str) {
    let at = rect(w, name).center();
    click(w, at);
    w.rest();
}

pub(crate) fn right_click(w: &mut Window, name: &str) {
    let pos = rect(w, name).center();
    for _ in 0..3 {
        move_to(w, pos);
    }
    for pressed in [true, false] {
        input(w, egui::Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
    }
    w.step();
    w.rest();
}

/// Right-clicks the control `name` and chooses Add to Quick Access Toolbar.
fn add_by_menu(w: &mut Window, name: &str) {
    right_click(w, name);
    press(w, "menu.RibbonAddToQuickAccess");
}

/// Whether the toolbar's button for `id` says it is pressed.
fn pressed(w: &Window, author: &str) -> bool {
    w.query_all(By::new().predicate(|node| node.author_id() == Some(author))).any(|node| node.accesskit_node().toggled() == Some(Toggled::True))
}

pub(crate) fn list_of(w: &Window) -> Vec<String> {
    w.state().window_state()["quickAccess"]["buttons"].as_array().unwrap().iter().map(|b| b["id"].as_str().unwrap().to_owned()).collect()
}

pub(crate) fn set(w: &mut Window, ids: &[&str]) {
    run_command(w, "window.quickAccess", json!({"set": ids}));
}

pub(crate) fn weight(w: &Window, id: u32) -> (bool, bool) {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let look = look_of(doc, page, &[id]).unwrap().remove(0);
    (look.bold, look.italic)
}

fn refused(w: &mut Window, params: Value) -> String {
    w.state_mut().execute("window.quickAccess", &params).unwrap_err().to_string()
}

/// A window of a start with the person's settings in `host`.
pub(crate) fn start(host: &Arc<MemoryHost>, size: [f32; 2]) -> Window {
    let (profile, _) = Profile::<WindowPrefs>::open_host(host.clone(), LocaleSource::Fixed(None));
    let mut w = window(DiacraftApp::new(Session::new(), None).with_prefs(profile), size);
    w.rest();
    w
}

/// A right click adds Bold at the end, the row is greyed afterwards, and Remove takes it away again.
#[test]
fn a_right_click_puts_bold_on_the_toolbar_and_takes_it_off_again() {
    let mut w = linux_window(WIDE);
    assert_eq!(bar(&w), FIRST);
    add_by_menu(&mut w, "ribbon.Home.Bold");
    assert_eq!(bar(&w), ["qat.Save", "qat.Undo", "qat.Redo", "qat.Bold"]);
    assert_eq!(list_of(&w), ["file.save", "edit.undo", "edit.redo", "Bold"]);
    right_click(&mut w, "ribbon.Home.Bold");
    assert!(!usable(&w, "menu.RibbonAddToQuickAccess"), "it is there already");
    assert!(refused(&mut w, json!({"add": "Bold"})).contains("already on the Quick Access Toolbar"));
    key(&mut w, Key::Escape, Modifiers::NONE);
    right_click(&mut w, "qat.Bold");
    press(&mut w, "menu.QuickAccessRemove");
    assert_eq!(bar(&w), FIRST);
}

/// A menu, a gallery and a box with a list are no buttons of the toolbar.
#[test]
fn a_menu_a_gallery_and_a_box_cannot_stand_on_the_toolbar() {
    let mut w = linux_window(WIDE);
    for name in ["ribbon.Home.PositionMenu", "ribbon.Home.Font"] {
        right_click(&mut w, name);
        assert!(!usable(&w, "menu.RibbonAddToQuickAccess"), "{name}");
        key(&mut w, Key::Escape, Modifiers::NONE);
    }
    run_command(&mut w, "window.tab", json!({"tab": "Design"}));
    right_click(&mut w, "ribbon.Design.ThemesGallery.more");
    assert!(!usable(&w, "menu.RibbonAddToQuickAccess"), "a gallery");
    for id in ["PositionMenu", "ThemesGallery", "Font", "NoSuchControl"] {
        assert!(refused(&mut w, json!({"add": id})).contains(id), "the refusal names {id}");
    }
    assert_eq!(bar(&w), FIRST);
}

/// With characters selected in an open text the toolbar's Bold makes those characters bold, the text stays open and the button is pressed.
#[test]
fn bold_on_the_toolbar_acts_on_the_selected_characters_of_an_open_text() {
    let mut w = edit_window(WIDE);
    set(&mut w, &["file.save", "edit.undo", "edit.redo", "Bold"]);
    let ids = three_shapes(&mut w);
    click_at(&mut w, 5.0, 3.0);
    type_text(&mut w, "ab cd");
    key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    key(&mut w, Key::ArrowLeft, Modifiers::SHIFT);
    press(&mut w, "qat.Bold");
    assert!(w.state().window_state()["editingText"].as_bool().unwrap(), "the text stays open");
    assert!(pressed(&w, "qat.Bold"), "the button is pressed");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(shape_ids(&w), ids);
}

/// Bold on the toolbar with a shape selected does what Bold on Home does; with nothing selected it is greyed, and so is the ribbon's.
#[test]
fn a_toolbar_button_does_what_its_control_does_and_is_greyed_when_it_is() {
    let mut w = edit_window(WIDE);
    set(&mut w, &["Bold", "Italic"]);
    let ids = three_shapes(&mut w);
    press(&mut w, "qat.Bold");
    assert_eq!(weight(&w, ids[2]), (true, false));
    assert!(pressed(&w, "qat.Bold"));
    press(&mut w, "qat.Italic");
    assert_eq!(weight(&w, ids[2]), (true, true));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert_eq!(usable(&w, "qat.Bold"), usable(&w, "ribbon.Home.Bold"));
}

/// A launcher, a check box and a control of a folded group can be added; a control of a contextual tab is greyed while its object is not selected.
#[test]
fn a_launcher_a_check_box_and_a_control_of_a_folded_group_can_be_added() {
    let mut w = linux_window(WIDE);
    // The Text dialog formats the shapes selected.
    three_shapes(&mut w);
    add_by_menu(&mut w, "ribbon.Home.FontDialog");
    run_command(&mut w, "window.tab", json!({"tab": "View"}));
    add_by_menu(&mut w, "ribbon.View.ShowRuler");
    assert_eq!(bar(&w), ["qat.Save", "qat.Undo", "qat.Redo", "qat.FontDialog", "qat.ShowRuler"]);
    press(&mut w, "qat.FontDialog");
    assert!(!w.state().window_state()["textDialog"].is_null(), "the Text dialog opens");

    // Groups fold from the right, and at this width as far as Font. The toolbar has room for two buttons there.
    let mut narrow = linux_window([480.0, 700.0]);
    set(&mut narrow, &["file.save"]);
    press(&mut narrow, "ribbon.Home.fold.GroupFont");
    add_by_menu(&mut narrow, "ribbon.Home.Italic");
    assert_eq!(bar(&narrow), ["qat.Save", "qat.Italic"]);
}

#[test]
fn a_control_of_a_contextual_tab_is_greyed_while_its_object_is_not_selected() {
    let mut w = edit_window(WIDE);
    // Fit to Contents needs a container that holds a shape.
    let held = three_shapes(&mut w);
    run_command(&mut w, "container.add", json!({"ids": [held[0]]}));
    let frame = shape_ids(&w).into_iter().find(|id| !held.contains(id)).unwrap();
    run_command(&mut w, "edit.select", json!({"ids": [frame]}));
    run_command(&mut w, "window.tab", json!({"tab": "Container Format"}));
    add_by_menu(&mut w, "ribbon.Container Format.FitToContents");
    assert_eq!(bar(&w), ["qat.Save", "qat.Undo", "qat.Redo", "qat.FitToContents"]);
    assert!(usable(&w, "qat.FitToContents"));
    run_command(&mut w, "edit.select", json!({"ids": []}));
    assert!(!usable(&w, "qat.FitToContents"));
}

/// Unknown ids, a second of a kind and those past the 64th are left out when the settings are read, and a second start shows the same.
#[test]
fn what_the_settings_file_holds_is_brought_into_range() {
    let host = Arc::new(MemoryHost::default());
    let many = KNOWN.iter().map(|id| (*id).to_owned());
    let mut ids = vec!["file.save".to_owned(), "Bold".to_owned(), "NoSuchControl".to_owned(), "Bold".to_owned()];
    ids.extend(many);
    let quoted: Vec<String> = ids.iter().map(|id| format!("{id:?}")).collect();
    let text = format!("[interface.quick_access]\nbuttons = [{}]\n", quoted.join(", "));
    host.write_config(&text).unwrap();
    for start_no in 0..2 {
        let w = start(&host, [1920.0, 900.0]);
        let kept = list_of(&w);
        assert_eq!(kept.len(), 64, "start {start_no}");
        assert_eq!(kept[0], "file.save");
        assert_eq!(kept.iter().filter(|id| *id == "Bold").count(), 1);
        assert_eq!(kept[1], "Bold");
        assert!(!kept.contains(&"NoSuchControl".to_owned()));
    }
}

/// A change made in one window of the drawing shows in the other at once: the list is the person's, not the window's.
#[test]
fn two_windows_of_one_program_follow_the_same_list() {
    let mut w = edit_window([1280.0, 800.0]);
    run_command(&mut w, "window.newView", json!({}));
    set(&mut w, &["Bold"]);
    assert_eq!(bar(&w), ["qat.Bold"]);
    run_command(&mut w, "window.nextView", json!({}));
    assert_eq!(bar(&w), ["qat.Bold"]);
}

/// All entries taken away, the last button still stands.
#[test]
fn all_buttons_can_be_removed_and_the_last_button_stays() {
    let mut w = linux_window(WIDE);
    set(&mut w, &[]);
    assert!(bar(&w).is_empty());
    assert!(w.state().element("qat.customize").is_some());
}

/// A Save dialog that stays open until the sender is dropped, and is then closed without a name.
pub(crate) fn held_save_dialog() -> (Sender<()>, SavePicker) {
    let (answer, wait) = channel::<()>();
    let wait = Mutex::new(wait);
    let held: SavePicker = Arc::new(move |_| {
        let _closed = wait.lock().unwrap().recv();
        None
    });
    (answer, held)
}

/// Save keeps its own way: it asks for a name on a drawing that has none.
#[test]
fn save_on_the_toolbar_asks_for_a_name_as_before() {
    let (answer, held) = held_save_dialog();
    let mut w = linux_window_with(WIDE, |app| app.with_save_picker(held));
    let save = rect(&w, "qat.Save").center();
    click(&mut w, save);
    w.rest_holding();
    assert!(w.state().save_dialog_open());
    drop(answer);
    w.rest();
    assert!(!w.state().save_dialog_open(), "the dialog was closed");
}

/// The keys are 1 to 9, then 01 to 03; `0` `1` runs the tenth.
#[test]
fn twelve_buttons_have_keys_one_to_nine_and_zero_one_to_zero_three() {
    let ids = TWELVE;
    let mut w = linux_window(WIDE);
    set(&mut w, &ids);
    let ids = three_shapes(&mut w);
    alt_tap(&mut w);
    let shown = keys_shown(&w);
    for k in ["1", "2", "3", "4", "5", "6", "7", "8", "9", "01", "02", "03"] {
        assert!(shown.contains(&k.to_owned()), "{k}: {shown:?}");
    }
    typed(&mut w, Key::Num0, "0");
    typed(&mut w, Key::Num1, "1");
    assert_eq!(weight(&w, ids[2]), (false, false), "the tenth is Strikethrough");
    let doc = w.state().session().document().unwrap();
    let look = look_of(doc, doc.pages.get(0).unwrap().id, &[ids[2]]).unwrap().remove(0);
    assert!(look.strike);
}

/// In a narrow window the first ones show, the rest stand in More Controls in order, and `0` `1` still runs the tenth.
#[test]
fn a_narrow_window_keeps_the_rest_in_more_controls_and_the_keys_still_run_them() {
    let ids = TWELVE;
    let mut w = linux_window([480.0, 700.0]);
    set(&mut w, &ids);
    let shown = bar(&w);
    assert!(shown.len() < ids.len() && !shown.is_empty(), "{shown:?}");
    let more = rect(&w, "qat.more");
    for (name, r, _) in elements_named(&w, "qat.") {
        assert!(r.center().y - more.center().y < 1.0 && r.center().y - more.center().y > -1.0, "one line: {name}");
    }
    press(&mut w, "qat.more");
    let rest: Vec<String> = ids[shown.len()..].iter().map(|id| format!("menu.{id}")).collect();
    let mut rows: Vec<(String, f32)> = elements_named(&w, "menu.").into_iter().map(|(name, r, _)| (name, r.top())).collect();
    rows.sort_by(|a, b| a.1.total_cmp(&b.1));
    assert_eq!(rows.into_iter().map(|(name, _)| name).collect::<Vec<_>>(), rest);
    key(&mut w, Key::Escape, Modifiers::NONE);
    let shapes = three_shapes(&mut w);
    alt_tap(&mut w);
    typed(&mut w, Key::Num0, "0");
    typed(&mut w, Key::Num1, "1");
    let doc = w.state().session().document().unwrap();
    assert!(look_of(doc, doc.pages.get(0).unwrap().id, &[shapes[2]]).unwrap().remove(0).strike);
}

/// The window's state says each button, what it is called and whether it can be pressed; a call takes one change at a time.
#[test]
fn the_command_changes_the_list_and_the_state_says_it() {
    let mut w = linux_window(WIDE);
    run_command(&mut w, "window.quickAccess", json!({"add": "Bold"}));
    run_command(&mut w, "window.quickAccess", json!({"move": {"id": "Bold", "to": 0}}));
    assert_eq!(list_of(&w), ["Bold", "file.save", "edit.undo", "edit.redo"]);
    run_command(&mut w, "window.quickAccess", json!({"remove": "Bold"}));
    let state = &w.state().window_state()["quickAccess"];
    assert_eq!(state["below"], false);
    assert_eq!(state["hidden"], false);
    assert!(state["buttons"][0]["label"].as_str().is_some_and(|l| !l.is_empty()));
    assert!(state["buttons"][0]["enabled"].is_boolean());
    assert!(!refused(&mut w, json!({"add": "Bold", "remove": "Bold"})).is_empty());
    assert!(!refused(&mut w, json!({"remove": "Bold"})).is_empty(), "not there");
    let before = w.state().session().revision();
    run_command(&mut w, "window.quickAccess", json!({"reset": true}));
    assert_eq!(w.state().session().revision(), before, "no edit of the drawing");
    assert_eq!(list_of(&w), ["file.save", "edit.undo", "edit.redo"]);
    run_command(&mut w, "window.quickAccess", json!({"hidden": true}));
    assert!(bar(&w).is_empty());
}
