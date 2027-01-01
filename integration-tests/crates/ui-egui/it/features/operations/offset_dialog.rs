//! The Offset dialog run from the Operations menu (`shape-operations.md` R40): it opens with 0, selected, OK on it is refused in words, and a typed distance makes the
//! copies.

use egui::{Key, Modifiers};
use serde_json::json;

use crate::edit::text::editing::{click_at, key, shape_ids, type_text};
use crate::features::operations::operations::{A_ONLY, CTRL, dialog_state, hit, run_from_menu, two_squares, type_into, undo_steps, wide};
use crate::support::{TempDir, run_command};

/// Offset's row opens its dialog with a distance of 0, selected, nothing is sent until OK, OK on the 0 is refused in words, and a typed distance takes its place
/// and makes the two copies of the shape selected, keeps the original, selects the last copy alone and is one undo step; Cancel and Escape change nothing.
#[test]
fn offset_opens_its_dialog_with_nothing_to_offset_and_ok_on_a_typed_distance_makes_the_two_copies_in_one_undo_step() {
    let dir = TempDir::new("ops-offset");
    let mut w = wide(&dir, &two_squares());
    click_at(&mut w, A_ONLY.0, A_ONLY.1);
    let (revision, steps) = (w.state().session().revision(), undo_steps(&w));
    assert!(dialog_state(&w, "offsetDialog").is_null());
    run_from_menu(&mut w, "Offset");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0 in", "It opens with 0");
    for name in ["offset.distance", "offset.ok", "offset.cancel"] {
        assert!(w.state().element(name).is_some_and(|e| e.enabled), "{name}");
    }
    assert_eq!((w.state().session().revision(), undo_steps(&w)), (revision, steps), "nothing is sent before OK");
    // Cancel and Escape change nothing.
    hit(&mut w, "offset.cancel");
    assert!(dialog_state(&w, "offsetDialog").is_null());
    run_from_menu(&mut w, "Offset");
    key(&mut w, Key::Escape, Modifiers::NONE);
    assert!(dialog_state(&w, "offsetDialog").is_null(), "Escape is Cancel");
    assert_eq!((w.state().session().revision(), undo_steps(&w), shape_ids(&w)), (revision, steps, vec![1, 2]));
    assert_eq!(w.state().selection(), [1], "and the shape is still selected");
    // OK on the 0: refused in words, and the dialog stays.
    run_from_menu(&mut w, "Offset");
    hit(&mut w, "offset.ok");
    assert!(!dialog_state(&w, "offsetDialog").is_null(), "OK on 0 keeps it open");
    assert!(w.state().element("offset.error").is_some(), "and the refusal is said");
    assert_eq!((w.state().session().revision(), undo_steps(&w), shape_ids(&w)), (revision, steps, vec![1, 2]));
    hit(&mut w, "offset.cancel");
    // Opened again it has 0 again, selected: typing takes its place with no key before it. OK: the original stays and its two copies are in front of the drawing.
    run_from_menu(&mut w, "Offset");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0 in");
    type_text(&mut w, "0.25");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0.25", "the 0 was selected");
    hit(&mut w, "offset.ok");
    assert!(dialog_state(&w, "offsetDialog").is_null(), "OK closes it");
    assert_eq!(shape_ids(&w).len(), 4, "the two squares and the two copies of A: {:?}", shape_ids(&w));
    assert_eq!(&shape_ids(&w)[..2], [1, 2], "the originals stay in their places");
    assert_eq!(undo_steps(&w), (steps.0 + 1, 0), "one undo step");
    assert_eq!(w.state().selection(), &shape_ids(&w)[3..], "the last copy is selected, and neither the other copy nor an original");
    let d = w.state().session().document().unwrap();
    let copies: Vec<(u32, f64)> = shape_ids(&w)[2..].iter().map(|id| (*id, num_of(d, *id, "Width"))).collect();
    assert!(
        (copies[0].1 - 2.5).abs() < 1e-6 && (copies[1].1 - 1.5).abs() < 1e-6,
        "A is 2 across, grown and shrunk by a quarter on each side: {copies:?}"
    );
    // Ctrl+Z brings the drawing back.
    key(&mut w, Key::Z, CTRL);
    assert_eq!(shape_ids(&w), [1, 2]);
    assert_eq!(w.state().ui_panics(), 0);
}

/// The number of the cell `name` of shape `id` of the first page.
fn num_of(d: &diacraft_doc::Document, id: u32, name: &str) -> f64 {
    let at = d.find_shape(diacraft_doc::Owner::Page(1), id).expect("the shape");
    d.shape(&at).and_then(|s| s.sheet.cell(name)).and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(f64::NAN)
}

