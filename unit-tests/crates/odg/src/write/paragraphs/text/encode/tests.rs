//! What a writer of a paragraph's characters gives when it may stop: the whole text, or more bytes than it was given. The caller refuses more bytes than that, so a text
//! that was cut is never kept.

use proptest::prelude::*;

use super::*;
use crate::write::paragraphs::text::wrap_paragraphs;
use crate::write::paragraphs::zero::Spaces;

/// What a paragraph's characters are made of here: plain ones, those with a reference, those with an element, and rows of spaces.
const PIECES: [&str; 11] = ["a", "é", "&", "<", " ", "  ", "     ", "\t", "\u{2028}", "a b", ""];

/// What stands between two pieces of a paragraph that holds elements.
const BETWEEN: [&str; 3] = ["", "<t:bookmark/>", "</t:span><t:span>"];

fn pieces() -> impl Strategy<Value = Vec<String>> {
    proptest::collection::vec(proptest::sample::select(&PIECES[..]).prop_map(str::to_owned), 0..8)
}

/// The paragraph of `pieces` as [`Spaces`] writes it with `most` bytes, the markup `between` after each piece.
fn in_pieces(pieces: &[String], between: &str, most: usize) -> String {
    let mut writer = Spaces::new(&pieces.concat(), "t", "").within(most);
    let mut out = String::new();
    for piece in pieces {
        writer.text(piece, &mut out);
        out.push_str(between);
    }
    out
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_text_that_was_cut_is_longer_than_the_most(pieces in pieces(), share in 0usize..=110) {
        let chars = pieces.concat();
        let whole = encode(&chars, "t", "");
        let most = whole.len() * share / 100;
        let cut = encode_within(&chars, "t", "", most);
        prop_assert!(cut == whole || cut.len() > most, "{most} bytes: {cut:?} of {whole:?}");
        prop_assert!(whole.len() > most || cut == whole, "{most} bytes are enough: {cut:?} of {whole:?}");
    }

    #[test]
    fn a_text_in_pieces_that_was_cut_is_longer_than_the_most(pieces in pieces(), between in proptest::sample::select(&BETWEEN[..]), share in 0usize..=110) {
        let whole = in_pieces(&pieces, between, usize::MAX);
        let most = whole.len() * share / 100;
        let cut = in_pieces(&pieces, between, most);
        prop_assert!(cut == whole || cut.len() > most, "{most} bytes: {cut:?} of {whole:?}");
        prop_assert!(whole.len() > most || cut == whole, "{most} bytes are enough: {cut:?} of {whole:?}");
    }

    #[test]
    fn paragraphs_left_without_their_span_were_given_more_than_the_most(paragraphs in proptest::collection::vec(pieces(), 0..5), share in 0usize..=110) {
        let xml: String = paragraphs.iter().map(|pieces| format!("<t:p>{}</t:p>", encode(&pieces.concat(), "t", ""))).collect();
        let whole = wrap_paragraphs(&xml, "t", "T1", usize::MAX);
        let most = (whole.len() - xml.len()) * share / 100;
        let cut = wrap_paragraphs(&xml, "t", "T1", most);
        prop_assert!(cut == whole || cut.len() - xml.len() > most, "{most} bytes: {cut:?} of {whole:?}");
        prop_assert!(whole.len() - xml.len() > most || cut == whole, "{most} bytes are enough: {cut:?} of {whole:?}");
    }
}

/// A row of spaces longer than one element says is several elements, and the writers stop between them as well: after the first one that passes the most.
#[test]
fn a_row_of_spaces_of_several_elements_is_cut_between_them() {
    let chars = " ".repeat(65_536 * 4);
    let (element, count) = ("<t:s t:c=\"65536\"/>", 4);
    let whole = element.repeat(count);
    for (most, elements) in [(0, 1), (1, 1), (17, 1), (18, 2), (36, 3), (71, 4), (72, 4), (usize::MAX, 4)] {
        let expected = element.repeat(elements);
        assert_eq!(encode_within(&chars, "t", "", most), expected, "{most} bytes");
        assert_eq!(in_pieces(std::slice::from_ref(&chars), "", most), expected, "{most} bytes, in pieces");
        assert!(expected == whole || expected.len() > most);
    }
}
