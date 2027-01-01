//! **The paragraph style that a shape names with `draw:text-style-name` gives its paragraphs nothing**, automatic or common, whatever it says, as LibreOffice
//! draws it. A paragraph takes what its own style and its spans' styles say, and the chain of the shape's graphic style. A dimension line is the exception: there the automatic style of that name
//! counts.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef, Value};

use crate::support::drawing::{Drawing, close, cm, only, row_cell};

/// The common graphic styles: an empty `standard` and default, and `G`, which says right, 14 points and red.
const COMMON: &str = concat!(
    r#"<style:default-style style:family="graphic"/><style:style style:name="standard" style:family="graphic"/>"#,
    r#"<style:style style:name="G" style:family="graphic" style:parent-style-name="standard"><style:paragraph-properties fo:text-align="end"/>"#,
    r##"<style:text-properties fo:font-size="14pt" fo:color="#ff0000"/></style:style>"##
);

/// `Ps` says 10 points alone, `Pa` the center alone, and `T8` 8 points to a span.
const OTHERS: &str = concat!(
    r#"<style:style style:name="Ps" style:family="paragraph"><style:text-properties fo:font-size="10pt"/></style:style>"#,
    r#"<style:style style:name="Pa" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#,
    r#"<style:style style:name="T8" style:family="text"><style:text-properties fo:font-size="8pt"/></style:style>"#
);

/// `P1`: right with 1 cm of room, a tab stop at 3 cm, 10 points, red and bold.
const P1: &str = concat!(
    r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="end" fo:margin-right="1cm">"#,
    r#"<style:tab-stops><style:tab-stop style:position="3cm"/></style:tab-stops></style:paragraph-properties>"#,
    r##"<style:text-properties fo:font-size="10pt" fo:color="#ff0000" fo:font-weight="bold"/></style:style>"##
);

const FRAME: &str = r#"svg:x="1cm" svg:y="1cm" svg:width="9cm" svg:height="2cm""#;
const ENDS: &str = r#"svg:x1="1cm" svg:y1="1cm" svg:x2="10cm" svg:y2="1cm""#;
const NAMED: &str = r#" draw:text-style-name="P1""#;
const WORD: &str = "<text:p>Ab</text:p>";

