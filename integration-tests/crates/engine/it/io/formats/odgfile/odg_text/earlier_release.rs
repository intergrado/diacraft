//! **The words of an `.odg` that 0.3.0 saved are as that program showed them**, though this one reads the same markup otherwise: an empty line keeps the size of the letters round it, and a field or a formula that
//! a person put in stays. It is so when the file is opened, after an edit of another shape and after one of the same words.
//!
//! The markup, DiaCraft's data and its stamps are what the program of 0.3.0 wrote of drawings made up here.

use diacraft_doc::TextPart;
use diacraft_engine::{Session, check};
use serde_json::json;

use super::style_letters::{opened, picture};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, read_back, rect};

/// Five lines of 30 points, two of them empty, as a person typed them into a rectangle of a new drawing.
const LINES: Words = Words {
    styles: r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="30pt" style:font-size-asian="30pt" style:font-size-complex="30pt"/></style:style>"#,
    named: "P1",
    words: r#"<text:p><text:span text:style-name="T1">one</text:span></text:p><text:p></text:p><text:p><text:span text:style-name="T1">two</text:span></text:p><text:p></text:p><text:p><text:span text:style-name="T1">three</text:span></text:p>"#,
    data: &[
        ("s-Character", r#"<Sheet><Section N="Character"><Row IX="0"><Cell N="Size" V="0.4166666666666667"/></Row></Section></Sheet>"#),
        ("text", "<Text>one\n\ntwo\n\nthree</Text>"),
        ("fp-format", "8807438b8093c8cf"),
        ("fp-text", "3e46994bbb782e5d"),
    ],
};

/// A text of 30 points that begins with an empty line and has another behind the word that is underlined.
const FIRST_LINE_EMPTY: Words = Words {
    styles: concat!(
        r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#000000" style:text-scale="100%" fo:font-size="30pt" fo:font-weight="normal" fo:font-style="normal" fo:font-variant="normal" style:text-underline-style="solid"/></style:style>"##,
        r##"<style:style style:name="T2" style:family="text"><style:text-properties fo:color="#000000" style:text-scale="100%" fo:font-size="30pt" fo:font-weight="normal" fo:font-style="normal" fo:font-variant="normal" style:text-underline-style="none"/></style:style>"##
    ),
    named: "P1",
    words: r#"<text:p></text:p><text:p><text:span text:style-name="T1">one</text:span></text:p><text:p></text:p><text:p><text:span text:style-name="T2">two</text:span></text:p>"#,
    data: &[
        (
            "s-Character",
            concat!(
                r#"<Sheet><Section N="Character"><Row IX="0"><Cell N="Size" V="0.4166666666666667"/></Row>"#,
                r#"<Row IX="1"><Cell N="Color" V="0"/><Cell N="Style" V="4"/><Cell N="Case" V="0"/><Cell N="Pos" V="0"/><Cell N="FontScale" V="1"/><Cell N="Size" V="0.4166666666666667"/></Row>"#,
                r#"<Row IX="2"><Cell N="Color" V="0"/><Cell N="Style" V="0"/><Cell N="Case" V="0"/><Cell N="Pos" V="0"/><Cell N="FontScale" V="1"/><Cell N="Size" V="0.4166666666666667"/></Row></Section></Sheet>"#
            ),
        ),
        ("text", "<Text><cp IX=\"0\"/>\n<cp IX=\"1\"/>one\n\n<cp IX=\"2\"/>two</Text>"),
        ("fp-format", "fbc48467e9d52252"),
        ("fp-text", "324e725fa16fa2e5"),
    ],
};

/// The words of a shape of another program, aligned right by a style that the shape and its paragraph name. With 0.3.0 a field was put in and the size was given a formula.
const FIELD_AND_FORMULA: Words = Words {
    styles: concat!(
        r#"<style:style style:name="Pe" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
        r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="20pt" style:font-size-asian="20pt" style:font-size-complex="20pt"/></style:style>"#
    ),
    named: "Pe",
    words: r#"<text:p text:style-name="Pe"><text:span text:style-name="T1">one 9.00 cm.two</text:span></text:p>"#,
    data: &[
        ("s-Paragraph", r#"<Sheet><Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section></Sheet>"#),
        (
            "s-Field",
            r#"<Sheet><Section N="Field"><Row IX="0"><Cell N="Value" V="3.543307086614173" U="CM" F="Width"/><Cell N="Format" V="esc(7)" U="STR"/><Cell N="Type" V="2"/></Row></Section></Sheet>"#,
        ),
        (
            "s-Character",
            r#"<Sheet><Section N="Character"><Row IX="0"><Cell N="Size" V="0.2777777777777778" F="GUARD(20 pt)"/></Row></Section></Sheet>"#,
        ),
        ("text", r#"<Text>one <fld IX="0">9.00 cm.</fld>two</Text>"#),
        ("fp-format", "4862dbcd4b85a227"),
        ("fp-text", "4ddcc1b9f893b8ee"),
    ],
};

/// The words of one shape as 0.3.0 wrote them: the automatic styles, the paragraph style that the shape names, the paragraphs, and DiaCraft's data in the style of the shape.
struct Words {
    styles: &'static str,
    named: &'static str,
    words: &'static str,
    data: &'static [(&'static str, &'static str)],
}

impl Words {
    /// The file: a rectangle, `Words`, with the words, and another, `Other`.
    fn file(&self) -> Vec<u8> {
        self.drawing(self.words, self.data).bytes()
    }

    /// The words as a file says them that gives each empty line the size of the others.
    fn sized(&self) -> Vec<u8> {
        self.drawing(&self.words.replace("<text:p></text:p>", r#"<text:p><text:span text:style-name="T1"/></text:p>"#), &[]).bytes()
    }

    /// The same drawing with the paragraphs `words` and DiaCraft's data `data`.
    fn drawing(&self, words: &str, data: &[(&str, &str)]) -> Drawing {
        let quoted = |xml: &str| xml.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;").replace('\n', "&#10;");
        let data: String = data.iter().map(|(name, value)| format!(r#" diacraft:{name}="{}""#, quoted(value))).collect();
        let mut drawing = Drawing::new();
        drawing.generator = "DiaCraft/0.3.0".to_owned();
        drawing.auto.push_str(self.styles);
        drawing.auto.push_str(&format!(
            r#"<style:style style:name="words" style:family="graphic"><style:graphic-properties xmlns:diacraft="urn:app.diacraft:extension" draw:fill="none" draw:stroke="solid" draw:textarea-vertical-align="middle" draw:auto-grow-height="false" diacraft:version="1" diacraft:id="1"{data}/></style:style>"#
        ));
        let shape = format!(
            r#"<draw:custom-shape draw:style-name="words" draw:text-style-name="{}" draw:name="Words" svg:x="2cm" svg:y="2cm" svg:width="9cm" svg:height="12cm">{words}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#,
            self.named
        );
        drawing.page(&format!("{shape}{}", rect("Other", (14.0, 14.0, 3.0, 2.0), "")))
    }
}

/// How much of the drawing `Words` holds is there still: the count of its fields, and the formula of the size of its letters.
fn field_and_formula(s: &Session) -> (usize, Option<String>) {
    let doc = s.document().unwrap();
    let shape = doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.name_u.as_deref() == Some("Words")).expect("the shape");
    let fields = shape.text.as_deref().map_or(0, |text| text.parts.iter().filter(|part| matches!(part, TextPart::Fld { .. })).count());
    let row = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Character").and_then(|section| section.rows.first());
    (fields, row.and_then(|row| row.cells.get("Size")).and_then(|cell| cell.formula.text()).map(str::to_owned))
}

/// Moves the rectangle `Other`.
fn move_the_other(s: &mut Session) {
    let other = id_of(s.document().unwrap(), 0, "Other");
    run(s, "shape.move_by", json!({ "ids": [other], "dx": 0.5, "dy": 0.0 }));
}

/// Saves the drawing of `s` in its file `name`: the check finds nothing, and the file holds the drawing when it is opened again.
#[track_caller]
fn saved(s: &mut Session, dir: &Dir, name: &str, what: &str) -> Session {
    let said = run(s, "file.save", json!({}));
    let again = opened(dir, name);
    let differs = check::explain_odg(s.document().unwrap(), again.document().unwrap());
    assert_eq!((said["checked"]["classes"].clone(), differs), (json!([]), Vec::new()), "{what}");
    assert_eq!(read_back(&dir.read(name)).1.warned("diacraft_stale"), 0, "{what}: the data stands in the file");
    again
}

/// The lines stand where they stood: the two empty ones are as high as the others.
#[test]
fn the_empty_lines_are_as_high_as_the_program_that_saved_them_showed() {
    for (what, words) in [("empty lines between others", &LINES), ("an empty line at the start", &FIRST_LINE_EMPTY)] {
        let dir = Dir::new();
        dir.write("a.odg", &words.file());
        // The same words with a size on each empty line, and with none.
        dir.write("sized.odg", &words.sized());
        dir.write("bare.odg", &words.drawing(words.words, &[]).bytes());
        let shown = picture(&opened(&dir, "a.odg"));
        assert!(shown == picture(&opened(&dir, "sized.odg")), "{what}: the lines stand as with 30 points on each");
        assert!(shown != picture(&opened(&dir, "bare.odg")), "{what}: another program's file with no size there has lower ones");
    }
}

#[test]
fn a_save_with_no_edit_leaves_the_bytes_of_the_file() {
    for (what, words) in [("empty lines", &LINES), ("an empty line at the start", &FIRST_LINE_EMPTY), ("a field and a formula", &FIELD_AND_FORMULA)] {
        let dir = Dir::new();
        dir.write("a.odg", &words.file());
        let mut s = opened(&dir, "a.odg");
        run(&mut s, "file.save", json!({}));
        assert!(dir.read("a.odg") == words.file(), "{what}");
    }
}

/// Another shape is moved, twice, and the drawing saved each time. The words are never written, so the file keeps their stamp.
#[test]
fn the_words_stay_when_another_shape_is_edited() {
    let dir = Dir::new();
    dir.write("a.odg", &LINES.file());
    let mut s = opened(&dir, "a.odg");
    for turn in ["one edit", "a second one"] {
        move_the_other(&mut s);
        s = saved(&mut s, &dir, "a.odg", turn);
        assert!(content_of(&dir.read("a.odg")).contains("8807438b8093c8cf"), "{turn}");
    }
    let mut moved = opened(&dir, "a.odg");
    dir.write("sized.odg", &LINES.sized());
    let mut expected = opened(&dir, "sized.odg");
    move_the_other(&mut expected);
    move_the_other(&mut expected);
    assert!(picture(&moved) == picture(&expected), "the lines stand as they did");

    dir.write("a.odg", &FIELD_AND_FORMULA.file());
    moved = opened(&dir, "a.odg");
    let whole = (1, Some("GUARD(20 pt)".to_owned()));
    assert_eq!(field_and_formula(&moved), whole, "at the opening");
    for turn in ["one edit", "a second one"] {
        move_the_other(&mut moved);
        moved = saved(&mut moved, &dir, "a.odg", turn);
        assert_eq!(field_and_formula(&moved), whole, "{turn}");
    }
}

/// A letter typed among the words, and the shape itself moved: the save writes the words again, and what the earlier program put there is in the file.
#[test]
fn the_words_stay_when_the_same_shape_is_edited() {
    let typed = |s: &mut Session| {
        let id = id_of(s.document().unwrap(), 0, "Words");
        run(s, "shape.set_text", json!({ "id": id, "start": 1, "end": 2, "text": "nn" }));
    };
    let moved = |s: &mut Session| {
        let id = id_of(s.document().unwrap(), 0, "Words");
        run(s, "shape.move_by", json!({ "ids": [id], "dx": 0.25, "dy": 0.0 }));
    };
    for (what, edit) in [("a letter is typed", &typed as &dyn Fn(&mut Session)), ("the shape is moved", &moved)] {
        let dir = Dir::new();
        dir.write("a.odg", &LINES.file());
        dir.write("sized.odg", &LINES.sized());
        let (mut s, mut expected) = (opened(&dir, "a.odg"), opened(&dir, "sized.odg"));
        edit(&mut s);
        edit(&mut expected);
        assert!(picture(&saved(&mut s, &dir, "a.odg", what)) == picture(&expected), "{what}: the lines stand as they did");

        dir.write("a.odg", &FIELD_AND_FORMULA.file());
        let mut s = opened(&dir, "a.odg");
        edit(&mut s);
        let again = saved(&mut s, &dir, "a.odg", what);
        assert_eq!(field_and_formula(&again), (1, Some("GUARD(20 pt)".to_owned())), "{what}");
    }
}

/// Saved as a VSDX file and as a `.diacraft` file, the drawing holds the same.
#[test]
fn the_other_formats_get_the_words_as_they_were() {
    for name in ["b.vsdx", "b.diacraft"] {
        let dir = Dir::new();
        dir.write("a.odg", &LINES.file());
        let mut s = opened(&dir, "a.odg");
        let shown = picture(&s);
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert!(picture(&opened(&dir, name)) == shown, "{name}: the lines");

        dir.write("a.odg", &FIELD_AND_FORMULA.file());
        let mut s = opened(&dir, "a.odg");
        run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
        assert_eq!(field_and_formula(&opened(&dir, name)), (1, Some("GUARD(20 pt)".to_owned())), "{name}");
    }
}
