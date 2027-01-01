use std::sync::Arc;

use super::super::Rgb;
use super::super::char_look::CharLook;
use super::super::mark::Mark;
use super::super::para::Para;
use super::super::piece::Piece;
use super::super::rich::Rich;
use super::write;
use crate::formatting::BulletSize;

fn paragraph(text: &str) -> Para {
    Para { pieces: vec![Piece::new(0, text.to_owned())], ..Para::default() }
}

fn one(font: &str, text: &str) -> Rich {
    Rich {
        looks: vec![CharLook {
            font: font.to_owned(),
            size: 10.5,
            color: Rgb(1, 2, 3),
            bold: false,
            italic: false,
            underline: false,
            double_underline: false,
            ..CharLook::default()
        }],
        paragraphs: vec![paragraph(text)],
        ..Rich::default()
    }
}

#[test]
fn text_and_face_names_cannot_make_markup() {
    let html = write(&one("A';x:\"<b>&\\é", "<script>&\"'</script>"), 1_000).unwrap();
    assert_eq!(
        html,
        "<p style=\"margin:0;text-align:left\"><span style=\"font-family:'Axbé';font-size:10.5pt;color:#010203\">\
             &lt;script&gt;&amp;&quot;&#39;&lt;/script&gt;</span></p>"
    );
    assert!(write(&one("';<>", "x"), 1_000).unwrap().contains("font-family:'Arial'"));
}

/// The tag each of the paragraphs `texts` is written as, and whether its style keeps white space.
fn tags(texts: &[&str]) -> Vec<(&'static str, bool)> {
    let mut rich = one("Arial", "");
    rich.paragraphs = texts.iter().map(|text| paragraph(text)).collect();
    let html = write(&rich, 10_000).unwrap();
    html.match_indices("<p")
        .map(|(at, _)| {
            let opening: String = html[at..].chars().take_while(|c| *c != '>').collect();
            (if opening.starts_with("<pre") { "pre" } else { "p" }, opening.contains("white-space:pre-wrap"))
        })
        .collect()
}

#[test]
fn white_space_that_would_collapse_makes_the_paragraph_a_pre() {
    for text in ["a\tb", "a  b", "a  ", "a \u{2028}b", "a\u{2028} b"] {
        assert_eq!(tags(&[text]), [("pre", true)], "{text:?}");
    }
    for text in ["a b", "a b c", "a\u{2028}b", ""] {
        assert_eq!(tags(&[text]), [("p", false)], "{text:?}");
    }
}

/// A paste into DiaCraft trims the two ends of the whole text, and many programs show a `pre` as a block of code: a space at an end of the copy asks
/// only that white space be kept.
#[test]
fn a_space_at_an_end_of_the_copy_does_not_make_a_pre() {
    for text in [" a", "a ", " a "] {
        assert_eq!(tags(&[text]), [("p", true)], "{text:?}");
    }
    // A line inside the copy that ends or starts with a space would lose it.
    assert_eq!(tags(&["a ", "b"]), [("pre", true), ("p", false)]);
    assert_eq!(tags(&["a", " b"]), [("p", false), ("pre", true)]);
    assert_eq!(tags(&[" a", "b "]), [("p", true), ("p", true)]);
}

#[test]
fn a_fragment_past_its_budget_is_none() {
    let rich = one("Arial", &"<".repeat(100));
    let whole = write(&rich, usize::MAX).unwrap();
    assert_eq!(write(&rich, whole.len()).as_deref(), Some(whole.as_str()));
    assert_eq!(write(&rich, whole.len() - 1), None);
}

#[test]
fn a_fragment_with_a_list_past_its_budget_is_none() {
    let mut rich = one("Arial", "x");
    rich.paragraphs[0].mark = Mark::new(1, "\u{2192}", "Arial".to_owned(), 12.0, Rgb(1, 2, 3), BulletSize::Percent(100.0)).map(Arc::new);
    let whole = write(&rich, usize::MAX).unwrap();
    assert!(whole.starts_with("<ul ") && whole.ends_with("</li></ul>"), "{whole}");
    assert_eq!(write(&rich, whole.len()).as_deref(), Some(whole.as_str()));
    assert_eq!(write(&rich, whole.len() - 1), None);
}
