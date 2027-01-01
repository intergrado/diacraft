//! A shape's text.

use std::sync::Arc;

use diacraft_doc::TextPart;

use crate::support::{Opened, open, shape, with_shapes};

fn parts(opened: &Opened) -> Vec<TextPart> {
    opened.top(1).text.as_ref().expect("the shape has a text").parts.clone()
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// The runs, a paragraph's marker out of its place, and a marker that names no row.
#[test]
fn markers_start_runs_and_a_wrong_one_takes_the_first_row() {
    let opened = shape(
        "<Char IX='0'/><Char IX='1'><Style>1</Style></Char><Para IX='0'/><Para IX='1'/>\
         <Text><cp IX='0'/>ab<cp IX='1'/>cd<pp IX='1'/>e&#10;<cp IX='0'/>g<cp IX='5'/>h</Text>",
    );
    assert_eq!(
        parts(&opened),
        [TextPart::Cp(0), chars("ab"), TextPart::Cp(1), chars("cde\n"), TextPart::Cp(0), chars("g"), TextPart::Cp(0), chars("h")]
    );
    opened.counted(&[("vdx_text_marker_invalid", 1, &["cp IX=5"])]);
}

/// What an XML reader leaves of a line's end, and a carriage return that was written as one.
#[test]
fn line_feeds_end_paragraphs_and_a_carriage_return_breaks_a_line() {
    for (written, want) in [("a\r\nb", "a\nb"), ("a&#13;b", "a\u{2028}b"), ("a&#x2028;b", "a\u{2028}b"), (" a\tb ", " a\tb ")] {
        let opened = shape(&format!("<Text>{written}</Text>"));
        assert_eq!(parts(&opened), [chars(want)], "{written:?}");
        opened.counted(&[]);
    }
}

/// The control characters of the old format stand for what they mean in a shape's text and its fields.
#[test]
fn control_characters_of_the_old_format_stand_for_what_they_mean() {
    let opened = shape("<Text>Office&#xE00A;&#xE00A;80 sq. ft.</Text>");
    assert_eq!(parts(&opened), [chars("Office\n\n80 sq. ft.")]);
    opened.counted(&[]);

    let opened = shape("<Text>a&#xE00D;b</Text>");
    assert_eq!(parts(&opened), [chars("a\u{2028}b")]);
    opened.counted(&[]);

    let opened = shape("<Field IX='0'><Value>1</Value></Field><Text>n<fld IX='0'>&#xE000;</fld></Text>");
    assert_eq!(parts(&opened), [chars("n"), TextPart::Fld { ix: 0, text: Arc::from("") }]);
    opened.counted(&[]);
}

/// A line feed written as a control character starts a paragraph, so a paragraph's marker after it counts.
#[test]
fn a_line_feed_of_the_old_format_starts_a_paragraph() {
    let opened = shape("<Para IX='0'/><Para IX='1'/><Text>a&#xE00A;<pp IX='1'/>b</Text>");
    assert_eq!(parts(&opened), [chars("a\n"), TextPart::Pp(1), chars("b")]);
    opened.counted(&[]);
}

/// A field shows its text, and one that names no row is the text alone.
#[test]
fn a_field_is_its_row_and_the_text_it_shows() {
    let opened =
        shape("<Field IX='0'><Value>3</Value></Field><Text>n <fld IX='0'>3 mm</fld><pp IX='0'/> of <fld IX='4'>x</fld><!-- c --><odd/></Text>");
    assert_eq!(parts(&opened), [chars("n "), TextPart::Fld { ix: 0, text: Arc::from("3 mm") }, chars(" of x")]);
    opened.counted(&[("vdx_element_unknown", 1, &["odd"]), ("vdx_text_marker_invalid", 1, &["fld IX=4"])]);
}

/// A row of the master's shape is a row of the instance's text, and a text with no marker takes the first row there is.
#[test]
fn a_marker_may_name_a_row_of_the_master_s_shape() {
    let masters = "<Masters><Master ID='2'><Shapes><Shape ID='5' Type='Shape'><Char IX='0'/><Char IX='3'/></Shape></Shapes></Master></Masters>";
    let opened = open(&with_shapes(masters, "<Shape ID='1' Master='2' Type='Shape'><Text><cp IX='3'/>a<tp IX='2'/></Text></Shape>"));
    assert_eq!(parts(&opened), [TextPart::Cp(3), chars("a")]);
    opened.counted(&[]);
    let opened = shape("<Char IX='2'/><Text>a<cp/>b</Text>");
    assert_eq!(parts(&opened), [TextPart::Cp(2), chars("a"), TextPart::Cp(2), chars("b")]);
    opened.counted(&[("vdx_text_marker_invalid", 1, &["cp IX="])]);
}

/// An empty text of an instance is a text, which hides its master's.
#[test]
fn an_empty_text_is_one() {
    assert!(parts(&shape("<Text/>")).is_empty());
    assert!(shape("").top(1).text.is_none());
}
