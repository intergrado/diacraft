//! The Behavior dialog's Double-Click tab: what it shows, what OK
//! writes in one undo step, what a double click then does, and the helpers the tests of the other tabs use.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use serde_json::{Value as Json, json};

use crate::edit::text::editing::{click_at, edit_window, edit_window_on, legacy_drop, type_text};
use crate::support::{Rest, Window, press, run_command};

/// The dialog as the window state tells it.
pub(super) fn dialog(w: &Window) -> Json {
    w.state().window_state()["behavior"].clone()
}

pub(super) fn doc(w: &Window) -> &Document {
    w.state().session().document().unwrap()
}

/// The formula of the shape's own `EventDblClick`.
pub(super) fn event(w: &Window, id: u32) -> Option<String> {
    let d = doc(w);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
    shape.sheet.cell("EventDblClick").and_then(|c| c.formula.text().map(str::to_owned))
}

pub(super) fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

pub(super) fn next_undo(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label().map(str::to_owned))
}

pub(super) fn select(w: &mut Window, ids: &[u32]) {
    run_command(w, "edit.select", json!({"ids": ids}));
}

pub(super) fn open(w: &mut Window) {
    run_command(w, "window.behavior", json!({}));
    w.rest();
}

pub(super) fn ok(w: &mut Window) {
    press(w, "behavior.ok");
    w.rest();
}

/// A double click at (`x`, `y`) of the page, after more than half a second so that its first press is not counted with the press that closed a dialog.
fn double_click_page(w: &mut Window, x: f64, y: f64) {
    for _ in 0..40 {
        w.step();
    }
    click_at(w, x, y);
    click_at(w, x, y);
}

/// A plain Rectangle of Basic Shapes, which holds no `ObjType`, at (`x`, `y`). The legacy boxes are placeable already.
pub(super) fn plain_box(w: &mut Window, x: f64, y: f64) -> u32 {
    let made = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": x, "y": y})).unwrap();
    w.rest();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// A window with two boxes at (3, 6) and (8, 6) joined by a connector, and a third box `d` at (3, 2) that nothing is glued to.
pub(super) fn drawing() -> (Window, u32, u32, u32, u32) {
    let mut w = edit_window([1280.0, 1000.0]);
    let a = legacy_drop(&mut w, "rectangle", 3.0, 6.0);
    let b = legacy_drop(&mut w, "rectangle", 8.0, 6.0);
    let made = w.state_mut().execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    let c = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let d = plain_box(&mut w, 3.0, 2.0);
    (w, a, b, c, d)
}

/// Whether the control is drawn and live.
pub(super) fn live(w: &Window, name: &str) -> bool {
    w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).enabled
}

/// Opens the dialog on `ids` and goes to the tab `tab`.
pub(super) fn open_on(w: &mut Window, ids: &[u32], tab: &str) {
    select(w, ids);
    open(w);
    press(w, &format!("behavior.tab.{tab}"));
}

#[test]
fn the_double_click_tab_marks_the_default_and_greys_what_diacraft_cannot_do() {
    let (mut w, a, ..) = drawing();
    open_on(&mut w, &[a], "double_click");
    assert_eq!((dialog(&w)["tab"].as_str(), dialog(&w)["choices"]["double_click"].as_str()), (Some("double_click"), Some("default")));
    for word in ["default", "nothing", "text", "sheet", "help", "page"] {
        assert!(live(&w, &format!("behavior.choice.double_click.{word}")), "{word}");
    }
    for word in ["group_window", "custom", "ole_verb", "macro"] {
        assert!(!live(&w, &format!("behavior.choice.double_click.{word}")), "{word} is greyed");
    }
    assert!(!live(&w, "behavior.text.help_text"), "the help box waits for the choice");
    assert!(!live(&w, "behavior.list.goto_page") && !live(&w, "behavior.box.new_window"), "the page list waits too");
    press(&mut w, "behavior.cancel");
}

/// The cell of *Perform no action* is the value 0 and no formula, and a double click then does nothing.
#[test]
fn perform_no_action_is_one_step_and_the_dialog_shows_it_again() {
    let (mut w, _, _, _, d) = drawing();
    let before = steps(&w);
    open_on(&mut w, &[d], "double_click");
    press(&mut w, "behavior.choice.double_click.nothing");
    ok(&mut w);
    assert!(dialog(&w).is_null(), "OK closes the dialog");
    assert_eq!((steps(&w), next_undo(&w).as_deref()), (before + 1, Some("Behavior Properties")));
    assert_eq!(event(&w, d), None, "a value and no formula");
    open_on(&mut w, &[d], "double_click");
    assert_eq!(dialog(&w)["choices"]["double_click"], json!("nothing"), "the dialog shows what was chosen");
    press(&mut w, "behavior.cancel");
    double_click_page(&mut w, 3.0, 2.0);
    assert_eq!(w.state().window_state()["editingText"], json!(false), "no text box opens");
    assert_eq!(w.state().ui_panics(), 0);
}

