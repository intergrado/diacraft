//! The boxes of the Text dialog show each length in the unit of its cell and read a number with no unit in it (`docs/commands/shapes.md`). The tab stops are in the unit of
//! the paper.

use serde_json::json;

use super::text_dialog::{click_on, held_number, ok_is_one_step, open, revision, shown, type_in_focused, undo, window_with_text};
use crate::support::{Window, run_command};

/// Types `text` in the box `label` of the tab `tab`, presses OK and → what the box shows when the dialog opens again.
fn typed(w: &mut Window, tab: &str, label: &str, text: &str) -> String {
    open(w, tab);
    type_in_focused(w, label, text);
    ok_is_one_step(w);
    open(w, tab);
    let again = shown(w, label);
    click_on(w, "textdialog.cancel");
    again
}

#[test]
fn each_box_keeps_the_unit_that_was_typed_in_it() {
    let (mut w, id) = window_with_text();
    // Without a bullet the box of where its text starts is gray.
    run_command(&mut w, "text.format", json!({"ids": [id], "bullet": 1}));
    for (tab, label, first, then) in [
        ("Paragraph", "Before text", "2 mm", "3 mm"),
        ("Paragraph", "After text", "0.5 cm", "3 cm"),
        ("Paragraph", "First line", "1 pt", "3 pt"),
        ("Paragraph", "Space before", "2 mm", "3 mm"),
        ("Paragraph", "Space after", "0.25 in", "3 in"),
        ("Paragraph", "Line spacing", "5 mm", "3 mm"),
        ("Text Block", "Left margin", "2 mm", "3 mm"),
        ("Text Block", "Bottom margin", "0.25 in", "3 in"),
        ("Tabs", "Default tab stops", "1 cm", "3 cm"),
        ("Bullets", "Text position", "4 mm", "3 mm"),
    ] {
        assert_eq!(typed(&mut w, tab, label, first), first, "{label}");
        assert_eq!(typed(&mut w, tab, label, "3"), then, "{label}: a number with no unit");
    }
    assert!((held_number(&w, id, None, 0, "LeftMargin").unwrap() - 3.0 / 25.4).abs() < 1.0e-6);
    open(&mut w, "Text Block");
    assert_eq!((shown(&w, "Right margin").as_str(), shown(&w, "Top margin").as_str()), ("4 pt", "4 pt"), "no other box took a unit");
}

/// A share stays a share, a height has a unit, and the same length in another unit is a change that Undo takes back.
#[test]
fn a_line_spacing_is_a_share_or_a_height_in_its_unit() {
    let (mut w, _) = window_with_text();
    assert_eq!(typed(&mut w, "Paragraph", "Line spacing", "14 pt"), "14 pt");
    assert_eq!(typed(&mut w, "Paragraph", "Line spacing", "150%"), "150%");
    assert_eq!(typed(&mut w, "Paragraph", "Line spacing", "25.4 mm"), "25.4 mm");
    assert_eq!(typed(&mut w, "Paragraph", "Line spacing", "72 pt"), "72 pt");
    undo(&mut w);
    open(&mut w, "Paragraph");
    assert_eq!(shown(&w, "Line spacing"), "25.4 mm");
    let before = revision(&w);
    click_on(&mut w, "textdialog.ok");
    assert_eq!(revision(&w), before, "nothing was typed");
}
