//! The first text of a shape of the file whose element holds no paragraph: its paragraphs are written with their rows, where the element's content model has them.

use diacraft_doc::TextPart;
use diacraft_odg::{WriteError, WriteOptions, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real};
use crate::write::text::write_runs::{chars, chars_of, row_cell, set_parts, set_row, shape, the_shape};

/// The styles of the tests of an empty paragraph: `P1` is centred, 14 points and bold, and `L1` a list of round bullets.
const LOOK: &str = concat!(
    r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/><style:text-properties fo:font-size="14pt" fo:font-weight="bold"/></style:style>"#,
    r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="&#8226;"/></text:list-style>"#
);

/// The drawing after a save of `o`, with its content part.
fn saved(o: &Open) -> (Open, String) {
    let bytes = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}")).bytes;
    let content = part(&bytes, "content.xml");
    (open_bytes(bytes), content)
}

/// Paragraphs of a bulleted row are the items of one list, and the one after them stands beside it, all before the geometry.
#[test]
fn the_first_text_of_a_shape_may_be_a_list() {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "")));
    set_row(&mut o, "Paragraph", 0, &[("HorzAlign", 0.0), ("Bullet", 1.0)]);
    set_row(&mut o, "Paragraph", 1, &[("HorzAlign", 2.0)]);
    set_parts(&mut o, vec![TextPart::Pp(0), chars("one\ntwo\n"), TextPart::Pp(1), chars("three")]);
    let (back, content) = saved(&o);
    assert_eq!(chars_of(the_shape(&back.doc)), "one\ntwo\nthree");
    assert_eq!(row_cell(the_shape(&back.doc), "Paragraph", 0, "Bullet"), Some(1.0), "{content}");
    assert_eq!(row_cell(the_shape(&back.doc), "Paragraph", 1, "HorzAlign"), Some(2.0), "{content}");
    assert_eq!((content.matches("<text:list ").count(), content.matches("<text:list-item>").count()), (1, 2), "{content}");
    let places = ["</text:list>", "three</text:p>", "<draw:enhanced-geometry"].map(|mark| content.find(mark));
    assert!(places.iter().all(Option::is_some) && places.is_sorted(), "{places:?} in {content}");
}

/// The runs of a first text have the looks of their rows, and the drawing saved again without an edit keeps its bytes.
#[test]
fn the_first_text_of_a_shape_has_the_look_of_its_rows() {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "")));
    set_row(&mut o, "Character", 0, &[("Size", 0.25)]);
    set_row(&mut o, "Character", 1, &[("Size", 0.25), ("Style", 1.0)]);
    set_parts(&mut o, vec![TextPart::Cp(0), chars("ab"), TextPart::Cp(1), chars("cd")]);
    let (back, content) = saved(&o);
    let shape = the_shape(&back.doc);
    let mut row = 0;
    let mut looks = Vec::new();
    for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => {
                let cell = |name: &str| row_cell(shape, "Character", row, name).unwrap_or(0.0);
                looks.push((c.to_string(), cell("Size"), cell("Style")));
            }
            _ => {}
        }
    }
    assert_eq!(looks, [("ab".to_owned(), 0.25, 0.0), ("cd".to_owned(), 0.25, 1.0)], "{content}");
    let again = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(!again.edited && again.bytes == back.bytes);
}

