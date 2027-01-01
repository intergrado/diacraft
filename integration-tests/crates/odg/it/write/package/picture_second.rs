//! Words typed on a picture whose frame holds more than one. The save puts a picture's words in the
//! `draw:image` DiaCraft reads them from: the picture shown when it holds words, else the first picture that does, else the one shown.

use diacraft_doc::TextPart;

use super::write_picture::save;
use crate::read::shapes::shown_picture::{flat, lettered, packaged, png, whole};
use crate::write::plan::write_core::{Open, open_bytes};
use crate::write::shapes::write_layers_review::set_text_of;

/// The drawing whose one frame holds `pictures`, as a package and as a flat drawing, with words typed on the picture.
fn typed_on(pictures: &[Vec<u8>]) -> [(&'static str, Open); 2] {
    [("package", packaged(pictures).bytes()), ("flat", flat(pictures).bytes())].map(|(how, bytes)| {
        let mut o = open_bytes(bytes);
        let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
        set_text_of(&mut o, id, vec![TextPart::Chars("typed words".into())]);
        (how, o)
    })
}

/// The control: the picture shown is the first of its frame, and its words are saved and read again.
#[test]
fn words_typed_on_a_picture_that_is_the_first_of_its_frame_are_read_again() {
    for (how, o) in typed_on(&[whole(), png()]) {
        let written = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{how}: not saved: {e}"));
        let back = open_bytes(written.bytes);
        let text = back.doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.clone().expect(how);
        assert!(matches!(text.parts.first(), Some(TextPart::Chars(chars)) if &**chars == "typed words"), "{how}: {:?}", text.parts);
    }
}

#[test]
fn words_typed_on_a_picture_that_is_not_the_first_of_its_frame_are_written_there_and_read_again() {
    for (how, o) in typed_on(&[lettered(), png()]) {
        let written = save(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{how}: not saved: {e}"));
        let back = open_bytes(written.bytes);
        let text = back.doc.pages.get(0).unwrap().shapes.get(0).unwrap().text.clone().expect(how);
        assert!(matches!(text.parts.first(), Some(TextPart::Chars(chars)) if &**chars == "typed words"), "{how}: {:?}", text.parts);
    }
}
