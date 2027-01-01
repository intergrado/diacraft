use super::*;

/// The words of `text`, one after the other.
fn words(text: &str) -> Vec<&str> {
    let mut rest = text;
    let next = || {
        let (word, after) = rest.split_at(word_length(rest));
        rest = after;
        (!word.is_empty()).then_some(word)
    };
    std::iter::from_fn(next).collect()
}

#[test]
fn a_word_is_a_number_a_name_an_identifier_or_one_character() {
    let cases: [(&str, &[&str]); 8] = [
        ("", &[]),
        ("logwidth/2", &["logwidth", "/", "2"]),
        ("?f1L+$0", &["?f1L", "+", "$", "0"]),
        ("0.5Llogwidth", &["0.5", "Llogwidth"]),
        ("1e5logwidth", &["1e5", "logwidth"]),
        ("1eL", &["1", "eL"]),
        (".", &["."]),
        ("? é_a.b", &["?", " ", "é", "_a.b"]),
    ];
    for (text, wanted) in cases {
        assert_eq!(words(text), wanted, "{text}");
    }
}

#[test]
fn a_parameter_ends_at_a_command_that_stands_against_its_number() {
    for (piece, wanted) in [
        ("0Llogwidth", "0"),
        ("0.5L0", "0.5"),
        (".5L0", ".5"),
        ("-1e2L0", "-1e2"),
        ("500ZN", "500"),
        ("$0L0", "$0"),
        ("0", "0"),
        ("logwidth", "logwidth"),
        ("2logwidth", "2logwidth"),
        ("?f1L", "?f1L"),
        ("?1L", "?1L"),
        ("(logwidth-?r)/2Z", "(logwidth-?r)/2"),
        ("é", "é"),
        ("", ""),
    ] {
        assert_eq!(piece.get(..parameter_length(piece)), Some(wanted), "{piece}");
    }
}

#[test]
fn a_size_along_a_side_of_the_frame_is_named_by_the_box() {
    let named = |text, sides| named_by_the_box(text, sides);
    assert_eq!(named("M 0Llogwidth logheight", (true, true)).as_deref(), Some("M 0Lwidth height"));
    assert_eq!(named("logwidth/2+logheight", (true, false)).as_deref(), Some("width/2+logheight"));
    for text in ["?logwidth", "2logwidth", "mylogwidth", "width", ""] {
        assert_eq!(named(text, (true, true)), None, "{text}");
    }
}

/// `text` with the size of the frame named by the box along both sides.
fn both(text: &str) -> Option<String> {
    named_by_the_box(text, (true, true))
}

#[test]
fn the_size_of_the_frame_is_named_as_the_side_of_the_box() {
    for (text, wanted) in [
        ("logwidth", "width"),
        ("logwidth/2", "width/2"),
        ("min(logwidth,logheight)*$0/100000", "min(width,height)*$0/100000"),
        ("0-logwidth*-logheight", "0-width*-height"),
        ("( logheight )", "( height )"),
        ("M 0 0 L logwidth 0 ?a logheight Z N", "M 0 0 L width 0 ?a height Z N"),
        ("M0 0Llogwidth,logheight N", "M0 0Lwidth,height N"),
        ("M0 0Llogwidth 0L0 logheight", "M0 0Lwidth 0L0 height"),
        ("M0 0.5Llogwidth 0L0Llogheight 1e2Llogheight", "M0 0.5Lwidth 0L0Lheight 1e2Lheight"),
        ("M$0 $0Llogwidth 0ZN", "M$0 $0Lwidth 0ZN"),
        ("logwidth+?logwidth", "width+?logwidth"),
        ("é logwidth é", "é width é"),
    ] {
        assert_eq!(both(text).as_deref(), Some(wanted), "{text}");
    }
}

#[test]
fn an_equation_of_that_name_and_a_longer_word_stay() {
    for text in [
        "",
        "width/2",
        "?logwidth",
        "?Flogwidth",
        "logwidths",
        "xlogwidth",
        "logwidth_1",
        "logwidth.a",
        "2logwidth",
        "0.5logwidth",
        "?f1Llogwidth",
        "$0+?f1",
        "é?ü",
    ] {
        assert_eq!(both(text), None, "{text}");
    }
}

#[test]
fn a_side_that_is_not_the_frames_keeps_the_size_of_the_frame() {
    assert_eq!(named_by_the_box("logwidth/logheight", (true, false)).as_deref(), Some("width/logheight"));
    assert_eq!(named_by_the_box("logwidth/logheight", (false, true)).as_deref(), Some("logwidth/height"));
    assert_eq!(named_by_the_box("logwidth/logheight", (false, false)), None);
}