/// The empty paragraph of a shape is kept for what it says, its style, while the shape has no text. A drawing written anew has the paragraphs of a first text in its place and no empty one beside
/// them, whatever element the shape is.
#[test]
fn a_first_text_takes_the_place_of_the_empty_paragraph_in_a_drawing_written_anew() {
    let auto = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#;
    let empty = [
        r#"<text:p text:style-name="P1"/>"#,
        r#"<text:h text:outline-level="1" text:style-name="P1"/>"#,
        r#"<text:list><text:list-item><text:p text:style-name="P1"/></text:list-item></text:list>"#,
    ];
    let frame = r#"draw:name="x" svg:x="1cm" svg:y="3cm" svg:width="4cm" svg:height="2.5cm""#;
    for inner in empty {
        for body in [
            shape("x", "1cm", inner),
            format!("<draw:rect {frame}>{inner}</draw:rect>"),
            format!("<draw:frame {frame}><draw:text-box>{inner}</draw:text-box></draw:frame>"),
            format!(r#"<draw:line draw:name="x" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm">{inner}</draw:line>"#),
        ] {
            let mut o = open(&Drawing::a4().auto(auto).page(&body));
            assert_eq!(chars_of(the_shape(&o.doc)), "", "{body}");
            set_parts(&mut o, vec![chars("typed\nhere")]);
            let bytes = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{body}: {e}")).bytes;
            let content = part(&bytes, "content.xml");
            assert_eq!(chars_of(the_shape(&open_bytes(bytes).doc)), "typed\nhere", "{body}: {content}");
            assert_eq!(content.matches("</text:p>").count() + content.matches("<text:p/>").count(), 2, "{body}: {content}");
        }
    }
}

/// Words typed in an empty paragraph of the file are on the rows its style gives: the paragraph and each one after it have that style, and no span says again what it says.
#[test]
fn words_typed_in_an_empty_paragraph_stand_in_it_with_no_style_of_their_own() {
    let mut o = open(&Drawing::a4().auto(LOOK).page(&shape("x", "1cm", r#"<text:p text:style-name="P1"/>"#)));
    set_parts(&mut o, vec![chars("typed\nhere")]);
    let (back, content) = saved(&o);
    let paragraphs = r#"<text:p text:style-name="P1">typed</text:p><text:p text:style-name="P1">here</text:p>"#;
    assert!(content.contains(paragraphs), "{content}");
    let styles = ["paragraph", "text"].map(|family| content.matches(&format!("style:family=\"{family}\"")).count());
    assert_eq!(styles, [1, 0], "no style of a paragraph or a run is made: {content}");
    let read = the_shape(&back.doc);
    assert_eq!(chars_of(read), "typed\nhere");
    assert_eq!((row_cell(read, "Paragraph", 0, "HorzAlign"), row_cell(read, "Character", 0, "Style")), (Some(1.0), Some(1.0)));
}

/// The empty item of a list takes the words that are typed in it, and stays an item.
#[test]
fn words_typed_in_an_empty_item_stand_in_the_item() {
    let list = r#"<text:list text:style-name="L1"><text:list-item><text:p text:style-name="P1"/></text:list-item></text:list>"#;
    let mut o = open(&Drawing::a4().auto(LOOK).page(&shape("x", "1cm", list)));
    assert_eq!(row_cell(the_shape(&o.doc), "Paragraph", 0, "Bullet"), Some(1.0));
    set_parts(&mut o, vec![chars("typed")]);
    let (back, content) = saved(&o);
    assert!(content.contains(&list.replace("/></text:list-item>", ">typed</text:p></text:list-item>")), "{content}");
    assert_eq!(row_cell(the_shape(&back.doc), "Paragraph", 0, "Bullet"), Some(1.0));
}

/// A format set on an empty box is saved into its file, and so is one that is taken away, though the paragraph of the file goes on saying it: DiaCraft's data has the rows of the box. An unedited save
/// changes nothing, before and after.
#[test]
fn a_format_changed_on_an_empty_paragraph_is_saved_and_none_changed_is_no_edit() {
    let drawing = Drawing::a4().auto(LOOK).page(&shape("x", "1cm", r#"<text:p text:style-name="P1"/>"#));
    let o = open(&drawing);
    let same = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    assert!(!same.edited && same.bytes == o.bytes);
    for (section, cells) in [("Paragraph", &[("HorzAlign", 2.0)][..]), ("Character", &[]), ("Character", &[("Style", 2.0)])] {
        let mut o = open(&drawing);
        set_row(&mut o, section, 0, cells);
        let (back, content) = saved(&o);
        let (made, read) = (the_shape(&o.doc), the_shape(&back.doc));
        for (section, cell) in [("Paragraph", "HorzAlign"), ("Character", "Style"), ("Character", "Size")] {
            assert_eq!(row_cell(read, section, 0, cell), row_cell(made, section, 0, cell), "{section}.{cell}: {content}");
        }
        assert_eq!(chars_of(read), "", "{content}");
        let again = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("{e}"));
        assert!(!again.edited && again.bytes == back.bytes, "a save of the file read again");
    }
}

/// Words typed on a row that another alignment was given stand at the right, and what the paragraph's style says of the run stays said by it.
#[test]
fn words_typed_at_the_right_in_a_centred_empty_paragraph_are_at_the_right() {
    let mut o = open(&Drawing::a4().auto(LOOK).page(&shape("x", "1cm", r#"<text:p text:style-name="P1"/>"#)));
    set_row(&mut o, "Paragraph", 0, &[("HorzAlign", 2.0)]);
    set_parts(&mut o, vec![chars("typed")]);
    let (back, content) = saved(&o);
    let read = the_shape(&back.doc);
    assert_eq!((row_cell(read, "Paragraph", 0, "HorzAlign"), row_cell(read, "Character", 0, "Style")), (Some(2.0), Some(1.0)), "{content}");
    assert!(!content.contains("<text:span"), "{content}");
}

/// A 3-D scene has no paragraph in its content model: a text set on one is refused in words.
#[test]
fn a_text_on_a_scene_is_refused() {
    let scene = r#"<dr3d:scene draw:name="x" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="3cm"><dr3d:cube/></dr3d:scene>"#;
    let mut o = open(&Drawing::a4().page(scene));
    set_parts(&mut o, vec![chars("typed")]);
    let refused = real(&o.doc, &o.bytes, &o.index);
    assert!(matches!(refused, Err(WriteError::Unsupported(_))), "{}", refused.map_or_else(|e| e.to_string(), |_| "saved".to_owned()));
}

/// A shape in a hyperlink is a shape of the page: its first text goes into its own element, and the hyperlink stays round it.
#[test]
fn the_first_text_of_a_shape_in_a_hyperlink_is_written_inside_the_shape() {
    let rect = r#"<draw:rect draw:name="x" svg:x="1cm" svg:y="3cm" svg:width="4cm" svg:height="2.5cm""#;
    for element in [format!("{rect}/>"), format!("{rect}><svg:title>made</svg:title></draw:rect>")] {
        let mut o = open(&Drawing::a4().page(&format!(r#"<draw:a xlink:type="simple" xlink:href="https://example.org/">{element}</draw:a>"#)));
        set_parts(&mut o, vec![chars("typed")]);
        let (back, content) = saved(&o);
        assert_eq!(chars_of(the_shape(&back.doc)), "typed", "{content}");
        assert!(content.contains("typed</text:p></draw:rect></draw:a>"), "{content}");
    }
}
