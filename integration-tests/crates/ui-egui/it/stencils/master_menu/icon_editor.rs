//! Edit Icon, the editor of a master's icon: what it opens on, how the pointer and the keys draw, From Shape, OK, and a master that goes away (`window.iconEditor`).
//!
//! Each test names the wrong result it catches.

use egui::accesskit::Role;
use egui::{Event, Key, Modifiers, PointerButton, Pos2, Rect};
use egui_kittest::kittest::{By, NodeT, Queryable};
use serde_json::{Value, json};

use crate::edit::text::editing::{drag_tile_to, edit_window, key};
use crate::support::{Rest, Window, press, run_command};

/// A window whose drawing holds the master 1, the Rectangle that was dragged on the page, with no icon.
fn a_drawing() -> Window {
    let mut w = edit_window([1280.0, 900.0]);
    drag_tile_to(&mut w, "Rectangle", 4.0, 5.0);
    w
}

fn open(w: &mut Window) {
    run_command(w, "window.iconEditor", json!({"master": 1}));
    w.rest();
}

fn editor(w: &Window) -> Value {
    w.state().window_state()["iconEditor"].clone()
}

/// The pixels the editor holds, `rows[y][x]`.
fn held(w: &Window) -> Value {
    editor(w)["pixels"].clone()
}

/// The icon the drawing's master 1 has, or `null`.
fn stored(w: &mut Window) -> Value {
    w.state_mut().execute("master.icon_pixels", &json!({"master": 1})).unwrap()["pixels"].clone()
}

fn steps(w: &Window) -> usize {
    w.state().session().history().map_or(0, |h| h.undo_len())
}

fn picture(w: &Window) -> Rect {
    w.state().element("icon_editor.picture").expect("the picture is drawn").rect
}

/// The middle of the point at column `x` of row `y`.
fn point(w: &Window, x: i32, y: i32) -> Pos2 {
    let rect = picture(w);
    let cell = rect.width() / 32.0;
    rect.min + egui::vec2((x as f32 + 0.5) * cell, (y as f32 + 0.5) * cell)
}

fn pointer(w: &mut Window, at: Pos2, button: PointerButton, pressed: bool) {
    w.input_mut().events.push(Event::PointerButton { pos: at, button, pressed, modifiers: Modifiers::NONE });
    w.step();
}

/// A press and release of `button` on the point at (`x`, `y`).
fn tap(w: &mut Window, x: i32, y: i32, button: PointerButton) {
    let at = point(w, x, y);
    w.input_mut().events.push(Event::PointerMoved(at));
    w.step();
    pointer(w, at, button, true);
    pointer(w, at, button, false);
    w.rest();
}

/// A drag of the left button from one point to the other, in one move.
fn stroke(w: &mut Window, from: (i32, i32), to: (i32, i32)) {
    let (start, end) = (point(w, from.0, from.1), point(w, to.0, to.1));
    w.input_mut().events.push(Event::PointerMoved(start));
    w.step();
    pointer(w, start, PointerButton::Primary, true);
    w.input_mut().events.push(Event::PointerMoved(end));
    w.step();
    pointer(w, end, PointerButton::Primary, false);
    w.rest();
}

/// A picture of nothing but clear points, stored as the icon of the master 1.
fn clear_the_icon(w: &mut Window) {
    let rows = vec![vec![Value::Null; 32]; 32];
    w.state_mut().execute("master.icon", &json!({"master": 1, "pixels": rows})).unwrap();
    w.rest();
}

/// The points of `rows` that are not clear, as `(column, row)`.
fn marks(rows: &Value) -> Vec<(usize, usize)> {
    (0..32).flat_map(|y| (0..32).map(move |x| (x, y))).filter(|&(x, y)| !rows[y][x].is_null()).collect()
}

fn is_near(colour: &Value, wanted: [u8; 3]) -> bool {
    let Some(text) = colour.as_str() else { return false };
    let part = |at: usize| u8::from_str_radix(&text[at..at + 2], 16).unwrap();
    [part(1), part(3), part(5)].iter().zip(wanted).all(|(got, want)| got.abs_diff(want) <= 2)
}

/// The pencil on the point (3, 4) with the left color, and the right button at (5, 4) with Transparent: OK stores those two changes and no other. Catches a picture stored upside down,
/// a right button that draws black and a point painted beside the one pressed.
#[test]
fn the_pencil_paints_the_point_pressed_and_ok_stores_it() {
    let mut w = a_drawing();
    open(&mut w);
    let before = held(&w);
    tap(&mut w, 3, 4, PointerButton::Primary);
    tap(&mut w, 5, 4, PointerButton::Secondary);
    press(&mut w, "icon_editor.ok");
    w.rest();
    assert_eq!(editor(&w), Value::Null, "the dialog is closed");
    let now = stored(&mut w);
    let mut wanted = before;
    wanted[4][3] = json!("#000000");
    wanted[4][5] = Value::Null;
    assert_eq!(now, wanted);
}

