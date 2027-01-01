use super::*;
use crate::{Limits, read_frame};

const PAGE: &str = concat!(
    r#"<office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" "#,
    r#"xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3">"#,
    r#"<office:body><office:drawing><draw:page draw:name="one">SHAPES</draw:page></office:drawing></office:body></office:document>"#
);

/// What a read of all but the shapes holds grows with each shape by what the roll says of it, and by no shape.
#[test]
fn a_frame_holds_a_roll_and_no_shapes() {
    let of = |count: usize| {
        let shape = |k: usize| format!(r#"<draw:rect draw:name="shape {k:05}" svg:x="1cm" svg:y="{k}mm" svg:width="1cm" svg:height="1cm"/>"#);
        let bytes = PAGE.replace("SHAPES", &(0..count).map(shape).collect::<String>()).into_bytes();
        let (frame, report) = read_frame(&bytes, &Limits::default()).unwrap();
        assert_eq!(frame.rolls()[0].heads().len(), count);
        let whole = crate::read(&bytes, &Limits::default()).unwrap().0;
        (held_by_a_frame(&frame, &report), held_bytes(&whole))
    };
    let ((none, _), (some, whole)) = (of(0), of(1_000));
    let (heads, names) = (1_000 * size_of::<crate::RollHead>() as u64, 1_000 * (16 + 11));
    assert!(some - none >= heads + names, "{none} with no shape, {some} with a thousand");
    assert!(some - none < 4 * (heads + names) && some < whole / 4, "{some} with a thousand, whose drawing holds {whole}");
}
