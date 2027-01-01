use super::*;

#[test]
fn the_six_names_and_numbers_are_read() {
    assert_eq!(unescape("a &amp; b &lt;c&gt; &quot;d&quot; &apos;e&apos; f&nbsp;g"), "a & b <c> \"d\" 'e' f\u{A0}g");
    assert_eq!(unescape("&#65;&#x42;&#X43;&AMP;&LT;&GT;&QUOT;"), "ABC&<>\"");
}

/// The HTML 4.01 reader takes what the six-name reader takes and every name of HTML 4.01: `&beta;` of the row, one name of each of its three
/// sets, and names that differ only in case.
#[test]
fn the_html4_reader_reads_the_names_of_html_401() {
    assert_eq!(
        unescape_html4("&beta; &copy; &alefsym; &euro; &Dagger;&dagger; &Alpha;&alpha;"),
        "\u{3b2} \u{a9} \u{2135} \u{20ac} \u{2021}\u{2020} \u{391}\u{3b1}"
    );
    assert_eq!(unescape_html4("&amp; &AMP; &apos; &#65; &#x42; &nbsp; &thetasym;"), "& & ' A B \u{a0} \u{3d1}");
    for text in ["&nope;", "&BETA;", "&copy", "& beta;", "&beta ;", "&thetasymx;", "&#beta;", "&;"] {
        assert_eq!(unescape_html4(text), text, "{text}");
    }
    assert!(matches!(unescape_html4("no reference"), Cow::Borrowed(_)));
}

/// The reader of labels that a browser draws: every name of the HTML standard that ends in `;`, and numbers.
#[test]
fn the_html_reader_reads_the_names_of_the_standard_and_numbers() {
    assert_eq!(unescape_html("&check; &star; &lbrack; &NotEqualTilde; &COPY; &eacute;"), "\u{2713} \u{2606} [ \u{2242}\u{338} \u{a9} \u{e9}");
    assert_eq!(unescape_html("&amp; &apos; &#65; &#x42; &#150; &nbsp;&lang;&rang;"), "& ' A B \u{2013} \u{a0}\u{27e8}\u{27e9}");
    for text in ["&Copy;", "&copyx;", "&copy", "&;", "& copy;", "&copy ;", "&#copy;"] {
        assert_eq!(unescape_html(text), text, "{text}");
    }
    assert!(matches!(unescape_html("no reference"), Cow::Borrowed(_)));
}

#[test]
fn another_name_a_missing_semicolon_and_a_long_body_stay_as_written() {
    for text in ["&copy;", "&hellip;", "&amp", "&amp ;", "&;", "&#;", "&#x;", "&#xZZ;", "&#12a;", "&", "&&", "a & b", "&AmP;", "&NBSP;", "&APOS;"] {
        assert_eq!(unescape(text), text, "{text}");
    }
    let long = format!("&#{};", "0".repeat(40));
    assert_eq!(unescape(&long), long, "a body past the window is not looked for");
    let padded = format!("&#{}65;", "0".repeat(20));
    assert_eq!(unescape(&padded), "A", "zeros inside the window are digits");
}

#[test]
fn a_number_no_character_has_is_the_replacement_character_and_never_overflows() {
    assert_eq!(unescape("&#xD800;&#xDFFF;&#x110000;&#4294967296;&#99999999999999999999;&#xFFFFFFFFFF;"), "\u{FFFD}".repeat(6));
    assert_eq!(unescape("&#x10FFFF;"), "\u{10FFFF}");
    assert_eq!(unescape("&#0;"), "\u{0}", "the reader of labels removes it with the controls");
}

#[test]
fn the_numbers_from_0x80_to_0x9f_are_windows_1252() {
    assert_eq!(unescape("&#128;&#133;&#150;&#151;&#153;&#159;"), "\u{20AC}\u{2026}\u{2013}\u{2014}\u{2122}\u{178}");
    assert_eq!(unescape("&#x81;&#x8D;&#x8F;&#x90;&#x9D;"), "\u{81}\u{8D}\u{8F}\u{90}\u{9D}", "the five bytes it leaves unassigned stay controls");
    assert_eq!(unescape("&#127;&#160;"), "\u{7F}\u{A0}");
}

#[test]
fn every_number_below_a_thousand_and_the_edges_are_a_character() {
    for n in (0..1000u32).chain([0xD7FF, 0xD800, 0xDFFF, 0xE000, 0xFFFE, 0xFFFF, 0x10000, 0x10FFFF, 0x110000, u32::MAX]) {
        let c = numeric_char(n);
        if (0x80..=0x9F).contains(&n) {
            assert_ne!(c, '\u{FFFD}');
        } else if char::from_u32(n).is_none() {
            assert_eq!(c, '\u{FFFD}', "{n:#x}");
        } else {
            assert_eq!(u32::from(c), n);
        }
    }
}

#[test]
fn the_cost_counts_bytes_and_the_look_ahead_of_each_ampersand() {
    assert_eq!(cost(""), 0);
    assert_eq!(cost("abc"), 3);
    assert_eq!(cost("a&b"), 3 + WINDOW as u64);
    assert_eq!(cost("&&&&"), 4 + 4 * WINDOW as u64);
}

#[test]
fn text_with_no_ampersand_is_borrowed_and_multibyte_text_survives() {
    assert!(matches!(unescape("plain \u{e9}\u{4e2d}"), Cow::Borrowed(_)));
    assert_eq!(unescape("\u{e9}&amp;\u{4e2d}&#x1F600;\u{1F600}&"), "\u{e9}&\u{4e2d}\u{1F600}\u{1F600}&");
    // The window ends inside a multibyte character: the body is never sliced there.
    assert_eq!(unescape(&format!("&{}", "\u{e9}".repeat(40))), format!("&{}", "\u{e9}".repeat(40)));
}

#[test]
fn one_reference_at_a_place_is_read_as_a_browser_reads_it() {
    let shown = |raw: &str, at: usize| html_reference_at(raw, at).map(|(decoded, end)| (decoded.into_iter().collect::<String>(), end));
    assert_eq!(shown("a&copy;b", 1), Some(("\u{a9}".to_owned(), 7)));
    assert_eq!(shown("&#39;", 0), Some(("'".to_owned(), 5)));
    assert_eq!(shown("&NotEqualTilde;", 0), Some(("\u{2242}\u{338}".to_owned(), 15)));
    for (raw, at) in [("a & b;", 2), ("&nope;", 0), ("&amp", 0), ("x&amp;", 0), ("&amp;", 9)] {
        assert_eq!(shown(raw, at), None, "{raw}");
    }
}
