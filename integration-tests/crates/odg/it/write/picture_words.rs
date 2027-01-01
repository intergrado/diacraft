//! The words another program put on a picture go back into the `draw:image` they came from when they are changed, and an unchanged drawing is written byte for byte.

use std::sync::Arc;

use diacraft_doc::Text;
use diacraft_odg::{OriginalPackage, WriteOptions, Written, write_with};
use diacraft_testkit_base::base64::base64;

use crate::package::flat::Flat;
use crate::read::shapes::shown_picture::{entity_svg, filtered_svg, png, svg, whole as metafile};
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part};
use crate::write::text::write_runs::{chars, chars_of, set_parts, the_shape};

/// The pictures of a frame, each with what stands in its `draw:image` beside it.
type Images = Vec<(Vec<u8>, String)>;

fn picture(inner: &str) -> Open {
    let frame = format!(
        r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"><draw:image xlink:href="Pictures/a">{inner}</draw:image></draw:frame>"#
    );
    let mut drawing = Drawing::a4().page(&frame);
    drawing.files.push(("Pictures/a".to_owned(), png()));
    open(&drawing)
}

fn save(o: &Open) -> Written {
    let original = OriginalPackage { bytes: &o.bytes, index: &o.index };
    write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// What stands inside the `draw:image` of the saved content.
fn in_image(content: &str) -> &str {
    image_at(content, 0)
}

fn image_at(content: &str, nth: usize) -> &str {
    let (from, _) = content.match_indices("<draw:image").nth(nth).expect("an image");
    let rest = &content[from..];
    let tag_end = rest.find('>').expect("an image tag") + 1;
    if rest[..tag_end].ends_with("/>") {
        return &rest[..tag_end];
    }
    let close = rest.find("</draw:image>").map_or(rest.len(), |end| end + "</draw:image>".len());
    &rest[..close]
}

fn paragraph(words: Option<&str>) -> String {
    words.map(|w| format!("<text:p>{w}</text:p>")).unwrap_or_default()
}

fn two_pictures(first: (&[u8], Option<&str>), second: (&[u8], Option<&str>)) -> [(&'static str, Open); 2] {
    let frame = format!(
        r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"><draw:image xlink:href="Pictures/a">{}</draw:image><draw:image xlink:href="Pictures/b">{}</draw:image></draw:frame>"#,
        paragraph(first.1),
        paragraph(second.1)
    );
    let mut drawing = Drawing::a4().page(&frame);
    drawing.files.push(("Pictures/a".to_owned(), first.0.to_vec()));
    drawing.files.push(("Pictures/b".to_owned(), second.0.to_vec()));
    let package = open(&drawing);
    let inline = |bytes: &[u8], words: Option<&str>| {
        format!("<draw:image><office:binary-data>{}</office:binary-data>{}</draw:image>", base64(bytes), paragraph(words))
    };
    let flat_frame = format!(
        r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm">{}{}</draw:frame>"#,
        inline(first.0, first.1),
        inline(second.0, second.1)
    );
    let flat = open_bytes(Flat::of(&Drawing::a4().page(&flat_frame)).bytes());
    [("package", package), ("flat", flat)]
}

fn content_of(bytes: &[u8], how: &str) -> String {
    if how == "flat" { String::from_utf8(bytes.to_vec()).expect("a flat drawing's text") } else { part(bytes, "content.xml") }
}

#[test]
fn a_save_without_a_change_keeps_the_words_on_a_picture_byte_for_byte() {
    let o = picture("<text:p>Left picture</text:p>");
    assert_eq!(save(&o).bytes, o.bytes);
}

#[test]
fn changed_words_go_back_into_the_image() {
    let mut o = picture("<text:p>Left picture</text:p>");
    set_parts(&mut o, vec![chars("Right picture")]);
    let saved = save(&o);
    let content = part(&saved.bytes, "content.xml");
    assert!(in_image(&content).contains("<text:p>Right picture</text:p>"), "{content}");
    assert_eq!(chars_of(the_shape(&open_bytes(saved.bytes).doc)), "Right picture");
}

#[test]
fn words_put_on_a_picture_that_had_none_go_into_the_image() {
    let mut o = picture("");
    set_parts(&mut o, vec![chars("New words")]);
    let content = part(&save(&o).bytes, "content.xml");
    assert!(in_image(&content).contains("New words"), "{content}");
}

#[test]
fn a_save_of_two_pictures_without_a_change_keeps_the_bytes() {
    let small_png = png();
    let small_svg = svg(1);
    let cases = [
        ("PNG, SVG with words", (small_png.as_slice(), None), (small_svg.as_slice(), Some("old words"))),
        ("SVG, PNG with words", (small_svg.as_slice(), None), (small_png.as_slice(), Some("old words"))),
    ];
    for (what, first, second) in cases {
        for (how, o) in two_pictures(first, second) {
            assert_eq!(save(&o).bytes, o.bytes, "{what}, {how}");
        }
    }
}

#[test]
fn a_changed_word_goes_back_into_the_second_image() {
    let small_png = png();
    let small_svg = svg(1);
    let cases = [
        ("a PNG and an SVG with words", (small_png.as_slice(), None), (small_svg.as_slice(), Some("old words"))),
        ("an SVG and a PNG with words", (small_svg.as_slice(), None), (small_png.as_slice(), Some("old words"))),
    ];
    for (what, first, second) in cases {
        for (how, mut o) in two_pictures(first, second) {
            assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{what}, {how}: words read");
            set_parts(&mut o, vec![chars("new words")]);
            let saved = save(&o);
            let content = content_of(&saved.bytes, how);
            assert!(!image_at(&content, 0).contains("new words"), "{what}, {how}: first image changed: {content}");
            assert!(image_at(&content, 1).contains("<text:p>new words</text:p>"), "{what}, {how}: second image: {content}");
            assert_eq!(chars_of(the_shape(&open_bytes(saved.bytes).doc)), "new words", "{what}, {how}: read back");
        }
    }
}

fn whole(o: &Open) -> Written {
    write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the whole save: {e}"))
}

/// What stands inside the first `draw:frame`.
fn frame_inner(content: &str) -> &str {
    let from = content.find("<draw:frame").expect("a frame");
    let rest = &content[from..];
    let tag_end = rest.find('>').expect("a frame tag") + 1;
    &rest[tag_end..rest.find("</draw:frame>").expect("a frame end")]
}

fn words_of(bytes: Vec<u8>) -> String {
    chars_of(the_shape(&open_bytes(bytes).doc))
}

#[test]
fn a_text_box_beside_a_picture_takes_its_new_words_itself() {
    let image = |inner: &str| format!("<draw:image><office:binary-data>{}</office:binary-data>{inner}</draw:image>", base64(&png()));
    for (what, beside) in [("a picture", image("")), ("a picture with the same words", image("<text:p>old words</text:p>"))] {
        let frame = format!(
            r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"><draw:text-box><text:p>old words</text:p></draw:text-box>{beside}</draw:frame>"#
        );
        let drawing = Drawing::a4().page(&frame);
        for (how, bytes) in [("package", open(&drawing).bytes), ("flat", Flat::of(&drawing).bytes())] {
            for words in ["new words", ""] {
                let what = format!("{what}, {how}, {words:?}");
                let mut o = open_bytes(bytes.clone());
                assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{what}: words read");
                set_parts(&mut o, vec![chars(words)]);
                let saved = save(&o);
                let content = content_of(&saved.bytes, how);
                assert!(content.contains(&beside), "{what}: the picture is as it was: {content}");
                assert_eq!(words_of(saved.bytes), words, "{what}: read back");
                let made = whole(&o);
                assert!(part(&made.bytes, "content.xml").contains("<draw:image"), "{what}: the picture is there, written whole");
                assert_eq!(words_of(made.bytes), words, "{what}: read back, written whole");
            }
        }
    }
}

#[test]
fn new_words_of_the_second_image_are_written_beside_an_empty_paragraph_of_the_first() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, mut o) in two_pictures((small_svg.as_slice(), Some("")), (small_png.as_slice(), Some("old words"))) {
        assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{how}: words read");
        let before = content_of(&o.bytes, how);
        set_parts(&mut o, vec![chars("new words")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        let expected = frame_inner(&before).replace("<text:p>old words</text:p>", "<text:p>new words</text:p>");
        assert_eq!(frame_inner(&content), expected, "{how}: only the words changed");
        assert_eq!(words_of(saved.bytes), "new words", "{how}: read back");
        let made = whole(&o);
        let content = part(&made.bytes, "content.xml");
        assert!(!content.contains("old words") && content.matches("<draw:image").count() >= 2, "{how}: written whole: {content}");
        assert_eq!(words_of(made.bytes), "new words", "{how}: read back, written whole");
    }
}

#[test]
fn new_words_of_a_png_before_an_svg_are_saved_and_written_whole() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, mut o) in two_pictures((small_png.as_slice(), Some("old words")), (small_svg.as_slice(), None)) {
        assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{how}: words read");
        let before = content_of(&o.bytes, how);
        set_parts(&mut o, vec![chars("new words")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        let expected = frame_inner(&before).replace("<text:p>old words</text:p>", "<text:p>new words</text:p>");
        assert_eq!(frame_inner(&content), expected, "{how}: only the words changed");
        assert_eq!(words_of(saved.bytes), "new words", "{how}: read back");
        let made = whole(&o);
        let content = part(&made.bytes, "content.xml");
        assert!(!content.contains("old words") && content.matches("<draw:image").count() >= 2, "{how}: written whole: {content}");
        assert_eq!(content.matches("<text:p>new words</text:p>").count(), 2, "{how}: the PNG and the SVG hold the words: {content}");
        assert_eq!(words_of(made.bytes), "new words", "{how}: read back, written whole");
    }
}

#[test]
fn words_taken_off_a_frame_of_two_pictures_do_not_come_back_from_the_other() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, mut o) in two_pictures((small_svg.as_slice(), Some("old words")), (small_png.as_slice(), Some("old words"))) {
        set_parts(&mut o, vec![chars("")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        assert!(!content.contains("old words") && content.matches("<draw:image").count() == 2, "{how}: {content}");
        assert_eq!(words_of(saved.bytes), "", "{how}: read back");
        let made = whole(&o);
        let content = part(&made.bytes, "content.xml");
        assert!(!content.contains("old words") && content.matches("<draw:image").count() >= 2, "{how}: written whole: {content}");
        assert_eq!(words_of(made.bytes), "", "{how}: read back, written whole");
    }
}

#[test]
fn an_edit_is_made_in_every_image_that_held_the_same_words() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, mut o) in two_pictures((small_svg.as_slice(), Some("old words")), (small_png.as_slice(), Some("old words"))) {
        let before = content_of(&o.bytes, how);
        set_parts(&mut o, vec![chars("new words")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        let expected = frame_inner(&before).replace("<text:p>old words</text:p>", "<text:p>new words</text:p>");
        assert_eq!(frame_inner(&content), expected, "{how}: both images, and only their words");
        assert_eq!(words_of(saved.bytes), "new words", "{how}: read back");
        let content = part(&whole(&o).bytes, "content.xml");
        assert_eq!(content.matches("<text:p>new words</text:p>").count(), 2, "{how}: written whole: {content}");
    }
}

#[test]
fn an_image_with_other_words_keeps_them_and_they_are_not_read_as_the_shapes() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, o) in two_pictures((small_svg.as_slice(), Some("old words")), (small_png.as_slice(), Some("their words"))) {
        for words in ["new words", ""] {
            let what = format!("{how}, {words:?}");
            let mut o = open_bytes(o.bytes.clone());
            assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{what}: words read");
            set_parts(&mut o, vec![chars(words)]);
            for (made, saved) in [("into the file", save(&o)), ("whole", whole(&o))] {
                let content = if made == "whole" { part(&saved.bytes, "content.xml") } else { content_of(&saved.bytes, how) };
                assert!(content.contains("<text:p>their words</text:p>"), "{what}, {made}: theirs are kept: {content}");
                let mut again = open_bytes(saved.bytes);
                assert_eq!(chars_of(the_shape(&again.doc)), words, "{what}, {made}: read back");
                // Words put back go into the picture shown, and theirs stay theirs.
                set_parts(&mut again, vec![chars("back again")]);
                let second = save(&again);
                let content = if made == "whole" { part(&second.bytes, "content.xml") } else { content_of(&second.bytes, how) };
                assert!(content.contains("<text:p>their words</text:p>"), "{what}, {made}, typed again: {content}");
                assert_eq!(words_of(second.bytes), "back again", "{what}, {made}: typed again, read back");
            }
        }
    }
}

