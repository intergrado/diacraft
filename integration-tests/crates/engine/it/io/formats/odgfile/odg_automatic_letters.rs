//! The words of a drawing of LibreOffice in the automatic colour are in the picture of the page: the file writes them as
//! `style:use-window-font-color="true"` with `loext:opacity="0%"`, on the graphic style `standard` or on the style of a span, and draws them opaque. A colour of its own
//! at 0% is not to be seen, so its picture is bare paper.

use serde_json::json;

use crate::run;
use crate::support::odg_build::{Dir, Drawing, open_drawing, rect};

const LOEXT: &str = r#"xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0""#;

const AUTOMATIC: &str = r#"style:use-window-font-color="true" loext:opacity="0%""#;

/// A drawing of one shape with no fill and no line on the graphic style `standard`, whose text properties say `standard`, holding `inner`; the text style `T1` says `span`.
fn drawing(standard: &str, span: &str, inner: &str) -> Drawing {
    let common = format!(
        r#"<style:style style:name="standard" style:family="graphic"><style:text-properties {LOEXT} fo:font-size="32pt" {standard}/></style:style>"#
    );
    let auto = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties draw:fill="none" draw:stroke="none"/></style:style><style:style style:name="T1" style:family="text"><style:text-properties {LOEXT} {span}/></style:style><style:style style:name="P1" style:family="paragraph"/>"#
    );
    let mut d = Drawing::new().common(&common).page(&rect("A", (2.0, 2.0, 16.0, 4.0), inner));
    d.auto = auto;
    d
}

/// The pixels of the picture of the page that are dark and not see-through.
fn ink(d: &Drawing) -> usize {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, d);
    run(&mut s, "file.export", json!({ "path": dir.path("a.png"), "dpi": 96 }));
    let bytes = dir.read("a.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes.as_slice())).read_info().expect("a PNG");
    let mut buf = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut buf).expect("a frame");
    let step = info.color_type.samples();
    buf[..info.buffer_size()].chunks(step).filter(|p| (step < 4 || p.get(3).is_some_and(|a| *a > 128)) && p.first().is_some_and(|v| *v < 128)).count()
}

#[test]
fn words_of_the_automatic_colour_are_in_the_picture_of_the_page() {
    let of_the_style = ink(&drawing(AUTOMATIC, "", "Words to be read"));
    assert!(of_the_style > 500, "words under the style: {of_the_style} dark pixels");
    let of_the_span = ink(&drawing("", AUTOMATIC, r#"<text:span text:style-name="T1">Words to be read</text:span>"#));
    assert!(of_the_span > 500, "words of a span: {of_the_span} dark pixels");
}

#[test]
fn words_of_a_colour_of_their_own_at_nought_leave_the_paper_bare() {
    let hidden = ink(&drawing(r##"fo:color="#000000" loext:opacity="0%""##, "", "Words to be read"));
    assert_eq!(hidden, 0);
}