/// The choice is live for a group, and once OK has written it a double click on the group shows it in a window of its own, which is no step.
#[test]
fn open_group_in_new_window_is_live_for_a_group_and_a_double_click_opens_the_window() {
    let (mut w, a, b, _, _) = drawing();
    let made = w.state_mut().execute("shape.group", &json!({"ids": [a, b]})).unwrap();
    let g = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    open_on(&mut w, &[g], "double_click");
    assert!(live(&w, "behavior.choice.double_click.group_window"));
    press(&mut w, "behavior.choice.double_click.group_window");
    ok(&mut w);
    assert_eq!(event(&w, g).as_deref(), Some("OPENGROUPWIN()"));
    // Nothing selected, so that the first click takes the group and not a member of it.
    run_command(&mut w, "edit.select", json!({"ids": []}));
    let before = steps(&w);
    double_click_page(&mut w, 3.0, 6.0);
    let views = w.state().window_state()["views"].clone();
    let front = views["list"].as_array().unwrap().iter().find(|view| view["view"] == views["active"]).unwrap();
    assert_eq!((front["document"].clone(), front["group"]["id"].clone()), (json!("group"), json!(g)));
    assert_eq!((steps(&w), w.state().notice()), (before, None), "it is no step, and nothing is to be said");
}

#[test]
fn open_the_shapesheet_opens_it_on_a_double_click() {
    let (mut w, _, _, _, d) = drawing();
    open_on(&mut w, &[d], "double_click");
    press(&mut w, "behavior.choice.double_click.sheet");
    ok(&mut w);
    assert_eq!(event(&w, d).as_deref(), Some("OPENSHEETWIN()"));
    assert_eq!(w.state().window_state()["sheet"]["open"], json!(false));
    double_click_page(&mut w, 3.0, 2.0);
    assert_eq!(w.state().window_state()["sheet"]["open"], json!(true), "the ShapeSheet of the shape is open");
    assert_eq!(w.state().window_state()["editingText"], json!(false));
}

#[test]
fn go_to_a_page_shows_it_on_a_double_click_in_a_window_of_its_own_when_asked() {
    let (mut w, _, _, _, d) = drawing();
    run_command(&mut w, "page.add", json!({"name": "Plans"}));
    run_command(&mut w, "page.select", json!({"id": 1}));
    open_on(&mut w, &[d], "double_click");
    press(&mut w, "behavior.choice.double_click.page");
    press(&mut w, "behavior.list.goto_page");
    press(&mut w, "behavior.list.goto_page.Plans");
    press(&mut w, "behavior.box.new_window");
    assert_eq!(dialog(&w)["text"]["goto_page"], json!("Plans"));
    ok(&mut w);
    assert_eq!(event(&w, d).as_deref(), Some(r#"OPENPAGE("Plans")"#));
    double_click_page(&mut w, 3.0, 2.0);
    let views = w.state().window_state()["views"].clone();
    assert_eq!(views["list"].as_array().map(Vec::len), Some(2), "a window of its own: {views}");
    let page = doc(&w).pages.iter().find(|p| p.name.as_ref() == "Plans").map(|p| p.id).unwrap();
    assert_eq!(w.state().window_state()["page"], json!(page), "and it shows the page");
}

#[test]
fn display_help_keeps_its_words_and_a_double_click_says_that_no_help_file_opens() {
    let (mut w, _, _, _, d) = drawing();
    open_on(&mut w, &[d], "double_click");
    press(&mut w, "behavior.choice.double_click.help");
    press(&mut w, "behavior.text.help_text");
    type_text(&mut w, "guide.chm!rooms");
    ok(&mut w);
    assert_eq!(event(&w, d).as_deref(), Some(r#"HELP("guide.chm!rooms")"#));
    double_click_page(&mut w, 3.0, 2.0);
    assert!(w.state().notice().is_some_and(|n| n.contains("help file")), "{:?}", w.state().notice());
    assert_eq!(w.state().window_state()["editingText"], json!(false));
}

/// A custom formula that the dialog does not know shows marked and greyed, and OK leaves it as it is.
#[test]
fn a_custom_formula_shows_marked_and_ok_leaves_it() {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    session.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 6.0})).unwrap();
    let id = session.document().unwrap().pages.get(0).unwrap().shapes.iter().next().unwrap().id;
    session
        .edit("event", |d| {
            let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
            let cell = Cell::with_formula("SETF(GETREF(User.a),1)", Some(CellValue::from_text("0")));
            d.write_cell(&sheet, &CellAddr::direct("EventDblClick"), CellEdit::Cell(cell), WriteOrigin::Automation).unwrap();
            Ok(())
        })
        .unwrap();
    let mut w = edit_window_on(session, [1280.0, 1000.0]);
    let before = steps(&w);
    open_on(&mut w, &[id], "double_click");
    assert_eq!(dialog(&w)["choices"]["double_click"], json!("custom"));
    ok(&mut w);
    assert_eq!(steps(&w), before, "nothing was changed, so nothing is written");
    assert_eq!(event(&w, id).as_deref(), Some("SETF(GETREF(User.a),1)"));
}

#[test]
fn shapes_that_differ_show_no_choice_and_are_written_only_when_a_person_chooses() {
    let (mut w, a, _, _, d) = drawing();
    run_command(&mut w, "shape.set_behavior", json!({"ids": [a], "double_click": "sheet"}));
    let before = steps(&w);
    open_on(&mut w, &[a, d], "double_click");
    assert_eq!(dialog(&w)["choices"]["double_click"], Json::Null, "they differ");
    ok(&mut w);
    assert_eq!(steps(&w), before, "a field nobody touched writes nothing");
    open_on(&mut w, &[a, d], "double_click");
    press(&mut w, "behavior.choice.double_click.text");
    ok(&mut w);
    assert_eq!((event(&w, a).as_deref(), event(&w, d).as_deref()), (Some("OPENTEXTWIN()"), Some("OPENTEXTWIN()")));
    assert_eq!(steps(&w), before + 1);
}
