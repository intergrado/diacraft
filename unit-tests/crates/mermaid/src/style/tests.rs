use super::{Paint, Style, pairs, points};
use crate::notes::{Notes, class};

fn read(list: &str) -> (Style, Vec<String>) {
    let mut notes = Notes::default();
    let style = Style::read(list, &mut notes);
    (style, notes.get(class::STYLE_UNSUPPORTED).map(|noted| noted.cases.clone()).unwrap_or_default())
}

#[test]
fn every_property_that_is_read_has_its_value() {
    let (style, unread) =
        read(" fill:#f9f , stroke: #333,stroke-width:4px,color:red,stroke-dasharray: 5 5,font-weight:bold,font-style:italic,font-size:16px");
    let wanted = Style {
        fill: Some(Paint::Colour("#f9f".to_owned())),
        stroke: Some(Paint::Colour("#333".to_owned())),
        stroke_width: Some(3.0),
        is_dashed: Some(true),
        colour: Some("red".to_owned()),
        is_bold: Some(true),
        is_italic: Some(true),
        letters: Some(12.0),
    };
    assert_eq!((style, unread), (wanted, Vec::new()));
}

#[test]
fn nothing_takes_a_fill_and_a_line_away() {
    let (style, _) = read("fill:none,stroke:Transparent,stroke-width:0,stroke-dasharray:0,font-weight:400,font-style:normal");
    assert_eq!((style.fill, style.stroke, style.stroke_width), (Some(Paint::Nothing), Some(Paint::Nothing), Some(0.0)));
    assert_eq!((style.is_dashed, style.is_bold, style.is_italic), (Some(false), Some(false), Some(false)));
}

#[test]
fn what_is_not_read_is_counted_by_its_name() {
    let (style, unread) = read("opacity:0.5,stroke-width:thick,Rx:5,font-size:2em,nonsense,,fill:");
    assert_eq!((style, unread), (Style::default(), ["opacity", "stroke-width", "rx", "font-size", "nonsense"].map(str::to_owned).to_vec()));
}

#[test]
fn a_comma_in_brackets_or_after_a_backslash_is_part_of_the_value() {
    assert_eq!(pairs("fill:rgb(1, 2, 3),a:b\\,c,d:\\e"), ["fill:rgb(1, 2, 3)", "a:b,c", "d:\\e"]);
    assert_eq!(pairs("a:((b,c,d:e"), ["a:((b,c,d:e"]);
    assert_eq!(pairs(""), [""]);
}

#[test]
fn a_length_is_in_pixels_unless_it_says_points() {
    for (text, value) in
        [("4px", Some(3.0)), ("4", Some(3.0)), ("1.5px", Some(1.125)), ("3pt", Some(3.0)), ("3 pt", Some(3.0)), (".5", Some(0.375)), ("0", Some(0.0))]
    {
        assert_eq!(points(text), value, "{text}");
    }
    for text in ["", "px", "-1px", "+1", "inf", "nan", "1e999", "2em", "50%", "1 2"] {
        assert_eq!(points(text), None, "{text}");
    }
}

#[test]
fn a_later_style_wins_where_it_says_something() {
    let mut style = read("fill:red,color:blue").0;
    style.take(read("fill:none,stroke:green").0);
    assert_eq!(style.fill, Some(Paint::Nothing));
    assert_eq!((style.colour.as_deref(), style.stroke), (Some("blue"), Some(Paint::Colour("green".to_owned()))));
}

#[test]
fn a_colour_longer_than_any_is_not_kept() {
    let (style, unread) = read(&format!("fill:{},color:{}", "a".repeat(129), "b".repeat(129)));
    assert_eq!((style, unread), (Style::default(), vec!["fill".to_owned(), "color".to_owned()]));
}

#[test]
fn style_words_are_read_in_any_letter_case() {
    for (written, lower) in [
        ("stroke-dasharray:None", "stroke-dasharray:none"),
        ("stroke-dasharray:NONE", "stroke-dasharray:none"),
        ("font-weight:Bold", "font-weight:bold"),
        ("font-weight:NORMAL", "font-weight:normal"),
        ("font-style:Italic", "font-style:italic"),
        ("font-style:Oblique", "font-style:oblique"),
        ("font-size:12PT", "font-size:12pt"),
        ("stroke-width:2PX", "stroke-width:2px"),
    ] {
        let (upper, upper_notes) = read(written);
        let (expected, expected_notes) = read(lower);
        assert!(expected_notes.is_empty(), "{lower}: {expected_notes:?}");
        assert_eq!(upper, expected, "{written}");
        assert!(upper_notes.is_empty(), "{written}: {upper_notes:?}");
    }
}

#[test]
fn a_word_that_is_not_a_style_value_is_still_noted() {
    let (style, unread) = read("font-weight:Heavy");
    assert_eq!((style.is_bold, unread), (None, vec!["font-weight".to_owned()]));
}