#[test]
fn a_copy_of_a_frame_of_two_pictures_takes_its_words_into_each() {
    let (small_png, small_svg) = (png(), svg(1));
    for (first, second) in [(small_svg.as_slice(), small_png.as_slice()), (small_png.as_slice(), small_svg.as_slice())] {
        let [(_, mut o), _] = two_pictures((first, Some("old words")), (second, Some("old words")));
        let mut copy = the_shape(&o.doc).clone();
        copy.id = 77;
        copy.name = Some(Arc::from("y"));
        copy.text = Some(Arc::new(Text { parts: vec![chars("copy words")], ..Default::default() }));
        Arc::make_mut(o.doc.pages.get_mut(0).unwrap()).shapes.push(Arc::new(copy));
        let saved = save(&o);
        let content = part(&saved.bytes, "content.xml");
        assert_eq!(content.matches("<text:p>old words</text:p>").count(), 2, "the frame as it was: {content}");
        assert_eq!(content.matches("copy words").count(), 2, "each image of the copy: {content}");
        let again = open_bytes(saved.bytes);
        let copied = again.doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some("y")).expect("the copy");
        assert_eq!(chars_of(copied), "copy words", "read back");
    }
}

#[test]
fn words_typed_on_a_picture_that_is_not_the_first_of_its_frame_are_saved() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, mut o) in two_pictures((small_png.as_slice(), Some("")), (small_svg.as_slice(), Some(""))) {
        assert_eq!(chars_of(the_shape(&o.doc)), "", "{how}: no words");
        set_parts(&mut o, vec![chars("new words")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        assert!(image_at(&content, 1).contains("<text:p>new words</text:p>"), "{how}: the picture shown takes them: {content}");
        assert_eq!(words_of(saved.bytes), "new words", "{how}: read back");
    }
}

fn picture_of(o: &Open) -> Vec<u8> {
    the_shape(&o.doc).foreign.as_ref().and_then(|f| f.picture.as_ref()).expect("a picture").bytes.to_vec()
}

#[test]
fn a_save_of_an_svg_that_is_not_drawn_and_its_png_without_a_change_keeps_the_bytes() {
    let small_png = png();
    for unread in [filtered_svg(), entity_svg()] {
        for (what, first, second) in [("SVG first", unread.as_slice(), small_png.as_slice()), ("PNG first", small_png.as_slice(), unread.as_slice())]
        {
            for (how, o) in two_pictures((first, None), (second, Some("old words"))) {
                assert_eq!(save(&o).bytes, o.bytes, "{what}, {how}");
            }
        }
    }
}

/// The picture shown is not the one another program shows: the words are those of the one it shows.
#[test]
fn the_picture_shown_for_an_svg_that_is_not_drawn_has_the_words_of_the_svg() {
    let (small_png, emf) = (png(), metafile());
    for unread in [filtered_svg(), entity_svg()] {
        // (The place of the SVG among the two images, and the picture shown.)
        let cases = [("PNG, SVG", [&small_png, &unread], 1, &small_png), ("SVG, EMF", [&unread, &emf], 0, &emf)];
        for (what, [first, second], at, shown) in cases {
            let words = |n: usize| (n == at).then_some("old words");
            for (how, mut o) in two_pictures((first.as_slice(), words(0)), (second.as_slice(), words(1))) {
                let what = format!("{what}, {how}");
                assert_eq!(picture_of(&o), *shown, "{what}: the picture shown");
                assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{what}: words read");
                let before = content_of(&o.bytes, how);
                set_parts(&mut o, vec![chars("new words")]);
                let saved = save(&o);
                let content = content_of(&saved.bytes, how);
                let expected = frame_inner(&before).replace("<text:p>old words</text:p>", "<text:p>new words</text:p>");
                assert_eq!(frame_inner(&content), expected, "{what}: only the words of the SVG changed");
                let again = open_bytes(saved.bytes);
                assert_eq!((chars_of(the_shape(&again.doc)), picture_of(&again)), ("new words".to_owned(), shown.clone()), "{what}: read back");

                let made = whole(&o);
                let content = part(&made.bytes, "content.xml");
                assert_eq!(content.matches("<draw:image").count(), 2, "{what}: written whole: {content}");
                assert!(image_at(&content, at).contains("new words"), "{what}: written whole: {content}");
                assert!(!image_at(&content, 1 - at).contains("new words"), "{what}: the other holds none: {content}");
                let again = open_bytes(made.bytes);
                assert_eq!(
                    (chars_of(the_shape(&again.doc)), picture_of(&again)),
                    ("new words".to_owned(), shown.clone()),
                    "{what}: read back, written whole"
                );
            }
        }
    }
}

#[test]
fn the_same_words_of_a_png_and_an_svg_that_is_not_drawn_are_changed_in_both() {
    let (small_png, unread) = (png(), filtered_svg());
    for (how, mut o) in two_pictures((small_png.as_slice(), Some("old words")), (unread.as_slice(), Some("old words"))) {
        set_parts(&mut o, vec![chars("new words")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        assert_eq!(content.matches("<text:p>new words</text:p>").count(), 2, "{how}: {content}");
        assert_eq!(words_of(saved.bytes), "new words", "{how}: read back");
        let made = whole(&o);
        let content = part(&made.bytes, "content.xml");
        assert_eq!(content.matches("new words").count(), 2, "{how}: written whole: {content}");
        assert_eq!(words_of(made.bytes), "new words", "{how}: read back, written whole");
    }
}

#[test]
fn other_words_of_the_png_do_not_come_back_when_the_words_of_the_svg_are_taken_off() {
    let (small_png, unread) = (png(), filtered_svg());
    for (how, mut o) in two_pictures((small_png.as_slice(), Some("their words")), (unread.as_slice(), Some("old words"))) {
        assert_eq!(chars_of(the_shape(&o.doc)), "old words", "{how}: words read");
        set_parts(&mut o, vec![chars("")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        assert!(content.contains("<text:p>their words</text:p>") && !content.contains("old words"), "{how}: {content}");
        let mut again = open_bytes(saved.bytes);
        assert_eq!(chars_of(the_shape(&again.doc)), "", "{how}: read back");
        set_parts(&mut again, vec![chars("back again")]);
        let second = save(&again);
        let content = content_of(&second.bytes, how);
        assert!(image_at(&content, 1).contains("<text:p>back again</text:p>"), "{how}: the SVG takes them: {content}");
        assert!(content.contains("<text:p>their words</text:p>"), "{how}: theirs stay: {content}");
        assert_eq!(words_of(second.bytes), "back again", "{how}: typed again, read back");
    }
}

#[test]
fn words_typed_on_a_png_shown_for_an_svg_that_is_not_drawn_go_into_the_svg() {
    let (small_png, unread) = (png(), filtered_svg());
    for (how, mut o) in two_pictures((small_png.as_slice(), Some("")), (unread.as_slice(), Some(""))) {
        set_parts(&mut o, vec![chars("new words")]);
        let saved = save(&o);
        let content = content_of(&saved.bytes, how);
        assert!(image_at(&content, 1).contains("<text:p>new words</text:p>"), "{how}: {content}");
        assert_eq!(words_of(saved.bytes), "new words", "{how}: read back");
        let made = whole(&o);
        let content = part(&made.bytes, "content.xml");
        assert!(image_at(&content, 1).contains("new words"), "{how}: written whole: {content}");
        assert_eq!(words_of(made.bytes), "new words", "{how}: read back, written whole");
    }
}

#[test]
fn a_mark_of_the_first_image_that_the_file_holds_says_nothing() {
    let forged = format!("<draw:image diacraft-words-first=\"other\"><office:binary-data>{}</office:binary-data></draw:image>", base64(&svg(1)));
    let frame = format!(
        r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"><draw:image><office:binary-data>{}</office:binary-data><text:p>old words</text:p></draw:image>{forged}</draw:frame>"#,
        base64(&png())
    );
    let mut o = open_bytes(Flat::of(&Drawing::a4().page(&frame)).bytes());
    set_parts(&mut o, vec![chars("new words")]);
    let content = content_of(&save(&o).bytes, "flat");
    assert!(image_at(&content, 0).contains("<text:p>new words</text:p>"), "the picture shown takes them: {content}");
    let made = part(&whole(&o).bytes, "content.xml");
    assert!(!made.contains("diacraft-words-first"), "no made file holds it: {made}");
}

#[test]
fn a_mark_that_the_file_holds_on_an_image_says_nothing() {
    let forged = format!(
        "<draw:image diacraft-same-words=\"1\"><office:binary-data>{}</office:binary-data><text:p>their words</text:p></draw:image>",
        base64(&png())
    );
    let frame = format!(
        r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"><draw:image><office:binary-data>{}</office:binary-data><text:p>old words</text:p></draw:image>{forged}</draw:frame>"#,
        base64(&png())
    );
    let mut o = open_bytes(Flat::of(&Drawing::a4().page(&frame)).bytes());
    set_parts(&mut o, vec![chars("new words")]);
    let saved = save(&o);
    let content = content_of(&saved.bytes, "flat");
    assert!(content.contains("<text:p>their words</text:p>"), "theirs stay: {content}");
}

/// The save that follows `first`, of the drawing of `o` as the session has it now.
fn save_again(o: &Open, first: &Written) -> Written {
    let original = OriginalPackage { bytes: &first.bytes, index: &first.index };
    write_with(&o.doc, Some(&original), &WriteOptions::default()).unwrap_or_else(|e| panic!("the second save: {e}"))
}

#[test]
fn a_second_save_of_a_frame_of_two_pictures_is_made_as_the_first() {
    let (small_png, small_svg) = (png(), svg(1));
    for (how, mut o) in two_pictures((small_svg.as_slice(), Some("old words")), (small_png.as_slice(), Some("old words"))) {
        set_parts(&mut o, vec![chars("new words")]);
        let first = save(&o);
        let unchanged = save_again(&o, &first);
        assert_eq!(unchanged.bytes, first.bytes, "{how}: nothing changed, nothing written");
        set_parts(&mut o, vec![chars("third words")]);
        let second = save_again(&o, &first);
        let content = content_of(&second.bytes, how);
        assert_eq!(content.matches("third words").count(), 2, "{how}: both images again: {content}");
        assert_eq!(words_of(second.bytes.clone()), "third words", "{how}: read back");
        set_parts(&mut o, vec![chars("")]);
        let third = save_again(&o, &second);
        assert_eq!(words_of(third.bytes.clone()), "", "{how}: taken away");
        set_parts(&mut o, vec![chars("back again")]);
        let fourth = save_again(&o, &third);
        assert_eq!(words_of(fourth.bytes), "back again", "{how}: typed again");
    }
}

/// A frame of `images`, each a picture and what stands in its `draw:image` beside it, in a package and in a flat drawing that has the styles the paragraphs name.
fn styled_frame(images: &[(Vec<u8>, String)]) -> [(&'static str, Vec<u8>); 2] {
    let frame =
        |children: String| format!(r#"<draw:frame draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm">{children}</draw:frame>"#);
    let mut drawing = Drawing::a4();
    drawing.auto = concat!(
        r#"<style:style style:name="P1" style:family="paragraph"/>"#,
        r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#
    )
    .to_owned();
    let named = images.iter().enumerate().map(|(at, (_, inner))| format!(r#"<draw:image xlink:href="Pictures/i{at}">{inner}</draw:image>"#));
    let mut package = drawing.clone().page(&frame(named.collect()));
    package.files.extend(images.iter().enumerate().map(|(at, (picture, _))| (format!("Pictures/i{at}"), picture.clone())));
    let inline =
        images.iter().map(|(picture, inner)| format!("<draw:image><office:binary-data>{}</office:binary-data>{inner}</draw:image>", base64(picture)));
    let flat = Flat::of(&drawing.page(&frame(inline.collect()))).bytes();
    [("package", open(&package).bytes), ("flat", flat)]
}

/// Frames to type words on again: one picture, an SVG and a PNG that hold the same words, and two with other words beside, each with plain paragraphs and with styled ones.
fn frames_to_type_on() -> Vec<(String, Images)> {
    let plain = |words: &str| format!("<text:p>{words}</text:p>");
    let styled = |words: &str| format!(r#"<text:p text:style-name="P1"><text:span text:style-name="T1">{words}</text:span></text:p>"#);
    let mut frames = Vec::new();
    for (markup, how) in [(&plain as &dyn Fn(&str) -> String, "plain"), (&styled as &dyn Fn(&str) -> String, "styled")] {
        frames.push((format!("one picture, {how}"), vec![(png(), markup("old words"))]));
        frames.push((format!("an SVG and a PNG with the same words, {how}"), vec![(svg(1), markup("old words")), (png(), markup("old words"))]));
        frames.push((format!("an SVG and a PNG with other words, {how}"), vec![(svg(1), markup("old words")), (png(), markup("their words"))]));
    }
    frames
}

/// The `content.xml` of a package, else the flat drawing's text.
fn content_of_any(bytes: &[u8]) -> String {
    content_of(bytes, if bytes.starts_with(b"PK") { "package" } else { "flat" })
}

/// Reads `bytes`: the words of the shape, with every image of its frame still there, and the words that another program put in one still there.
fn check_typed(bytes: &[u8], words: &str, images: usize, what: &str) {
    let content = content_of_any(bytes);
    assert!(content.matches("<draw:image").count() >= images, "{what}: every image is there: {content}");
    if what.contains("other words") {
        assert!(content.contains("their words"), "{what}: theirs stay: {content}");
    }
    assert_eq!(words_of(bytes.to_vec()), words, "{what}: read back: {content}");
}

#[test]
fn words_typed_again_after_they_were_taken_away_and_saved_are_saved() {
    for (frame, images) in frames_to_type_on() {
        for (how, bytes) in styled_frame(&images) {
            // Saved into the file, and written whole as a `.diacraft` is.
            for written_whole in [false, true] {
                let what = format!("{frame}, {how}, written whole: {written_whole}");
                let made = |o: &Open| if written_whole { whole(o) } else { save(o) };
                let mut o = open_bytes(bytes.clone());
                set_parts(&mut o, vec![chars("")]);
                let away = made(&o);
                check_typed(&away.bytes, "", images.len(), &what);
                let mut again = open_bytes(away.bytes);
                set_parts(&mut again, vec![chars("back again")]);
                check_typed(&made(&again).bytes, "back again", images.len(), &what);
            }
        }
    }
}

#[test]
fn three_saves_in_a_row_take_words_away_type_them_and_change_them() {
    for (frame, images) in frames_to_type_on() {
        for (how, bytes) in styled_frame(&images) {
            let what = format!("{frame}, {how}");
            let mut o = open_bytes(bytes);
            set_parts(&mut o, vec![chars("")]);
            let away = save(&o);
            check_typed(&away.bytes, "", images.len(), &format!("{what}, taken away"));
            set_parts(&mut o, vec![chars("back again")]);
            let typed = save_again(&o, &away);
            check_typed(&typed.bytes, "back again", images.len(), &format!("{what}, typed"));
            set_parts(&mut o, vec![chars("third words")]);
            let changed = save_again(&o, &typed);
            check_typed(&changed.bytes, "third words", images.len(), &format!("{what}, changed"));
            // The same session written whole, as a `.diacraft` is.
            check_typed(&whole(&o).bytes, "third words", images.len(), &format!("{what}, written whole"));
        }
    }
}
