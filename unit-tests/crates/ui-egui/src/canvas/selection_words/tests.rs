use std::sync::Arc;

use super::*;

#[test]
fn a_text_is_read_as_words_and_a_long_one_costs_its_first_characters() {
    let words = |text: &str| words_of(text.chars());
    assert_eq!(words("  Feed\r\n\twater  pump \n").as_deref(), Some("Feed water pump"));
    assert_eq!(words(" \n\t"), None);
    assert_eq!(words(&"x".repeat(80)), Some("x".repeat(80)));
    assert_eq!(words(&"x".repeat(81)), Some(format!("{}\u{2026}", "x".repeat(80))));
    let mut asked = 0_usize;
    let endless = std::iter::repeat_with(|| {
        asked += 1;
        'x'
    });
    assert_eq!(words_of(endless), Some(format!("{}\u{2026}", "x".repeat(80))));
    assert_eq!(asked, MOST_READ, "a text without an end is read no further");
}

#[test]
fn the_parts_of_a_text_are_read_in_order_with_its_fields() {
    let parts = [
        TextPart::Cp(0),
        TextPart::Chars(Arc::from("Pump ")),
        TextPart::Fld { ix: 0, text: Arc::from("12") },
        TextPart::Pp(1),
        TextPart::Chars(Arc::from("\nA")),
    ];
    assert_eq!(words_of(chars_of(&parts)).as_deref(), Some("Pump 12 A"));
    let late: Vec<TextPart> = std::iter::repeat_n(TextPart::Cp(0), MOST_PARTS).chain([TextPart::Chars(Arc::from("Pump"))]).collect();
    assert_eq!(chars_of(&late).count(), 0, "a text of markers alone is looked at no further");
}

#[test]
fn a_name_repeats_what_a_shape_is_with_or_without_a_number() {
    for (called, what, same) in [
        ("Rectangle", "Rectangle", true),
        ("Rectangle.12", "Rectangle", true),
        ("Guide.7", "guide", true),
        ("Rectangle.", "Rectangle", false),
        ("Rectangle.a", "Rectangle", false),
        ("Rectangle 2", "Rectangle", false),
        ("Rectangles", "Rectangle", false),
        ("Pump", "Rectangle", false),
        ("", "Rectangle", false),
    ] {
        assert_eq!(repeats(called, what), same, "{called} and {what}");
    }
}

#[test]
fn marks_are_filled_once_and_the_words_of_a_drawing_are_no_marks() {
    let words = [("{name}", "{what}"), ("{what}", "Rectangle")];
    assert_eq!(filled("{name}, {what}", &words), "{what}, Rectangle");
    assert_eq!(filled("{what}: {name} ({what})", &words), "Rectangle: {what} (Rectangle)");
    assert_eq!(filled("no mark", &words), "no mark");
    assert_eq!(filled("", &words), "");
}

#[test]
fn a_shape_that_is_not_there_goes_by_its_number() {
    let doc = diacraft_engine::snap::blank_drawing();
    let page = doc.pages.get(0).unwrap().id;
    assert_eq!(of_shape(&doc, None, page, 7), "Sheet.7");
    assert_eq!(of_selection(&doc, None, page, &[7, 8], &[]), "2 shapes selected, first Sheet.7");
    assert_eq!(of_selection(&doc, None, page, &[], &[]), "Nothing selected");
}