/// A typed distance is read in the page's unit, a refusal is the engine's or the measure's words in the dialog, which stays open and changes nothing, and typing again
/// clears them.
#[test]
fn offsets_box_takes_a_length_and_refuses_the_rest_in_words_and_the_dialog_stays_open() {
    let dir = TempDir::new("ops-offset-words");
    let mut w = wide(&dir, &two_squares());
    click_at(&mut w, A_ONLY.0, A_ONLY.1);
    run_from_menu(&mut w, "Offset");
    let (revision, steps) = (w.state().session().revision(), undo_steps(&w));
    for (typed, why) in [
        ("0", "distance above 0"),
        ("-1", "distance above 0"),
        ("0.00001", "at least 0.0001"),
        ("abc", "length"),
        ("", "length"),
        ("1,5", "comma"),
        ("1e999", "length"),
    ] {
        type_into(&mut w, "offset.distance", typed);
        hit(&mut w, "offset.ok");
        assert!(!dialog_state(&w, "offsetDialog").is_null(), "{typed:?}: the dialog stays open");
        let words = w.state().element("offset.error").unwrap_or_else(|| panic!("{typed:?}: the refusal is said")).clone();
        assert!(words.enabled);
        assert_eq!((w.state().session().revision(), undo_steps(&w)), (revision, steps), "{typed:?}: nothing changed");
        let _ = why;
    }
    // A length with a unit is read as it says: a foot is twelve inches, 0.5 in grows the square by half an inch.
    type_into(&mut w, "offset.distance", "0.5 in");
    hit(&mut w, "offset.ok");
    assert!(dialog_state(&w, "offsetDialog").is_null());
    let d = w.state().session().document().unwrap();
    let copies: Vec<f64> = shape_ids(&w)[2..].iter().map(|id| num_of(d, *id, "Width")).collect();
    assert!((copies[0] - 3.0).abs() < 1e-6 && (copies[1] - 1.0).abs() < 1e-6, "{copies:?}");
}

/// On a metric page the dialog starts with 0 mm, and a number with no unit is in millimetres.
#[test]
fn on_a_metric_page_the_distance_starts_at_nothing_and_a_bare_number_is_in_millimetres() {
    let dir = TempDir::new("ops-offset-metric");
    let mut w = wide(&dir, &two_squares());
    run_command(&mut w, "page.scale", json!({"preset": "metric_1_100"}));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    run_from_menu(&mut w, "Offset");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0 mm", "0 on a metric page too");
    // A number with no unit is in the page's unit, millimetres: 12 grows the square by 12 mm a side on the drawing, which at 1 to 100 is 0.12 mm of paper (a hundredth).
    type_into(&mut w, "offset.distance", "12");
    hit(&mut w, "offset.ok");
    assert!(dialog_state(&w, "offsetDialog").is_null());
    let d = w.state().session().document().unwrap();
    let copies: Vec<f64> = shape_ids(&w)[2..].iter().map(|id| num_of(d, *id, "Width")).collect();
    // 12 mm of drawing is 12/25.4 inches at the drawing's scale, over 100 on paper: 0.0047 inch each side of a square two inches across.
    let side = 12.0 / 25.4 / 100.0;
    assert!((copies[0] - (2.0 + 2.0 * side)).abs() < 1e-6, "{copies:?} {side}");
}

/// The dialog opens with the last distance that was used, in the page's units at the opening, and with 0 until one was. A Cancel leaves it as it was.
#[test]
fn the_dialog_opens_with_the_last_distance_used_in_the_units_of_the_page() {
    let dir = TempDir::new("ops-offset-last");
    let mut w = wide(&dir, &two_squares());
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    run_from_menu(&mut w, "Offset");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0 in", "0 the first time");
    type_text(&mut w, "0.25");
    hit(&mut w, "offset.ok");
    assert!(dialog_state(&w, "offsetDialog").is_null());
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    run_from_menu(&mut w, "Offset");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0.25 in", "the last one used");
    type_text(&mut w, "0.5");
    assert_eq!(dialog_state(&w, "offsetDialog"), "0.5", "it is selected, so typing takes its place");
    hit(&mut w, "offset.cancel");
    // A distance a program gives is not the dialog's.
    run_command(&mut w, "shape.offset", json!({"ids": [1], "distance": 1.0}));
    run_command(&mut w, "page.scale", json!({"preset": "metric_1_100"}));
    run_command(&mut w, "edit.select", json!({"ids": [1]}));
    run_from_menu(&mut w, "Offset");
    assert_eq!(dialog_state(&w, "offsetDialog"), "6.35 mm", "a quarter of an inch, in the units of the page, and not the cancelled or the program's");
}
