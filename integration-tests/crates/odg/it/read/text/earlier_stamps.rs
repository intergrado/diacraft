//! **DiaCraft's data on a text stands in a file that 0.3.0 saved, where this program reads the same markup otherwise**: the stamp of the formatting is the one that the rules of 0.3.0 give. Where
//! the markup says something else than it did, the markup counts.
//!
//! The markup and the stamps are what the program of 0.3.0 wrote of drawings made up here, a field or a formula put into the words with it.

use diacraft_doc::{Document, Shape, TextPart};
use diacraft_odg::{Limits, ReadReport, read_partial};

use crate::support::drawing::{Drawing, meta, num, row_cell, shape, text};

/// The `Field` section of a field that shows the width of its shape.
const FIELD: &str = r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="3.543307086614173" U="CM" F="Width"/><Cell N="Format" V="esc(7)" U="STR"/><Cell N="Type" V="2"/></Row></Section>"#;

const LETTERS_OF_30: &str = r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.4166666666666667" U="PT"/></Row></Section>"#;

/// Two paragraphs of 30 points with an empty one between them, a field in the first. The empty one is a bare `text:p`.
const EMPTY_LINE: Saved = Saved {
    styles: r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="30pt"/></style:style>"#,
    named: "",
    words: r#"<text:p><text:span text:style-name="T1">one 9.00 cm.two</text:span></text:p><text:p/><text:p><text:span text:style-name="T1">three</text:span></text:p>"#,
    rows: &[("Character", LETTERS_OF_30), ("Field", FIELD)],
    text: "<Text><cp IX=\"0\"/>one <fld IX=\"0\">9.00 cm.</fld>two\n\nthree</Text>",
    stamps: ("60e2b4cacd1ecfb6", "fb652853706ec9f3"),
};

/// An empty line before the first letters, which are underlined, with the empty line behind them, and other letters that are not: all of 30 points. The data has the first line on a row that no letter is on.
const FIRST_LINE_EMPTY: Saved = Saved {
    styles: concat!(
        r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#000000" style:text-scale="100%" fo:font-size="30pt" fo:font-weight="normal" fo:font-style="normal" fo:font-variant="normal" style:text-underline-style="solid"/></style:style>"##,
        r##"<style:style style:name="T2" style:family="text"><style:text-properties fo:color="#000000" style:text-scale="100%" fo:font-size="30pt" fo:font-weight="normal" fo:font-style="normal" fo:font-variant="normal" style:text-underline-style="none"/></style:style>"##
    ),
    named: "P1",
    words: r#"<text:p></text:p><text:p><text:span text:style-name="T1">one</text:span></text:p><text:p></text:p><text:p><text:span text:style-name="T2">two</text:span></text:p>"#,
    rows: &[(
        "Character",
        concat!(
            r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.4166666666666667"/></Row>"#,
            r#"<Row IX="1"><Cell N="Color" V="0"/><Cell N="Style" V="4"/><Cell N="Case" V="0"/><Cell N="Pos" V="0"/><Cell N="FontScale" V="1"/><Cell N="Size" V="0.4166666666666667"/></Row>"#,
            r#"<Row IX="2"><Cell N="Color" V="0"/><Cell N="Style" V="0"/><Cell N="Case" V="0"/><Cell N="Pos" V="0"/><Cell N="FontScale" V="1"/><Cell N="Size" V="0.4166666666666667"/></Row></Section>"#
        ),
    )],
    text: "<Text><cp IX=\"0\"/>\n<cp IX=\"1\"/>one\n\n<cp IX=\"2\"/>two</Text>",
    stamps: ("fbc48467e9d52252", "324e725fa16fa2e5"),
};