/// The bucket fills a closed region and stops at its edge; the region outside it takes the fill up to the corners of the picture; a fill of the whole picture ends. Catches a fill that leaks
/// through a corner of the outline, one that stops short of the edges and one that never ends.
#[test]
fn the_bucket_fills_a_closed_region_and_stops_at_its_edge() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    for (from, to) in [((5, 5), (10, 5)), ((10, 5), (10, 10)), ((10, 10), (5, 10)), ((5, 10), (5, 5))] {
        stroke(&mut w, from, to);
    }
    press(&mut w, "icon_editor.bucket");
    tap(&mut w, 7, 7, PointerButton::Primary);
    let rows = held(&w);
    assert_eq!(marks(&rows).len(), 36, "the outline and the inside of the box: a 6 by 6 square");
    assert!(rows[0][0].is_null() && rows[31][31].is_null());
    tap(&mut w, 0, 0, PointerButton::Primary);
    let rows = held(&w);
    assert_eq!(marks(&rows).len(), 32 * 32, "outside the box is filled to the corners too");
    tap(&mut w, 16, 16, PointerButton::Secondary);
    assert_eq!(marks(&held(&w)).len(), 0, "the whole picture, of one color, is cleared at once");
}

/// A fast stroke leaves no hole, and one Undo of the editor takes it back whole. Catches a stroke of separate dots and an undo point by point.
#[test]
fn a_stroke_leaves_no_hole_and_is_one_step_of_the_editors_undo() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    stroke(&mut w, (0, 0), (31, 13));
    let drawn = marks(&held(&w));
    assert_eq!(drawn.len(), 32, "one point a column");
    let mut by_column: Vec<(usize, usize)> = drawn.clone();
    by_column.sort_unstable();
    assert!(by_column.windows(2).all(|pair| pair[1].0 == pair[0].0 + 1 && pair[1].1.abs_diff(pair[0].1) <= 1), "{by_column:?}");
    assert_eq!((by_column[0], by_column[31]), ((0, 0), (31, 13)));
    press(&mut w, "icon_editor.undo");
    w.rest();
    assert_eq!(marks(&held(&w)).len(), 0);
    press(&mut w, "icon_editor.redo");
    w.rest();
    assert_eq!(marks(&held(&w)), drawn);
}

/// A stroke that leaves the picture and comes back goes on. Catches a stroke that ends at the edge.
#[test]
fn a_stroke_that_leaves_the_picture_comes_back() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    let (start, out, back) = (point(&w, 1, 1), point(&w, 40, 1), point(&w, 1, 3));
    pointer(&mut w, start, PointerButton::Primary, true);
    w.input_mut().events.push(Event::PointerMoved(out));
    w.step();
    w.input_mut().events.push(Event::PointerMoved(back));
    w.step();
    pointer(&mut w, back, PointerButton::Primary, false);
    w.rest();
    let rows = held(&w);
    assert!(!rows[1][31].is_null() && !rows[3][1].is_null(), "drawn to the edge on the way out, and back to where the pointer returned");
}

/// The box of the black points that meshes painted inside `area` in the last frame.
fn painted_black(w: &Window, area: Rect) -> Option<Rect> {
    fn walk(shape: &egui::Shape, area: Rect, found: &mut Vec<Pos2>) {
        match shape {
            egui::Shape::Vec(all) => all.iter().for_each(|one| walk(one, area, found)),
            egui::Shape::Mesh(mesh) => {
                found.extend(mesh.vertices.iter().filter(|v| v.color == egui::Color32::BLACK && area.contains(v.pos)).map(|v| v.pos));
            }
            _ => {}
        }
    }
    let mut points = Vec::new();
    w.output().shapes.iter().for_each(|clipped| walk(&clipped.shape, area, &mut points));
    (!points.is_empty()).then(|| Rect::from_points(&points))
}

/// The icon beside the squares is as large as it is, a point of the picture one point of the window. Catches a preview that paints nothing, as a square of one point that is filled does.
#[test]
fn the_icon_is_shown_beside_the_squares_at_its_true_size() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    stroke(&mut w, (0, 0), (31, 0));
    let preview = w.state().element("icon_editor.preview").expect("the preview is drawn").rect;
    let painted = painted_black(&w, preview).expect("the black row is painted");
    assert_eq!((painted.width(), painted.height()), (32.0, 1.0), "{painted:?} in {preview:?}");
}

