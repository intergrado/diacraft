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