/// The words of a shape whose `draw:text-style-name` names the style of its paragraph, as LibreOffice writes nearly every shape.
const NAMED_STYLE: Saved = Saved {
    styles: r#"<style:style style:name="Pe" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
    named: "Pe",
    words: r#"<text:p text:style-name="Pe">one 9.00 cm.two</text:p>"#,
    rows: &[("Paragraph", r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section>"#), ("Field", FIELD)],
    text: r#"<Text>one <fld IX="0">9.00 cm.</fld>two</Text>"#,
    stamps: ("7bd035ed6f5a82f4", "4ddcc1b9f893b8ee"),
};

/// The words of a shape that names a style with a side, a size and a weight, which its paragraphs do not name.
const NAMED_FOR_THE_SHAPE: Saved = Saved {
    styles: concat!(
        r#"<style:style style:name="Pl" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/><style:text-properties fo:font-size="28pt" fo:font-weight="bold"/></style:style>"#,
        r#"<style:style style:name="Pe" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#,
        r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="28pt" style:font-size-asian="28pt" style:font-size-complex="28pt" fo:font-weight="bold" style:font-weight-asian="bold" "#,
        r#"fo:font-style="normal" style:font-style-asian="normal" fo:font-variant="normal" style:font-weight-complex="normal" style:font-style-complex="normal" style:text-underline-style="none"/></style:style>"#
    ),
    named: "Pl",
    words: r#"<text:p text:style-name="Pe"><text:span text:style-name="T1">one 9.00 cm.two</text:span></text:p><text:p>three</text:p>"#,
    rows: &[
        (
            "Paragraph",
            r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="1"/></Row><Row IX="1"><Cell N="HorzAlign" V="2"/></Row></Section>"#,
        ),
        ("Character", r#"<Section N="Character"><Row IX="0"><Cell N="Style" V="1"/><Cell N="Size" V="0.3888888888888889" U="PT"/></Row></Section>"#),
        ("Field", FIELD),
    ],
    text: "<Text><pp IX=\"0\"/>one <fld IX=\"0\">9.00 cm.</fld>two\n<pp IX=\"1\"/>three</Text>",
    stamps: ("e26577487a2c57f9", "4b3ac112a26c7226"),
};

/// A span of half the size in one of 40 points, which 0.3.0 took of the 12 points of the shape.
const PERCENT: Saved = Saved {
    styles: concat!(
        r#"<style:style style:name="Half" style:family="text"><style:text-properties fo:font-size="50%"/></style:style>"#,
        r#"<style:style style:name="Big" style:family="text"><style:text-properties fo:font-size="40pt"/></style:style>"#
    ),
    named: "",
    words: r#"<text:p>o9.00 cm.ne</text:p><text:p><text:span text:style-name="Big">two <text:span text:style-name="Half">three</text:span></text:span></text:p>"#,
    rows: &[
        (
            "Character",
            r#"<Section N="Character"><Row IX="1"><Cell N="Size" V="0.5555555555555556" U="PT"/></Row><Row IX="2"><Cell N="Size" V="0.08333335" U="PT"/></Row></Section>"#,
        ),
        ("Field", FIELD),
    ],
    text: "<Text>o<fld IX=\"0\">9.00 cm.</fld>ne\n<cp IX=\"1\"/>two <cp IX=\"2\"/>three</Text>",
    stamps: ("138e2ae7b42ce6c6", "c7772fc87d0d2324"),
};

/// A span of Japanese that states no Latin language and has as many Latin letters as Japanese ones, since a field stands in it.
const ASIAN: Saved = Saved {
    styles: r#"<style:style style:name="Ja" style:family="text"><style:text-properties style:language-asian="ja" style:country-asian="JP"/></style:style>"#,
    named: "",
    words: r#"<text:p><text:span text:style-name="Ja">漢9.00 cm.字</text:span></text:p><text:p>abc</text:p>"#,
    rows: &[
        (
            "Character",
            r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="ja-JP"/></Row><Row IX="1"><Cell N="Size" V="0.1666667" U="PT"/></Row></Section>"#,
        ),
        ("Field", FIELD),
    ],
    text: "<Text><cp IX=\"0\"/>漢<fld IX=\"0\">9.00 cm.</fld>字\n<cp IX=\"1\"/>abc</Text>",
    stamps: ("9acafcf67a49cd15", "4b0b1b31187cc3c6"),
};

/// The words of [`NAMED_STYLE`] with a formula for the size of their letters, 20 points, which a span says in the markup.
const FORMULA: Saved = Saved {
    styles: concat!(
        r#"<style:style style:name="Pe" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"#,
        r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="20pt" style:font-size-asian="20pt" style:font-size-complex="20pt"/></style:style>"#
    ),
    named: "Pe",
    words: r#"<text:p text:style-name="Pe"><text:span text:style-name="T1">one 9.00 cm.two</text:span></text:p>"#,
    rows: &[
        ("Paragraph", r#"<Section N="Paragraph"><Row IX="0"><Cell N="HorzAlign" V="2"/></Row></Section>"#),
        ("Field", FIELD),
        ("Character", r#"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.2777777777777778" F="GUARD(20 pt)"/></Row></Section>"#),
    ],
    text: r#"<Text>one <fld IX="0">9.00 cm.</fld>two</Text>"#,
    stamps: ("4862dbcd4b85a227", "4ddcc1b9f893b8ee"),
};

/// What 0.3.0 wrote of the words of a shape: the automatic styles, the paragraph style that the shape names, the words, and its own data beside them.
#[derive(Clone, Copy)]
struct Saved {
    styles: &'static str,
    named: &'static str,
    words: &'static str,
    /// The sections of rows that the data carries, each with its name.
    rows: &'static [(&'static str, &'static str)],
    text: &'static str,
    /// `fp-format` and `fp-text`.
    stamps: (&'static str, &'static str),
}

impl Saved {
    /// The automatic styles, the style `gr1` of the shape with DiaCraft's data among them.
    fn auto(&self) -> String {
        let quoted = |xml: &str| xml.replace('&', "&amp;").replace('<', "&lt;").replace('"', "&quot;").replace('\n', "&#10;");
        let rows: String =
            self.rows.iter().map(|(name, rows)| format!(r#" diacraft:s-{name}="{}""#, quoted(&format!("<Sheet>{rows}</Sheet>")))).collect();
        let (format, characters) = self.stamps;
        format!(
            r#"{}<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="none" diacraft:version="1" diacraft:id="1"{rows} diacraft:text="{}" diacraft:fp-format="{format}" diacraft:fp-text="{characters}"/></style:style>"#,
            self.styles,
            quoted(self.text)
        )
    }

    /// The attributes of the element of the shape.
    fn attributes(&self) -> String {
        let named = if self.named.is_empty() { String::new() } else { format!(r#" draw:text-style-name="{}""#, self.named) };
        format!(r#"draw:style-name="gr1"{named} svg:x="2cm" svg:y="2cm" svg:width="9cm" svg:height="6cm""#)
    }

    /// The drawing: the words in a rectangle.
    fn drawing(&self) -> Drawing {
        self.holding(&format!("<draw:rect {}>{}</draw:rect>", self.attributes(), self.words))
    }

    fn holding(&self, shapes: &str) -> Drawing {
        let mut drawing = Drawing::a4().auto(&self.auto()).page(shapes);
        drawing.meta = Some(meta("DiaCraft/0.3.0"));
        drawing
    }
}

fn opened(drawing: &Drawing) -> (Document, ReadReport) {
    let (read, report) = read_partial(&drawing.bytes(), &Limits::default());
    (read.expect("the drawing reads"), report)
}

/// Whether the text of `shape` holds the field.
fn holds_the_field(shape: &Shape) -> bool {
    let field = shape.text.as_deref().is_some_and(|text| text.parts.iter().any(|part| matches!(part, TextPart::Fld { .. })));
    let formula = row_cell(shape, "Field", None, 0, "Value").and_then(|cell| cell.formula.text());
    assert_eq!(field, formula == Some("Width"), "the field and its row go together");
    field
}

/// DiaCraft's data stands on the first shape of `drawing`, and the report says nothing of it.
#[track_caller]
fn stands(drawing: &Drawing, what: &str) -> Document {
    let (doc, report) = opened(drawing);
    assert_eq!(report.warned("diacraft_stale"), 0, "{what}: {:?}", report.warnings);
    assert!(holds_the_field(shape(&doc, 0, 0)), "{what}: the field");
    doc
}

/// The markup counts on the first shape of `drawing`, and the report says so.
#[track_caller]
fn markup_counts(drawing: &Drawing, what: &str) -> Document {
    let (doc, report) = opened(drawing);
    assert_eq!(report.warned("diacraft_stale"), 1, "{what}: {:?}", report.warnings);
    assert!(!holds_the_field(shape(&doc, 0, 0)), "{what}: the field is the words that it showed");
    doc
}

/// The size of the letters on the row `row`, in points.
fn points(shape: &Shape, row: u32) -> f64 {
    (num(row_cell(shape, "Character", None, row, "Size")) * 7200.0).round() / 100.0
}

#[test]
fn an_empty_line_has_the_size_of_the_letters_before_it() {
    let doc = stands(&EMPTY_LINE.drawing(), "an empty line");
    let text = shape(&doc, 0, 0).text.as_deref().unwrap();
    let runs = text.parts.iter().filter(|part| matches!(part, TextPart::Cp(_))).count();
    assert_eq!((runs, points(shape(&doc, 0, 0), 0)), (1, 30.0), "one run from the first letter to the last");
}

#[test]
fn a_text_stands_whose_shape_names_the_style_of_its_paragraph() {
    let doc = stands(&NAMED_STYLE.drawing(), "the style of the paragraph");
    assert_eq!(num(row_cell(shape(&doc, 0, 0), "Paragraph", None, 0, "HorzAlign")), 2.0);
    let doc = stands(&NAMED_FOR_THE_SHAPE.drawing(), "a style of the shape alone");
    let sides = [0, 1].map(|row| num(row_cell(shape(&doc, 0, 0), "Paragraph", None, row, "HorzAlign")));
    assert_eq!((sides, points(shape(&doc, 0, 0), 0)), ([1.0, 2.0], 28.0));
}

#[test]
fn a_text_stands_whose_size_in_percent_was_taken_of_the_shape() {
    let doc = stands(&PERCENT.drawing(), "a share of a size");
    assert_eq!([1, 2].map(|row| points(shape(&doc, 0, 0), row)), [40.0, 6.0]);
}

#[test]
fn stating_default_black_keeps_the_fields_and_sizes_that_the_file_carries() {
    let mut drawing = PERCENT
        .drawing()
        .common(r##"<style:default-style style:family="graphic"><style:text-properties fo:color="#000000"/></style:default-style>"##);
    drawing.meta = Some(meta(concat!("DiaCraft/", env!("CARGO_PKG_VERSION"))));
    let doc = stands(&drawing, "the default states black");
    assert_eq!([1, 2].map(|row| points(shape(&doc, 0, 0), row)), [40.0, 6.0]);
}

#[test]
fn a_text_stands_whose_language_was_taken_from_most_of_its_letters() {
    let doc = stands(&ASIAN.drawing(), "Japanese among Latin letters");
    assert_eq!(text(row_cell(shape(&doc, 0, 0), "Character", None, 0, "LangID")), "ja-JP");
}

/// A text that begins with an empty line, with a later one behind underlined words. The bare first line says nothing of the row that it stands on in the data.
#[test]
fn an_empty_line_at_the_start_leaves_the_others_as_they_were() {
    let (doc, report) = opened(&FIRST_LINE_EMPTY.drawing());
    assert_eq!(report.warned("diacraft_stale"), 0, "{:?}", report.warnings);
    let parts = &shape(&doc, 0, 0).text.as_deref().unwrap().parts;
    let markers: Vec<u32> = parts.iter().filter_map(|part| if let TextPart::Cp(row) = part { Some(*row) } else { None }).collect();
    assert_eq!(markers, [0, 1, 2], "the runs of the data");
    assert_eq!([0, 1, 2].map(|row| points(shape(&doc, 0, 0), row)), [30.0; 3]);
}

/// The words of a member of a group, of a text box, of a line and of a connector.
#[test]
fn the_words_of_every_element_are_judged_so() {
    let (attributes, words) = (EMPTY_LINE.attributes(), EMPTY_LINE.words);
    let ends = r#"draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="9cm" svg:y2="6cm""#;
    for (what, element) in [
        ("a text box", format!("<draw:frame {attributes}><draw:text-box>{words}</draw:text-box></draw:frame>")),
        ("a line", format!("<draw:line {ends}>{words}</draw:line>")),
        ("a connector", format!(r#"<draw:connector {ends} svg:d="M2000 2000h3500v4000h3500" svg:viewBox="0 0 7001 4001">{words}</draw:connector>"#)),
        ("an ellipse", format!("<draw:ellipse {attributes}>{words}</draw:ellipse>")),
    ] {
        stands(&EMPTY_LINE.holding(&element), what);
    }
    let member = format!("<draw:g><draw:rect {attributes}>{words}</draw:rect></draw:g>");
    let (doc, report) = opened(&EMPTY_LINE.holding(&member));
    assert_eq!(report.warned("diacraft_stale"), 0, "a member: {:?}", report.warnings);
    assert!(holds_the_field(shape(&doc, 0, 0).children.get(0).expect("the member")));
}

/// Another program wrote another word, or gave a style another size, weight or side.
#[test]
fn a_change_of_the_words_or_of_a_style_makes_the_markup_count() {
    let changed = |saved: &Saved, from: &str, to: &str| {
        let mut drawing = saved.drawing();
        for part in [&mut drawing.auto, &mut drawing.pages] {
            *part = part.replacen(from, to, 1);
        }
        assert!(drawing.auto != saved.drawing().auto || drawing.pages != saved.drawing().pages, "{from} is in the drawing");
        drawing
    };
    let bold = r#"fo:font-size="30pt" fo:font-weight="bold""#;
    for (saved, from, to) in [
        (&EMPTY_LINE, ">three<", ">four<"),
        (&EMPTY_LINE, r#"fo:font-size="30pt""#, r#"fo:font-size="20pt""#),
        (&EMPTY_LINE, r#"fo:font-size="30pt""#, bold),
        (&NAMED_STYLE, "cm.two<", "cm.three<"),
        (&NAMED_STYLE, r#"fo:text-align="end""#, r#"fo:text-align="center""#),
        (&NAMED_STYLE, r#"fo:text-align="end""#, r#"fo:text-align="start""#),
        (&FORMULA, r#"fo:text-align="end""#, r#"fo:text-align="center""#),
        (&FORMULA, r#"fo:font-size="20pt""#, r#"fo:font-size="24pt""#),
        (&NAMED_FOR_THE_SHAPE, r#"fo:font-size="28pt" fo:font-weight="bold"/>"#, r#"fo:font-size="28pt"/>"#),
        (&NAMED_FOR_THE_SHAPE, r#"fo:text-align="center""#, r#"fo:text-align="start""#),
        (&PERCENT, r#"fo:font-size="50%""#, r#"fo:font-size="60%""#),
        (&PERCENT, r#"fo:font-size="40pt""#, r#"fo:font-size="44pt""#),
        (&ASIAN, r#"style:country-asian="JP"/>"#, r#"style:country-asian="JP" fo:font-weight="bold"/>"#),
    ] {
        markup_counts(&changed(saved, from, to), &format!("{from} is {to}"));
    }
    let doc = markup_counts(&changed(&EMPTY_LINE, r#"fo:font-size="30pt""#, r#"fo:font-size="20pt""#), "letters of 20 points");
    assert_eq!(points(shape(&doc, 0, 0), 0), 20.0, "the letters are as the markup says");
}

/// What 0.3.0 did not look at may have been put there since: a size of the empty line, letters that let the page through, hidden words.
#[test]
fn what_that_release_did_not_see_makes_the_markup_count() {
    let sized = Saved {
        styles: concat!(
            r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="30pt"/></style:style>"#,
            r#"<style:style style:name="T2" style:family="text"><style:text-properties fo:font-size="50pt"/></style:style>"#,
            r#"<style:style style:name="Pp" style:family="paragraph"><style:text-properties fo:font-size="50pt"/></style:style>"#
        ),
        ..EMPTY_LINE
    };
    let span = r#"<text:p><text:span text:style-name="T1">one 9.00 cm.two</text:span></text:p><text:p><text:span text:style-name="T2"/></text:p><text:p><text:span text:style-name="T1">three</text:span></text:p>"#;
    let paragraph = r#"<text:p><text:span text:style-name="T1">one 9.00 cm.two</text:span></text:p><text:p text:style-name="Pp"/><text:p><text:span text:style-name="T1">three</text:span></text:p>"#;
    for (what, words) in [("a span with a size", span), ("a paragraph style with a size", paragraph)] {
        let doc = markup_counts(&Saved { words, ..sized }.drawing(), what);
        assert_eq!(points(shape(&doc, 0, 0), 1), 50.0, "{what}: the empty line stands on a row of its own");
    }
    // The size of the letters before it is none that anybody misses.
    let bold = r#"<style:style style:name="T2" style:family="text"><style:text-properties fo:font-size="30pt" fo:font-weight="bold"/></style:style>"#;
    let styles = r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-size="30pt"/></style:style>"#;
    let mut same = Saved { words: span, styles, ..EMPTY_LINE }.drawing();
    same.auto.push_str(bold);
    stands(&same, "a span of the same size");
    let of_one_word = |styles, stamps| Saved {
        styles,
        named: "",
        words: r#"<text:p>o9.00 cm.ne <text:span text:style-name="T1">two</text:span></text:p>"#,
        rows: &[("Field", FIELD)],
        text: r#"<Text>o<fld IX="0">9.00 cm.</fld>ne two</Text>"#,
        stamps,
    };
    let hidden = r#"<style:style style:name="T1" style:family="text"><style:text-properties text:display="none"/></style:style>"#;
    let see_through = r#"<style:style style:name="T1" style:family="text"><style:text-properties xmlns:loext="urn:org:documentfoundation:names:experimental:office:xmlns:loext:1.0" loext:opacity="40%"/></style:style>"#;
    for (what, styles) in [("hidden words", hidden), ("letters that let the page through", see_through)] {
        markup_counts(&of_one_word(styles, ("7bd035ed6f5a82f4", "e5f08502bcb1a518")).drawing(), what);
    }
    stands(&of_one_word("", ("7bd035ed6f5a82f4", "e5f08502bcb1a518")).drawing(), "the same words with nothing of the kind");
}

/// The words are read a second time where the stamp is that of the earlier rules, and only there. The report and the counts are those of a file whose data has no stamp of the formatting.
#[test]
fn the_second_reading_leaves_nothing_behind() {
    let unstamped = |saved: &Saved| {
        let mut drawing = saved.drawing();
        drawing.auto = drawing.auto.replacen(&format!(r#" diacraft:fp-format="{}""#, saved.stamps.0), "", 1);
        drawing
    };
    for saved in [&EMPTY_LINE, &NAMED_STYLE, &NAMED_FOR_THE_SHAPE, &FORMULA, &PERCENT, &ASIAN] {
        let ((doc, twice), (same, once)) = (opened(&saved.drawing()), opened(&unstamped(saved)));
        assert_eq!(doc.pages, same.pages, "the drawing is the same");
        assert!(twice.work.text_units > once.work.text_units, "the words were read again");
        assert_eq!((&twice.kept, &twice.warning_counts, twice.stats.cells), (&once.kept, &once.warning_counts, once.stats.cells));
        assert!(twice.work.items <= once.work.items + 64, "{} items, and {} with no stamp", twice.work.items, once.work.items);
    }
    let plain = Saved {
        styles: "",
        named: "",
        words: "<text:p>o9.00 cm.ne two</text:p>",
        rows: &[("Field", FIELD)],
        text: r#"<Text>o<fld IX="0">9.00 cm.</fld>ne two</Text>"#,
        stamps: ("7bd035ed6f5a82f4", "e5f08502bcb1a518"),
    };
    let (held, unheld) = (opened(&plain.drawing()).1, opened(&unstamped(&plain)).1);
    assert_eq!(held.work.text_units, unheld.work.text_units, "a stamp that holds is judged by one reading");
}

/// A formula of the size of the letters, which no markup says, stands with the text.
#[test]
fn a_formula_of_the_letters_stands_with_the_text() {
    let doc = stands(&FORMULA.drawing(), "a formula");
    let size = row_cell(shape(&doc, 0, 0), "Character", None, 0, "Size");
    assert_eq!(size.and_then(|cell| cell.formula.text()), Some("GUARD(20 pt)"));
}