/// From Shape puts the picture of the master's shapes into the editor and writes nothing: the drawing's revision stays and Cancel leaves the master as it was. Catches a button that runs
/// Update Icon.
#[test]
fn from_shape_changes_the_editors_picture_alone() {
    let mut w = a_drawing();
    // The master's shape is filled red in its window, and the window's changes go into the master.
    w.state_mut().execute("master.edit", &json!({"master": 1})).unwrap();
    let id = w.state_mut().execute("master.parts", &json!({})).unwrap()["shapes"][0]["id"].clone();
    w.state_mut().execute("sheet.set_cell", &json!({"id": id, "page": 1, "cell": "FillForegnd", "formula": "RGB(255,0,0)"})).unwrap();
    w.state_mut().execute("master.close", &json!({"update": true})).unwrap();
    w.rest();
    clear_the_icon(&mut w);
    open(&mut w);
    let revision = w.state().session().revision();
    assert_eq!(marks(&held(&w)).len(), 0);
    press(&mut w, "icon_editor.from_shape");
    w.rest();
    let rows = held(&w);
    assert!(is_near(&rows[16][16], [255, 0, 0]), "the middle: {}", rows[16][16]);
    assert_eq!(w.state().session().revision(), revision, "nothing is written");
    press(&mut w, "icon_editor.cancel");
    w.rest();
    assert_eq!(marks(&stored(&mut w)).len(), 0, "Cancel leaves the master as it was");
}

/// OK with no change adds no step to the drawing; OK with one adds one step, and one Undo of the drawing gives the old icon back. Catches a command sent for no change, and a picture stored
/// point by point.
#[test]
fn ok_is_one_step_of_the_drawing_and_none_for_no_change() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    let (before, old) = (steps(&w), stored(&mut w));
    open(&mut w);
    press(&mut w, "icon_editor.ok");
    w.rest();
    assert_eq!(steps(&w), before, "no change, no step");
    open(&mut w);
    stroke(&mut w, (2, 2), (6, 6));
    stroke(&mut w, (8, 8), (12, 8));
    press(&mut w, "icon_editor.ok");
    w.rest();
    assert_eq!(steps(&w), before + 1);
    run_command(&mut w, "edit.undo", json!({}));
    assert_eq!(stored(&mut w), old);
}

/// Enter is OK and Escape is Cancel. Catches an Enter that the picture, which holds the keyboard, takes for itself.
#[test]
fn enter_is_ok_and_escape_is_cancel() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    tap(&mut w, 3, 3, PointerButton::Primary);
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert_eq!(editor(&w), Value::Null);
    assert_eq!(marks(&stored(&mut w)).len(), 0, "Escape keeps nothing");
    open(&mut w);
    tap(&mut w, 3, 3, PointerButton::Primary);
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(editor(&w), Value::Null);
    assert_eq!(marks(&stored(&mut w)), [(3, 3)]);
}

/// Open, move, paint and OK by keyboard alone: the arrows move a marked point, Space paints it with the left color and Shift+Space with the right one, and the picture says where the mark
/// is and its color. Catches a picture that loses the keyboard to the next control at an arrow, and a mark that does not stop at the edge.
#[test]
fn the_keyboard_alone_opens_moves_paints_and_stores() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    for _ in 0..3 {
        key(&mut w, Key::ArrowRight, Modifiers::NONE);
    }
    for _ in 0..4 {
        key(&mut w, Key::ArrowDown, Modifiers::NONE);
    }
    assert_eq!(editor(&w)["mark"], json!([3, 4]));
    key(&mut w, Key::Space, Modifiers::NONE);
    assert_eq!(held(&w)[4][3], json!("#000000"));
    // The drawing is a canvas too: the picture is the one whose name says "Icon,".
    let said = w
        .query_all(By::new().predicate(|node| node.role() == Role::Canvas && node.label().is_some_and(|label| label.starts_with("Icon,"))))
        .next()
        .expect("the picture is in the tree");
    assert_eq!(said.accesskit_node().label().as_deref(), Some("Icon, column 4, row 5, Black"));
    key(&mut w, Key::Space, Modifiers::SHIFT);
    assert!(held(&w)[4][3].is_null(), "Shift+Space takes the right color, Transparent");
    key(&mut w, Key::Space, Modifiers::NONE);
    for _ in 0..50 {
        key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    }
    assert_eq!(editor(&w)["mark"], json!([0, 4]), "the mark stops at the edge");
    key(&mut w, Key::Z, Modifiers::COMMAND);
    assert!(held(&w)[4][3].is_null(), "Ctrl+Z takes the last step of the editor back");
    key(&mut w, Key::Y, Modifiers::COMMAND);
    assert_eq!(held(&w)[4][3], json!("#000000"));
    key(&mut w, Key::Enter, Modifiers::NONE);
    assert_eq!(marks(&stored(&mut w)), [(3, 4)]);
}

