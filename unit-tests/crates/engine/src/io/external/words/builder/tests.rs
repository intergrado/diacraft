use super::{Builder, Made};
use crate::formatting::TextFormat;

/// The words of `text`, every character with `format`.
fn words(text: &str, format: TextFormat) -> Made {
    let mut builder = Builder::default();
    builder.run(format);
    text.chars().for_each(|c| builder.push(c).unwrap());
    builder.finish(false).expect("words")
}

#[test]
fn words_with_no_format_have_no_spans_and_their_line_ends_are_one_each() {
    let made = words("a\r\nb\rc\u{202e}d\u{7}", TextFormat::default());
    assert_eq!(made.text, "a\nb\nc\u{202e}d", "no control character; one that turns text round stays");
    assert!(made.spans.is_empty());
    assert!(!made.cut && !made.left_out);
}

#[test]
fn a_format_is_a_span_over_its_characters() {
    let made = words("ab", TextFormat { bold: Some(true), ..TextFormat::default() });
    assert_eq!(made.spans.iter().map(|span| (span.start, span.end)).collect::<Vec<_>>(), [(0, 2)]);
}

#[test]
fn white_space_alone_is_no_words() {
    let mut builder = Builder::default();
    " \t\n".chars().for_each(|c| builder.push(c).unwrap());
    assert!(builder.finish(false).is_none());
}

#[test]
fn too_many_stretches_leave_the_words_plain() {
    let mut builder = Builder::default();
    for n in 0..1_100 {
        builder.run(TextFormat { bold: Some(n % 2 == 0), ..TextFormat::default() });
        builder.push('a').unwrap();
    }
    let made = builder.finish(false).expect("words");
    assert!(made.cut && made.spans.is_empty());
    assert_eq!(made.text.len(), 1_100);
}