/// Every kind of shape that holds words, with `attrs` on it and `inner` in it.
fn kinds(attrs: &str, inner: &str) -> [(&'static str, String); 10] {
    let geometry = r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/>"#;
    [
        ("custom shape", format!("<draw:custom-shape{attrs} {FRAME}>{inner}{geometry}</draw:custom-shape>")),
        ("rectangle", format!("<draw:rect{attrs} {FRAME}>{inner}</draw:rect>")),
        ("ellipse", format!("<draw:ellipse{attrs} {FRAME}>{inner}</draw:ellipse>")),
        ("circle", format!("<draw:circle{attrs} {FRAME}>{inner}</draw:circle>")),
        ("polygon", format!(r#"<draw:polygon{attrs} {FRAME} svg:viewBox="0 0 100 100" draw:points="0,0 100,0 100,100">{inner}</draw:polygon>"#)),
        ("path", format!(r#"<draw:path{attrs} {FRAME} svg:viewBox="0 0 100 100" svg:d="M0 0L100 0 100 100Z">{inner}</draw:path>"#)),
        ("text box", format!("<draw:frame{attrs} {FRAME}><draw:text-box>{inner}</draw:text-box></draw:frame>")),
        ("line", format!("<draw:line{attrs} {ENDS}>{inner}</draw:line>")),
        ("connector", format!("<draw:connector{attrs} {ENDS}>{inner}</draw:connector>")),
        ("caption", format!(r#"<draw:caption{attrs} {FRAME} draw:caption-point-x="0cm" draw:caption-point-y="3cm">{inner}</draw:caption>"#)),
    ]
}

/// The drawing of one shape, with `P1` as an automatic style or a common one.
fn read(common_p1: bool, body: &str) -> Document {
    let drawing = Drawing::a4().common(COMMON).auto(OTHERS);
    let drawing = if common_p1 { drawing.common(P1) } else { drawing.auto(P1) };
    drawing.page(body).read().0
}

/// What the only shape shows for the cell `name` of row `ix` of `section`, its own or what its style sheets give.
fn shows(doc: &Document, section: &str, ix: u32, name: &str) -> Value {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).expect("a page").id), 0));
    let found = Resolver::new(doc).resolve_or_root(&sheet, &CellAddr::in_row(section, None, RowKey::Ix(ix), name));
    found.and_then(|found| found.value.cell.and_then(|cell| cell.value.clone())).unwrap_or_else(|| panic!("no {section}.{name} in row {ix}"))
}

fn number(doc: &Document, section: &str, ix: u32, name: &str) -> f64 {
    shows(doc, section, ix, name).number().unwrap_or_else(|| panic!("no number for {section}.{name}"))
}

/// The side, the room at the right, the size, the colour and the bold bit of row `ix`.
fn look(doc: &Document, ix: u32) -> (f64, f64, f64, String, f64) {
    let paragraph = (number(doc, "Paragraph", ix, "HorzAlign"), number(doc, "Paragraph", ix, "IndRight"));
    let characters = (number(doc, "Character", ix, "Size"), shows(doc, "Character", ix, "Color").text().to_owned());
    (paragraph.0, paragraph.1, characters.0, characters.1, number(doc, "Character", ix, "Style"))
}

fn tab_stop(doc: &Document) -> Option<f64> {
    row_cell(only(doc), "Tabs", None, 0, "Position0").and_then(|c| c.value.as_ref()).and_then(Value::number)
}

fn same_shape(a: &Shape, b: &Shape, what: &str) {
    assert_eq!(a.sheet, b.sheet, "{what}: the sheet of the shape");
    assert_eq!(a.text, b.text, "{what}: the text of the shape");
}

/// A paragraph with no style of its own is left, of the default size and black, with no margin and no tab stop, on every kind of shape, whether `P1` is automatic or common.
#[test]
fn a_paragraph_with_no_style_gets_nothing_from_the_style_the_shape_names() {
    for common in [false, true] {
        for ((what, named), (_, bare)) in kinds(NAMED, WORD).into_iter().zip(kinds("", WORD)) {
            let what = format!("{what}, common {common}");
            let (named, bare) = (read(common, &named), read(common, &bare));
            same_shape(only(&named), only(&bare), &what);
            assert_eq!(number(&named, "Paragraph", 0, "HorzAlign"), 0.0, "{what}: left");
            assert_eq!(number(&named, "Character", 0, "Style"), 0.0, "{what}: regular");
            assert_eq!(number(&named, "Paragraph", 0, "IndRight"), 0.0, "{what}: no room");
            assert_ne!(shows(&named, "Character", 0, "Color").text(), "#FF0000", "{what}: not red");
            assert!(number(&named, "Character", 0, "Size") > 11.0 / 72.0, "{what}: not 10 points");
            assert_eq!(tab_stop(&named), None, "{what}: no tab stop");
        }
    }
}

/// What a paragraph's own style and its spans' styles say stands, and nothing of the shape's style comes with it.
#[test]
fn a_paragraph_style_and_a_span_say_what_they_say_and_no_more() {
    let span = r#"<text:p><text:span text:style-name="T8">Ab</text:span></text:p>"#;
    for (what, inner) in [
        ("10 points", r#"<text:p text:style-name="Ps">Ab</text:p>"#),
        ("center", r#"<text:p text:style-name="Pa">Ab</text:p>"#),
        ("a span of 8 points", span),
    ] {
        for ((kind, named), (_, bare)) in kinds(NAMED, inner).into_iter().zip(kinds("", inner)) {
            same_shape(only(&read(false, &named)), only(&read(false, &bare)), &format!("{what}, {kind}"));
        }
    }
    let [(_, shape), ..] = kinds(NAMED, r#"<text:p text:style-name="Ps">Ab</text:p>"#);
    let doc = read(false, &shape);
    assert_eq!((number(&doc, "Paragraph", 0, "HorzAlign"), number(&doc, "Character", 0, "Size")), (0.0, 10.0 / 72.0));
    let [(_, shape), ..] = kinds(NAMED, r#"<text:p text:style-name="Pa">Ab</text:p>"#);
    assert_eq!(number(&read(false, &shape), "Paragraph", 0, "HorzAlign"), 1.0);
    let [(_, shape), ..] = kinds(NAMED, span);
    let doc = read(false, &shape);
    assert_eq!((number(&doc, "Paragraph", 0, "HorzAlign"), number(&doc, "Character", 0, "Size")), (0.0, 8.0 / 72.0));
}

/// Of two paragraphs, only the one that names `P1` itself is right, 10 points, red and bold.
#[test]
fn only_the_paragraph_that_names_the_style_itself_takes_it() {
    let inner = r#"<text:p>Ab</text:p><text:p text:style-name="P1">Cd</text:p>"#;
    for common in [false, true] {
        let [(_, shape), ..] = kinds(NAMED, inner);
        let doc = read(common, &shape);
        let (first, second) = (look(&doc, 0), look(&doc, 1));
        assert_eq!((first.0, first.1, first.4), (0.0, 0.0, 0.0), "common {common}: {first:?}");
        assert_ne!(first.3, "#FF0000", "common {common}");
        assert_eq!((second.0, second.2, second.3.as_str(), second.4), (2.0, 10.0 / 72.0, "#FF0000", 1.0), "common {common}");
        close(second.1, cm(1.0));
    }
}

/// A common graphic style above the shape still counts: right, 14 points and red.
#[test]
fn a_common_graphic_style_counts_where_the_shape_names_a_paragraph_style() {
    let attrs = format!(r#"{NAMED} draw:style-name="G""#);
    for common in [false, true] {
        for ((what, named), (_, bare)) in kinds(&attrs, WORD).into_iter().zip(kinds(r#" draw:style-name="G""#, WORD)) {
            same_shape(only(&read(common, &named)), only(&read(common, &bare)), &format!("{what}, common {common}"));
        }
        let [(_, shape), ..] = kinds(&attrs, WORD);
        let (side, room, size, colour, _) = look(&read(common, &shape), 0);
        assert_eq!((side, room, size, colour.as_str()), (2.0, 0.0, 14.0 / 72.0, "#FF0000"), "common {common}");
    }
}

/// A tab stop counts where the paragraph's own style is the one with it, and not where the shape alone names that style.
#[test]
fn a_tab_stop_counts_in_the_paragraphs_own_style_alone() {
    let own = r#"<text:p text:style-name="P1">Ab</text:p>"#;
    for common in [false, true] {
        let [(_, bare), ..] = kinds(NAMED, WORD);
        assert_eq!(tab_stop(&read(common, &bare)), None, "common {common}");
        let [(_, named), ..] = kinds(NAMED, own);
        close(tab_stop(&read(common, &named)).expect("the stop of the paragraph's own style"), cm(3.0));
    }
}

/// A shape with no paragraph or an empty one gets nothing from the style it names. Words typed into an empty paragraph keep that paragraph's own style, so one that names `P1` itself gives what `P1`
/// says, whether the shape names it too or not.
#[test]
fn typed_words_get_nothing_of_the_shapes_style_and_keep_the_empty_paragraphs_own() {
    for common in [false, true] {
        for inner in ["", "<text:p/>", r#"<text:p text:style-name="P1"/>"#] {
            for ((what, named), (_, bare)) in kinds(NAMED, inner).into_iter().zip(kinds("", inner)) {
                same_shape(only(&read(common, &named)), only(&read(common, &bare)), &format!("{what}, `{inner}`, common {common}"));
            }
        }
    }
}

/// On a dimension line the automatic style that `draw:text-style-name` names counts, before the shape's own graphic style; a common one does not.
#[test]
fn a_dimension_line_takes_the_automatic_style_it_names_and_no_common_one() {
    let graphic = r#"<style:style style:name="gr1" style:family="graphic"><style:text-properties fo:font-size="10pt"/></style:style>"#;
    let own = r##"<style:style style:name="own-12pt" style:family="paragraph"><style:text-properties fo:font-size="12pt" fo:color="#ff0000"/></style:style>"##;
    let common = r##"<style:style style:name="common-20pt" style:family="paragraph"><style:text-properties fo:font-size="20pt" fo:color="#ff0000"/></style:style>"##;
    let measure = |name: &str| {
        let line = format!(r#"<draw:measure draw:style-name="gr1" draw:text-style-name="{name}" {ENDS}><text:p>Ab</text:p></draw:measure>"#);
        Drawing::a4().common(COMMON).common(common).auto(graphic).auto(own).page(&line).read().0
    };
    let doc = measure("own-12pt");
    assert_eq!((number(&doc, "Character", 0, "Size"), shows(&doc, "Character", 0, "Color").text()), (12.0 / 72.0, "#FF0000"));
    let doc = measure("common-20pt");
    assert_eq!(number(&doc, "Character", 0, "Size"), 10.0 / 72.0);
    assert_ne!(shows(&doc, "Character", 0, "Color").text(), "#FF0000");
}