/// The two color buttons open the window's palette with a last row Transparent, and More Colors... gives its color to the button. Catches a right button that stays Transparent, and a
/// dialog that sends a command for the color.
#[test]
fn a_color_button_takes_a_color_of_the_palette() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    let before = steps(&w);
    open(&mut w);
    press(&mut w, "icon_editor.left");
    press(&mut w, "palette.icon_editor.left.standard.#e53935");
    w.rest();
    tap(&mut w, 1, 1, PointerButton::Primary);
    assert_eq!(held(&w)[1][1], json!("#E53935"));
    press(&mut w, "icon_editor.left");
    press(&mut w, "icon_editor.left.transparent");
    w.rest();
    tap(&mut w, 1, 1, PointerButton::Primary);
    assert!(held(&w)[1][1].is_null());
    run_command(&mut w, "window.colorsDialog", json!({"target": "icon_right"}));
    w.rest();
    assert_eq!(w.state().window_state()["colorsDialog"]["target"], json!("icon_right"));
    press(&mut w, "colors.ok");
    w.rest();
    assert_eq!(w.state().window_state()["colorsDialog"], Value::Null);
    assert_eq!(editor(&w)["right"], json!("#000000"));
    assert_eq!(steps(&w), before, "a color is the editor's and no step");
}

/// A master that a program deletes with the dialog up closes it, and the status bar says so. Catches a dialog that OKs into a master that is gone.
#[test]
fn a_master_deleted_by_a_program_closes_the_dialog() {
    let mut w = a_drawing();
    open(&mut w);
    for (command, params) in [("shape.delete", json!({"ids": [1]})), ("master.delete", json!({"masters": [1]}))] {
        w.state_mut().execute(command, &params).unwrap();
    }
    w.rest();
    assert_eq!(editor(&w), Value::Null);
    assert!(w.state().element("icon_editor.ok").is_none());
    assert_eq!(w.state().notice(), Some("The master is no longer in the stencil."));
}

/// A program that changes the icon with the dialog up: the editor keeps its picture, and OK writes it. Catches an editor that takes the new picture over the person's, and an OK that takes
/// an unchanged picture for no change.
#[test]
fn an_icon_changed_under_the_dialog_is_written_over_by_ok() {
    let mut w = a_drawing();
    clear_the_icon(&mut w);
    open(&mut w);
    let mut rows = vec![vec![Value::Null; 32]; 32];
    rows[0][0] = json!("#123456");
    w.state_mut().execute("master.icon", &json!({"master": 1, "pixels": rows})).unwrap();
    w.rest();
    assert_eq!(marks(&held(&w)).len(), 0, "the editor keeps its picture");
    press(&mut w, "icon_editor.ok");
    w.rest();
    assert_eq!(marks(&stored(&mut w)).len(), 0, "OK writes it");
}

/// The command refuses, in the engine's words and with no dialog, a master that is not there, one of a stencil that is not open for editing and one whose own window is in front; `close`
/// closes the dialog. Catches a dialog that opens on nothing, and one over the master's own window.
#[test]
fn the_command_refuses_a_master_it_cannot_edit() {
    let mut w = a_drawing();
    for params in [json!({"master": 77}), json!({"master": 1, "stencil": "file-9"}), json!({})] {
        let refused = w.state_mut().execute("window.iconEditor", &params).unwrap_err().to_string();
        assert!(refused.contains("master") || refused.contains("stencil"), "{refused}");
        w.rest();
        assert_eq!(editor(&w), Value::Null, "{params}");
    }
    w.state_mut().execute("master.edit", &json!({"master": 1})).unwrap();
    w.rest();
    let refused = w.state_mut().execute("window.iconEditor", &json!({"master": 1})).unwrap_err().to_string();
    assert!(refused.contains("is open in a master window"), "{refused}");
    assert_eq!(editor(&w), Value::Null);
    w.state_mut().execute("master.close", &json!({"update": false})).unwrap();
    w.rest();
    open(&mut w);
    assert!(!editor(&w).is_null());
    run_command(&mut w, "window.iconEditor", json!({"close": true}));
    assert_eq!(editor(&w), Value::Null);
}
