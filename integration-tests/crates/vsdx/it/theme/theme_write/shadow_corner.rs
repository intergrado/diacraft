//! The corner a theme's shadow is measured from (`algn`) and whether it turns with its shape (`rotWithShape`): a theme written again says them as
//! they were read. The themes are composed for these tests.

use super::*;

/// A theme whose third effect is an oblique shadow measured from `align`, turning with its shape or not.
fn cornered(align: Option<&str>, turns: Option<bool>) -> ThemeDef {
    let mut def = composed("Cornered", 93);
    let mut effect = shadow(38_100, 19_050, 40_000);
    let one = effect.outer_shadow.as_mut().unwrap();
    one.scale_y = -0.5;
    one.skew_x = 1_200_000;
    one.align = align.map(Arc::from);
    one.rotate_with_shape = turns;
    def.entries.effect.effects[2] = Some(effect);
    def
}

fn shadow_of(theme: &Theme) -> &ShadowEntry {
    theme.entries.effect.effects[2].as_ref().unwrap().outer_shadow.as_ref().unwrap()
}

/// The start tag of the oblique shadow in the part `bytes`.
fn tag(bytes: &[u8]) -> String {
    let text = String::from_utf8(bytes.to_vec()).unwrap();
    let start = text.find("<a:outerShdw blurRad=\"38100\"").unwrap();
    let end = start + text[start..].find('>').unwrap();
    text[start..end].to_owned()
}

/// The part of `def` with the entries of `theme` in place of its own.
fn written_again(def: &ThemeDef, theme: &Theme) -> Vec<u8> {
    theme_part_bytes(&ThemeDef { entries: theme.entries.clone(), ..def.clone() }).unwrap()
}

#[test]
fn a_theme_written_again_keeps_the_corner_a_shadow_is_measured_from_and_whether_it_turns() {
    for (align, turns, stated) in [("tl", true, "1"), ("ctr", false, "0"), ("br", true, "1")] {
        let def = cornered(Some(align), Some(turns));
        let bytes = theme_part_bytes(&def).unwrap();
        let wanted = format!("sy=\"-50000\" kx=\"1200000\" algn=\"{align}\" rotWithShape=\"{stated}\"");
        assert!(tag(&bytes).contains(&wanted), "{}", tag(&bytes));
        let read = read_theme_part("theme1.xml", &bytes);
        assert_eq!(read.entries.effect.effects[2], def.entries.effect.effects[2], "field for field");
        assert_eq!(written_again(&def, &read), bytes, "a second write");
    }
}

#[test]
fn a_shadow_that_states_no_corner_and_no_turn_is_written_with_neither() {
    let def = cornered(None, None);
    let bytes = theme_part_bytes(&def).unwrap();
    assert!(!tag(&bytes).contains("algn=") && !tag(&bytes).contains("rotWithShape="), "{}", tag(&bytes));
    let read = read_theme_part("theme1.xml", &bytes);
    assert_eq!((shadow_of(&read).align.as_deref(), shadow_of(&read).rotate_with_shape), (None, None));
    assert_eq!(written_again(&def, &read), bytes, "a second write");
}

#[test]
fn a_corner_the_schema_does_not_list_is_not_written_and_costs_no_entry() {
    let def = cornered(Some("tl"), Some(true));
    let text = String::from_utf8(theme_part_bytes(&def).unwrap()).unwrap();
    let odd = text.replace("algn=\"tl\" rotWithShape=\"1\"", "algn=\"zz\" rotWithShape=\"maybe\"");
    let read = read_theme_part_reported("theme1.xml", odd.as_bytes());
    assert_eq!(read.unread, 0);
    let one = shadow_of(&read.theme);
    assert_eq!((one.align.as_deref(), one.rotate_with_shape, one.skew_x), (Some("zz"), None, 1_200_000));
    let bytes = written_again(&def, &read.theme);
    assert!(!tag(&bytes).contains("algn=") && !tag(&bytes).contains("rotWithShape="), "{}", tag(&bytes));
    assert_eq!(written_again(&def, &read_theme_part("theme1.xml", &bytes)), bytes, "a second write");
}
