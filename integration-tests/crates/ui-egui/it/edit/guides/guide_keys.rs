//! The arrow keys on guides selected alone, and the inner guides of a distribution, which they do not move ( `docs/commands/page.md`, "Guides in the window").
//! The keys are given to egui as a person's would be.

use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::guides::guides::{add_guide, bounds, guides, held_to, near, page_id, press_and_drag, rectangle_and_guide, undo};
use crate::edit::text::editing::{at, click_at, drag_with, edit_window, key};
use crate::support::{Rest, Window, button, run_command};

/// One screen point, in page inches at the window's zoom.
fn screen_point(w: &Window) -> f64 {
    1.0 / f64::from(at(w, 5.0, 4.0).x - at(w, 4.0, 4.0).x)
}

fn label(w: &Window) -> Option<String> {
    w.state().session().history().and_then(|h| h.next_undo_label()).map(str::to_owned)
}

fn revision(w: &Window) -> u64 {
    w.state().session().revision()
}

fn select_every_guide(w: &mut Window) {
    run_command(w, "edit.selectByType", json!({"types": ["guide"]}));
}

/// The guide points as `guide.list` gives them: x and y in paper inches.
fn points(w: &mut Window) -> Vec<(f64, f64)> {
    let page = page_id(w);
    let answer = w.state_mut().execute("guide.list", &json!({"page": page})).unwrap();
    answer["points"].as_array().unwrap().iter().map(|p| (p["x"].as_f64().unwrap(), p["y"].as_f64().unwrap())).collect()
}

/// The formula of the `PinX` of guide `id`, when it has one.
fn pin_formula(w: &Window, id: u32) -> Option<String> {
    let doc = w.state().session().document().unwrap();
    let page = doc.pages.get(0).unwrap();
    page.shapes.iter().find(|s| s.id == id).and_then(|s| s.sheet.cell("PinX")).and_then(|c| c.formula.text().map(str::to_owned))
}

