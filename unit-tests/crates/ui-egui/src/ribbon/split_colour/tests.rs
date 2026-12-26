use diacraft_engine::formatting::Rgb;

use super::Picks;

/// The three colour values a place's left parts give.
fn values(picks: &Picks) -> [Option<&str>; 3] {
    ["color", "fill", "line"].map(|key| picks.value(key))
}

/// The left parts of the colour split buttons start at red, yellow and blue, and give what was picked last from their own palette.
#[test]
fn the_colour_buttons_start_at_red_yellow_and_blue_and_keep_the_last_pick() {
    let mut picks = Picks::default();
    assert_eq!(values(&picks), [Some("#ff0000"), Some("#ffff00"), Some("#0000ff")]);
    assert_eq!(picks.value("stop_color"), None);
    picks.pick("fill", "theme:accent2".to_owned());
    picks.pick("fill", "none".to_owned());
    assert_eq!(values(&picks), [Some("#ff0000"), Some("none"), Some("#0000ff")]);
}

/// More Colors... is a pick when the Colors dialog closes with OK, and not when it is cancelled or no palette of this place asked for it.
#[test]
fn a_colour_of_the_dialog_is_a_pick_only_after_more_colours_and_ok() {
    let chosen = Some(Rgb(0x11, 0x22, 0x33));
    let mut picks = Picks::default();
    picks.dialog_closed("color", chosen);
    assert_eq!(picks.value("color"), Some("#ff0000"), "this place asked for no dialog");

    picks.dialog = Some("color");
    picks.dialog_closed("", None);
    picks.dialog_closed("color", chosen);
    assert_eq!(picks.value("color"), Some("#ff0000"), "a dialog cancelled gives nothing, then or later");

    picks.dialog = Some("color");
    picks.dialog_closed("color", chosen);
    assert_eq!(picks.value("color"), Some("#112233"));
}
