use diacraft_doc::{Cell, Document, FormulaSlot, SchemeId, Theme};

use super::*;

fn words(own: Rgb, dark: Option<Rgb>) -> ThemeWords {
    ThemeWords { own, dark, light: None, beside: own, connector: false, fill: ThemeFill::default() }
}

fn contrast(a: Rgb, b: Rgb) -> f64 {
    rgba(a, 0.0).contrast(rgba(b, 0.0))
}

fn grey(level: u8) -> Rgb {
    Rgb { r: level, g: level, b: level }
}

#[test]
fn the_lists_colour_stands_where_it_reads_and_the_dark_one_comes_before_white_and_black() {
    let dark = Rgb { r: 0x20, g: 0x30, b: 0x40 };
    let pale = Rgb { r: 0xF0, g: 0xE0, b: 0xA0 };
    // Reads: kept, though the dark colour reads better.
    let own = Rgb { r: 0x60, g: 0x20, b: 0x20 };
    assert!(contrast(own, pale) >= READABLE && contrast(dark, pale) > contrast(own, pale));
    assert_eq!(words(own, Some(dark)).on(pale), own);
    assert_eq!(words(PAPER, Some(dark)).on(pale), dark);
    assert_eq!(words(PAPER, None).on(pale), BLACK, "a part with no dark colour");
    assert_eq!(words(dark, Some(dark)).on(grey(0x30)), PAPER);
    assert_eq!(words(PAPER, Some(dark)).on(grey(0x80)), BLACK);
    // A theme whose dark colour is pale.
    assert_eq!(words(pale, Some(pale)).on(PAPER), BLACK);
}

#[test]
fn the_light_colour_comes_after_the_dark_one_and_before_white() {
    let (dark, light) = (Rgb { r: 0x20, g: 0x30, b: 0x40 }, Rgb { r: 0xF4, g: 0xEF, b: 0xE3 });
    let on = |ground: Rgb| ThemeWords { light: Some(light), ..words(dark, Some(dark)) }.on(ground);
    assert_eq!(on(grey(0x30)), light);
    assert_eq!(on(grey(0xF0)), dark);
    // White reads on this grey, and the light colour does not.
    let between = grey(0x75);
    assert!(contrast(light, between) < READABLE && contrast(PAPER, between) >= READABLE);
    assert_eq!(on(between), PAPER);
    assert_eq!(on(grey(0x80)), BLACK);
}

#[test]
fn a_fill_that_is_seen_through_lets_the_paper_through() {
    assert_eq!(on_the_paper(rgba(BLACK, 0.0)), BLACK);
    assert_eq!(on_the_paper(rgba(BLACK, 1.0)), PAPER);
    assert_eq!(on_the_paper(rgba(BLACK, 0.6)), grey(153));
    // Hostile numbers give a colour.
    for transparency in [f64::NAN, f64::INFINITY, -3.0, 7.0] {
        let seen = on_the_paper(rgba(BLACK, transparency));
        assert!(seen == BLACK || seen == PAPER, "{transparency}: {seen:?}");
    }
}

#[test]
fn only_the_colour_of_words_in_a_drawing_with_a_theme_of_diacrafts_reads_what_the_formula_does_not_name() {
    let mut doc = Document::empty();
    let theme = |id: SchemeId| Theme { effect_scheme_id: Some(id.clone()), connector_scheme_id: Some(id), ..Theme::default() };
    let formula = |text: &str| match Cell::with_formula(text, None).formula {
        FormulaSlot::Local(formula) => formula,
        other => panic!("{text}: {other:?}"),
    };
    let color = CellAddr::in_row("Character", None, RowKey::Ix(0), "Color");
    let reads = |doc: &Document, addr: &CellAddr, text: &str| goes_by_the_ground(doc, addr, &formula(text));
    assert!(!reads(&doc, &color, "THEMEVAL()"), "no theme");
    doc.themes.push(Arc::new(theme(SchemeId { scheme_enum: 1001, scheme_guid: Some(Arc::from("{11111111-1111-1111-1111-111111111111}")) })));
    assert!(!reads(&doc, &color, "THEMEVAL()"), "the theme of another program");
    doc.themes.push(Arc::new(theme(SchemeId::ours(1001))));
    for (addr, text, want) in [
        (color.clone(), "THEMEVAL()", true),
        (color.clone(), "RGB(1,2,3)", false),
        (direct("LineColor"), "THEMEVAL()", false),
        (direct("LineColor"), "THEMEVAL(\"textcolor\",RGB(0,0,0))", true),
        (direct("LineColor"), "THEMEVAL(\"AccentColor\")", false),
    ] {
        assert_eq!(reads(&doc, &addr, text), want, "{text} in {addr:?}");
    }
}

/// White or black reads on any colour, so words on a theme of DiaCraft's always do. Every colour of a fill is tried: some minutes in a debug build.
#[test]
#[ignore = "tries all 16,777,216 colours of a fill"]
fn on_every_colour_a_fill_can_have_the_words_read() {
    let mut least = f64::INFINITY;
    // The two that are the hardest to help: the lists' colour and the dark one are both a middle grey.
    let look = words(grey(0x76), Some(grey(0x77)));
    for n in 0..=0x00FF_FFFF_u32 {
        let [_, r, g, b] = n.to_be_bytes();
        let ground = Rgb { r, g, b };
        let ratio = contrast(look.on(ground), ground);
        assert!(ratio >= READABLE, "{ground:?}: {ratio}");
        least = least.min(contrast(PAPER, ground).max(contrast(BLACK, ground)));
    }
    eprintln!("the better of white and black stands at {least:.4} to 1 or more on every colour");
    assert!(least >= 4.58);
}
