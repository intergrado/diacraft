use super::*;

const DARK: Rgb = Rgb { r: 0x20, g: 0x30, b: 0x40 };
const PALE: Rgb = Rgb { r: 0xF0, g: 0xE0, b: 0xA0 };

fn grey(level: u8) -> Rgb {
    Rgb { r: level, g: level, b: level }
}

fn on(dark: Option<Rgb>, own: Rgb, grounds: &[Rgb]) -> Rgb {
    PageWords { dark, light: None }.on(own, grounds)
}

#[test]
fn the_words_keep_their_colour_where_it_reads_and_else_take_the_dark_one_then_white_then_black() {
    for (own, ground, want) in [
        (BLACK, PALE, BLACK),
        (BLACK, grey(0x80), BLACK),
        (BLACK, grey(0x30), PAPER),
        (PAPER, PALE, DARK),
        (PAPER, grey(0x80), BLACK),
        (BLACK, DARK, PAPER),
    ] {
        assert_eq!(on(Some(DARK), own, &[ground]), want, "{own:?} on {ground:?}");
    }
    assert_eq!(on(Some(PALE), BLACK, &[grey(0x30)]), PALE, "a theme whose dark colour is pale");
    assert_eq!(on(None, PAPER, &[PALE]), BLACK, "a part with no dark colour");
}

#[test]
fn the_light_colour_comes_after_the_dark_one_and_before_white() {
    let light = Rgb { r: 0xF4, g: 0xEF, b: 0xE3 };
    let on = |ground: Rgb| PageWords { dark: Some(DARK), light: Some(light) }.on(BLACK, &[ground]);
    assert_eq!(on(grey(0x30)), light);
    assert_eq!(on(grey(0x70)), PAPER, "white reads there, and the light colour does not");
    assert_eq!(on(PALE), BLACK, "the words' own colour");
}

#[test]
fn over_several_colours_the_words_read_on_at_least_half_of_the_places() {
    let (dark, pale) = (grey(0x20), grey(0xF0));
    // Five of nine places are dark, and then four.
    assert_eq!(on(Some(DARK), BLACK, &[dark, dark, dark, dark, dark, pale, pale, pale, pale]), PAPER);
    assert_eq!(on(Some(DARK), BLACK, &[dark, dark, dark, dark, pale, pale, pale, pale, pale]), BLACK);
    // The order of the places says nothing.
    assert_eq!(on(Some(DARK), BLACK, &[pale, dark, pale, dark, dark, pale, dark, pale, dark]), PAPER);
}

#[test]
fn words_over_no_place_keep_their_colour() {
    assert_eq!(on(Some(DARK), BLACK, &[]), BLACK);
    assert_eq!(on(None, PALE, &[]), PALE);
}

#[test]
fn white_or_black_reads_on_every_grey() {
    for level in 0..=255 {
        let ground = grey(level);
        let words = on(Some(DARK), PALE, &[ground]);
        assert!(at_the_middle(words, &[ground]).expect("a place") >= READABLE, "{words:?} on {ground:?}");
    }
}
