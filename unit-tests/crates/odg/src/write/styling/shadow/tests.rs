use super::*;

const RED: [(&str, &str); 5] =
    [("ShdwPattern", "1"), ("ShdwForegnd", "#aa0000"), ("ShdwForegndTrans", "0.4"), ("ShapeShdwOffsetX", "0.1"), ("ShapeShdwOffsetY", "-0.1")];

/// A sheet that holds `cells`, each a constant.
fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    sheet
}

/// What the edit says of each of the cells it writes: its text, or `None` for an attribute it takes out.
fn said(style: &StyleEdit) -> Vec<(&'static str, Option<&str>)> {
    style.changes.iter().map(|(name, value)| (*name, value.as_ref().map(|value| value.text.as_str()))).collect()
}

#[test]
fn another_colour_place_or_kind_is_another_shadow_and_another_spelling_is_not() {
    let red = sheet(&RED);
    let with = |name: &str, value: &str| {
        let mut other = red.clone();
        put(&mut other, name, Value::from_text(value));
        other
    };
    assert!(!shows_another(&red, &red.clone()));
    assert!(!shows_another(&red, &with("ShdwForegnd", "#AA0000")));
    assert!(!shows_another(&red, &with("ShapeShdwOffsetX", "0.10")));
    assert!(shows_another(&red, &with("ShdwForegnd", "#00aa00")));
    assert!(shows_another(&red, &with("ShdwForegndTrans", "0.5")));
    assert!(shows_another(&red, &with("ShapeShdwOffsetY", "-0.2")));
    assert!(shows_another(&red, &with("ShapeShdwType", "3")), "an inner shadow, which the file hides");
    assert!(!shows_another(&with("ShapeShdwType", "0"), &with("ShapeShdwType", "1")), "the page's type and a type of the shape's own at one place");
}

#[test]
fn a_shadow_turned_on_or_off_is_another_and_two_shapes_with_none_are_the_same() {
    let (red, none) = (sheet(&RED), sheet(&[]));
    let off = sheet(&[("ShdwPattern", "0"), ("ShdwForegnd", "#00aa00")]);
    assert!(shows_another(&red, &none) && shows_another(&none, &red));
    assert!(shows_another(&red, &off) && shows_another(&off, &red));
    assert!(!shows_another(&off, &none));
}

/// The marker of a theme says no shadow that a file could: it is none in the file, and no edit writes it.
#[test]
fn a_shadow_of_a_theme_is_none_in_the_file_and_is_not_written() {
    let (red, none, themed) = (sheet(&RED), sheet(&[]), sheet(&[("ShdwPattern", "Themed")]));
    assert!(!shows_another(&red, &themed) && !shows_another(&none, &themed));
    assert!(!shows_another(&themed, &none));
    assert!(shows_another(&themed, &red));
}

#[test]
fn a_followed_edit_takes_out_what_nothing_gives_any_more_and_an_own_edit_what_the_shape_held() {
    let shown = sheet(&[("ShdwPattern", "1"), ("ShdwForegnd", "#aa0000")]);
    let mut followed = StyleEdit::default();
    edit_followed(&sheet(&[]), &shown, Cow::Borrowed(&shown), &mut followed);
    let gone = [("ShdwForegndTrans", None), ("ShapeShdwOffsetX", None), ("ShapeShdwOffsetY", None)];
    let mut now = said(&followed);
    now.sort_unstable();
    let mut wanted = [("ShdwPattern", Some("1")), ("ShdwForegnd", Some("#aa0000"))].into_iter().chain(gone).collect::<Vec<_>>();
    wanted.sort_unstable();
    assert_eq!(now, wanted);
    assert_eq!(followed.shadow_visible, Some(true));

    let mut own = StyleEdit::default();
    edit(Some(&sheet(&[("ShapeShdwOffsetX", "0.1")])), &shown, &mut own);
    let mut now = said(&own);
    now.sort_unstable();
    assert_eq!(now, [("ShapeShdwOffsetX", None), ("ShdwForegnd", Some("#aa0000")), ("ShdwPattern", Some("1"))]);
}

/// A shape that shows no shadow any more is written hidden, and the rest of its attributes stay.
#[test]
fn a_followed_shadow_that_went_is_hidden() {
    let mut style = StyleEdit::default();
    edit_followed(&sheet(&[]), &sheet(&[]), Cow::Owned(sheet(&[])), &mut style);
    assert_eq!(said(&style), [("ShdwPattern", Some("0"))]);
    assert_eq!(style.shadow_visible, Some(false));
}

/// A shadow that the parent of the shape's style shows in the file is not hidden by an edit of its offset.
#[test]
fn a_followed_shadow_that_another_style_says_is_left_to_that_style() {
    let (now, written) = (sheet(&RED), sheet(&[("ShapeShdwOffsetX", "0.1"), ("ShapeShdwOffsetY", "-0.1")]));
    let mut style = StyleEdit::default();
    edit_followed(&sheet(&[]), &now, Cow::Owned(written), &mut style);
    assert!(said(&style).contains(&("ShdwPattern", None)), "{:?}", said(&style));
    assert!(said(&style).contains(&("ShapeShdwOffsetX", Some("0.1"))), "{:?}", said(&style));
}