/// An upright guide at x 4 alone, at 100 %. Right arrow moves it one ruler tick as a shape's nudge does, Shift+Right one screen point, each one step Move Objects.
#[test]
fn v74_right_moves_an_upright_guide_a_tick_and_shift_right_a_screen_point() {
    let mut w = edit_window([1280.0, 900.0]);
    let guide = add_guide(&mut w, "vertical", 4.0);
    click_at(&mut w, 4.0, 6.5);
    assert_eq!(w.state().selected_guide_id(), Some(guide));
    let before = revision(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(near(guides(&w)[0].at, 4.03125, 1e-6), "{:?}", guides(&w));
    assert_eq!((revision(&w), label(&w).as_deref()), (before + 1, Some("Move Objects")), "one command, one step");
    key(&mut w, Key::ArrowRight, Modifiers::SHIFT);
    let want = 4.03125 + screen_point(&w);
    assert!(near(guides(&w)[0].at, want, 1e-6), "{want}: {:?}", guides(&w));
    assert_eq!((revision(&w), label(&w).as_deref()), (before + 2, Some("Move Objects")));
    assert_eq!(w.state().selected_guide_id(), Some(guide), "the guide stays selected");
    key(&mut w, Key::ArrowLeft, Modifiers::NONE);
    assert!(near(guides(&w)[0].at, want - 0.03125, 1e-6), "{:?}", guides(&w));
    undo(&mut w);
    undo(&mut w);
    assert!(near(guides(&w)[0].at, 4.03125, 1e-6), "one Undo for each press: {:?}", guides(&w));
    undo(&mut w);
    assert!(near(guides(&w)[0].at, 4.0, 1e-6));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_key_along_a_line_guide_moves_nothing_makes_no_step_and_says_nothing() {
    let cases = [
        ("vertical", (4.0, 6.5), [Key::ArrowUp, Key::ArrowDown], Key::ArrowRight),
        ("horizontal", (8.5, 6.0), [Key::ArrowLeft, Key::ArrowRight], Key::ArrowUp),
    ];
    for (orientation, press, along, across) in cases {
        let mut w = edit_window([1280.0, 900.0]);
        let place = if orientation == "vertical" { 4.0 } else { 6.0 };
        let guide = add_guide(&mut w, orientation, place);
        click_at(&mut w, press.0, press.1);
        assert_eq!(w.state().selected_guide_id(), Some(guide), "{orientation}");
        let before = revision(&w);
        for k in along {
            key(&mut w, k, Modifiers::NONE);
            key(&mut w, k, Modifiers::SHIFT);
        }
        assert!(near(guides(&w)[0].at, place, 1e-9), "{orientation}: {:?}", guides(&w));
        assert_eq!(revision(&w), before, "{orientation}: no step");
        assert_eq!(w.state().notice(), None, "{orientation}: and nothing to say");
        key(&mut w, across, Modifiers::NONE);
        assert!(near(guides(&w)[0].at, place + 0.03125, 1e-6), "{orientation}: across it moves: {:?}", guides(&w));
        assert_eq!(w.state().ui_panics(), 0);
    }
}

#[test]
fn a_guide_point_moves_with_each_of_the_four_keys() {
    let mut w = edit_window([1280.0, 900.0]);
    let page = page_id(&w);
    w.state_mut().execute("guide.add", &json!({"page": page, "x": 2.0, "y": 3.0})).unwrap();
    w.rest();
    select_every_guide(&mut w);
    let fine = screen_point(&w);
    let presses = [
        (Key::ArrowRight, Modifiers::NONE, (2.03125, 3.0)),
        (Key::ArrowUp, Modifiers::NONE, (2.03125, 3.03125)),
        (Key::ArrowLeft, Modifiers::NONE, (2.0, 3.03125)),
        (Key::ArrowDown, Modifiers::NONE, (2.0, 3.0)),
        (Key::ArrowRight, Modifiers::SHIFT, (2.0 + fine, 3.0)),
        (Key::ArrowUp, Modifiers::SHIFT, (2.0 + fine, 3.0 + fine)),
    ];
    for (k, modifiers, want) in presses {
        let before = revision(&w);
        key(&mut w, k, modifiers);
        let got = points(&mut w)[0];
        assert!(near(got.0, want.0, 2e-6) && near(got.1, want.1, 2e-6), "{k:?} {modifiers:?}: {got:?}, want {want:?}");
        assert_eq!((revision(&w), label(&w).as_deref()), (before + 1, Some("Move Objects")), "{k:?}");
    }
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn two_selected_guides_move_each_across_its_own_direction_in_one_step() {
    let mut w = edit_window([1280.0, 900.0]);
    add_guide(&mut w, "vertical", 4.0);
    add_guide(&mut w, "horizontal", 6.0);
    select_every_guide(&mut w);
    let before = revision(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    let at: Vec<f64> = guides(&w).iter().map(|g| g.at).collect();
    assert!(near(at[0], 4.03125, 1e-6) && near(at[1], 6.0, 1e-9), "{at:?}");
    assert_eq!(revision(&w), before + 1, "one command for both");
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    let at: Vec<f64> = guides(&w).iter().map(|g| g.at).collect();
    assert!(near(at[0], 4.03125, 1e-6) && near(at[1], 6.03125, 1e-6), "{at:?}");
    assert_eq!(w.state().selected_guide_ids().len(), 2, "both stay selected");
    assert_eq!(w.state().ui_panics(), 0);
}

/// With shapes and guides selected together the arrow keys move both by the same step. The guide alone takes the key after.
#[test]
fn with_a_shape_selected_too_the_key_moves_the_shape_and_the_guide() {
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, guide) = rectangle_and_guide(&mut w);
    run_command(&mut w, "edit.selectByType", json!({"types": ["shape", "guide"]}));
    assert_eq!((w.state().selection(), w.state().selected_guide_ids()), (&[rectangle][..], &[guide][..]));
    let left = bounds(&w, rectangle).0;
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(near(bounds(&w, rectangle).0, left + 0.03125, 1e-6), "the shape moved: {:?}", bounds(&w, rectangle));
    assert!(near(guides(&w)[0].at, 4.03125, 1e-6), "and the guide with it: {:?}", guides(&w));
    // A press on a guide of the selection keeps the whole of it, for a drag of several guides: a click beside them lets all go, and the next takes the guide alone.
    click_at(&mut w, 8.5, 6.5);
    click_at(&mut w, 4.03125, 6.5);
    assert_eq!((w.state().selection(), w.state().selected_guide_ids()), (&[][..], &[guide][..]));
    let shape = bounds(&w, rectangle);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(near(guides(&w)[0].at, 4.0625, 1e-6), "{:?}", guides(&w));
    assert_eq!(bounds(&w, rectangle), shape, "the shape is not selected now and is not held");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_shape_held_to_a_guide_follows_a_key() {
    let mut w = edit_window([1280.0, 900.0]);
    let (rectangle, guide) = rectangle_and_guide(&mut w);
    drag_with(&mut w, (7.0, 4.0), (4.8, 4.0), Modifiers::NONE);
    assert_eq!(held_to(&w, guide), vec![rectangle]);
    click_at(&mut w, 4.0, 6.5);
    assert_eq!(w.state().selected_guide_id(), Some(guide));
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert!(near(guides(&w)[0].at, 4.03125, 1e-6), "{:?}", guides(&w));
    assert!(near(bounds(&w, rectangle).0, 4.03125, 1e-6), "the held shape follows: {:?}", bounds(&w, rectangle));
    assert_eq!(held_to(&w, guide), vec![rectangle], "and stays held");
    assert_eq!(w.state().ui_panics(), 0);
}

/// Three rectangles spread with guides, at x 2, 3.2 and 7: the inner guide stands at x 4.5, halfway between the outer two, and holds `LockMoveX` 1.
fn distributed(w: &mut Window) -> ([u32; 3], [u32; 3]) {
    let page = page_id(w);
    let ids = [(2.0, 2.0), (3.2, 3.0), (7.0, 4.0)].map(|(x, y)| {
        let dropped = w.state_mut().execute("shape.drop", &json!({"master": "rectangle", "page": page, "x": x, "y": y})).unwrap();
        u32::try_from(dropped["id"].as_u64().unwrap()).unwrap()
    });
    run_command(w, "shape.distribute", json!({"ids": ids, "how": "space_across", "guides": true}));
    let made = guides(w);
    assert!(near(made[1].at, 4.5, 1e-6), "{made:?}");
    (ids, [made[0].id, made[1].id, made[2].id])
}

/// The inner guide of a distribution alone: an arrow key moves nothing and makes no step, and a drag of it across moves nothing and says why.
#[test]
fn v74_a_locked_inner_guide_is_not_moved_by_a_key_or_a_drag() {
    let mut w = edit_window([1280.0, 900.0]);
    let (ids, made) = distributed(&mut w);
    click_at(&mut w, 4.5, 6.5);
    assert_eq!(w.state().selected_guide_id(), Some(made[1]));
    let (before, formula, shape) = (revision(&w), pin_formula(&w, made[1]), bounds(&w, ids[1]));
    assert!(formula.is_some(), "it holds its share of the outer two");
    for modifiers in [Modifiers::NONE, Modifiers::SHIFT] {
        key(&mut w, Key::ArrowRight, modifiers);
        key(&mut w, Key::ArrowLeft, modifiers);
    }
    assert_eq!(revision(&w), before, "no step");
    assert_eq!(w.state().notice(), None, "and nothing to say of a key");
    assert_eq!((pin_formula(&w, made[1]), bounds(&w, ids[1])), (formula.clone(), shape));
    assert!(near(guides(&w)[1].at, 4.5, 1e-9), "{:?}", guides(&w));
    let (from, to) = (at(&w, 4.5, 6.5), at(&w, 5.5, 6.5));
    press_and_drag(&mut w, from, to);
    button(&mut w, to, false);
    w.rest();
    assert_eq!(revision(&w), before, "the drag makes no step either");
    assert_eq!((pin_formula(&w, made[1]), bounds(&w, ids[1])), (formula, shape));
    assert!(near(guides(&w)[1].at, 4.5, 1e-9), "{:?}", guides(&w));
    assert!(w.state().notice().is_some_and(|n| n.contains("locked against moving left and right")), "{:?}", w.state().notice());
    assert_eq!(w.state().ui_panics(), 0);
}

/// All the guides of a distribution selected: a key moves them all and the inner one goes with the outer two by its formula.
#[test]
fn every_guide_of_a_distribution_selected_moves_together_and_the_inner_one_keeps_its_formula() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, made) = distributed(&mut w);
    let formula = pin_formula(&w, made[1]);
    select_every_guide(&mut w);
    let before = revision(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    let at: Vec<f64> = guides(&w).iter().map(|g| g.at).collect();
    assert!(near(at[0], 2.03125, 1e-6) && near(at[1], 4.53125, 1e-6) && near(at[2], 7.03125, 1e-6), "{at:?}");
    assert_eq!(revision(&w), before + 1);
    assert_eq!(pin_formula(&w, made[1]), formula);
    assert_eq!(w.state().notice(), None, "nothing was held back");
    assert_eq!(w.state().ui_panics(), 0);
}

/// A key that nothing selected can take is not sent: a locked inner guide left alone with a level guide, which lies along the key.
#[test]
fn a_key_that_no_selected_guide_can_take_says_nothing() {
    let mut w = edit_window([1280.0, 900.0]);
    let (_, made) = distributed(&mut w);
    let page = page_id(&w);
    for outer in [made[0], made[2]] {
        w.state_mut().execute("guide.delete", &json!({"id": outer, "page": page})).unwrap();
    }
    add_guide(&mut w, "horizontal", 6.0);
    select_every_guide(&mut w);
    assert_eq!(w.state().selected_guide_ids().len(), 2);
    let before = revision(&w);
    key(&mut w, Key::ArrowRight, Modifiers::NONE);
    assert_eq!((revision(&w), w.state().notice()), (before, None));
    key(&mut w, Key::ArrowUp, Modifiers::NONE);
    assert_eq!(revision(&w), before + 1, "the level guide takes the key across it");
    assert_eq!(w.state().ui_panics(), 0);
}
