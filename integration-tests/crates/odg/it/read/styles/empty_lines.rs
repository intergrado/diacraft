//! An empty line has the height of the run that its end stands in. A paragraph with no letters whose markup holds a `text:span` gives its end the
//! look of the last span in it that states a size, one with none that of its paragraph's own style, and a save writes it back as such a span wherever a letter in that place would get one.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart, Value};
use diacraft_odg::{WriteOptions, write_with};

use crate::support::drawing::{Drawing, only, row_cell};
use crate::write::plan::write_core::{open, open_bytes, part};
use crate::write::shapes::write_new::{push_shape, rectangle};

const STYLES: &str = concat!(
    r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:fill="none"/></style:style>"#,
    r#"<style:style style:name="T32" style:family="text"><style:text-properties fo:font-size="32pt"/></style:style>"#,
    r#"<style:style style:name="T24" style:family="text"><style:text-properties fo:font-size="24pt"/></style:style>"#,
    r#"<style:style style:name="TF" style:family="text"><style:text-properties fo:font-size="32pt" fo:font-family="'Liberation Serif'" fo:language="de" fo:country="DE"/></style:style>"#,
    r#"<style:style style:name="Par24" style:family="paragraph"><style:text-properties fo:font-size="24pt"/></style:style>"#,
    r#"<style:style style:name="Par24child" style:family="paragraph" style:parent-style-name="Par24"/>"#,
    r#"<style:style style:name="Pcentre" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#,
    r#"<style:style style:name="Small" style:family="text"><style:text-properties fo:font-size="10pt"/></style:style>"#,
    r#"<style:style style:name="Mid" style:family="text"><style:text-properties fo:font-size="14pt"/></style:style>"#,
    r#"<style:style style:name="Big" style:family="text"><style:text-properties fo:font-size="32pt"/></style:style>"#,
    r##"<style:style style:name="Red" style:family="text"><style:text-properties fo:color="#ff0000"/></style:style>"##,
    r#"<style:style style:name="Twice" style:family="text"><style:text-properties fo:font-size="200%"/></style:style>"#,
    r#"<style:style style:name="Parsmall" style:family="paragraph"><style:text-properties fo:font-size="10pt"/></style:style>"#,
    r#"<style:style style:name="Parbig" style:family="paragraph"><style:text-properties fo:font-size="32pt"/></style:style>"#
);

/// The default style of a drawing whose letters are 18 points.
const EIGHTEEN: &str = r#"<style:default-style style:family="graphic"><style:text-properties fo:font-size="18pt"/></style:default-style>"#;

/// Each empty paragraph that stands between two lines of 18 points, and the size in points of its line.
const EMPTY_PARAGRAPHS: [(&str, f64); 15] = [
    (r#"<text:p><text:span text:style-name="Big"/><text:span text:style-name="Red"/></text:p>"#, 32.0),
    (r#"<text:p><text:span text:style-name="Big"/><text:span/></text:p>"#, 32.0),
    (r#"<text:p><text:span text:style-name="Small"/><text:span text:style-name="Big"/><text:span text:style-name="Mid"/></text:p>"#, 14.0),
    (r#"<text:p><text:span text:style-name="Big"><text:span text:style-name="Small"/></text:span></text:p>"#, 10.0),
    (r#"<text:p><text:span text:style-name="Small"><text:span text:style-name="Big"/></text:span></text:p>"#, 32.0),
    (r#"<text:p text:style-name="Parbig"><text:span text:style-name="Small"/></text:p>"#, 10.0),
    (r#"<text:p text:style-name="Parsmall"><text:span text:style-name="Big"/></text:p>"#, 32.0),
    (r#"<text:p text:style-name="Parbig"><text:span text:style-name="Red"/></text:p>"#, 32.0),
    (r#"<text:p text:style-name="Parbig"><text:span text:style-name="Twice"/></text:p>"#, 32.0),
    (r#"<text:p text:style-name="Parbig"/>"#, 32.0),
    // A size in percent on a span states none.
    (r#"<text:p><text:span text:style-name="Twice"/></text:p>"#, 18.0),
    (r#"<text:p><text:span text:style-name="Big"/><text:span text:style-name="Twice"/></text:p>"#, 32.0),
    (r#"<text:p><text:span text:style-name="Big"><text:span text:style-name="Twice"/></text:span></text:p>"#, 32.0),
    (r#"<text:p><text:span text:style-name="Twice"><text:span text:style-name="Big"/></text:span></text:p>"#, 32.0),
    (r#"<text:p/>"#, 18.0),
];

const E32: &str = r#"<text:p><text:span text:style-name="T32"/></text:p>"#;
const E24: &str = r#"<text:p><text:span text:style-name="T24"/></text:p>"#;

fn drawing(paragraphs: &str) -> Drawing {
    let shape = format!(r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="6cm">{paragraphs}</draw:rect>"#);
    Drawing::a4().auto(STYLES).page(&shape)
}

/// The size in points of the `Character` row on which each line of the text ends: at each line break and at the end. `None` for a row that states none.
fn line_sizes(shape: &Shape) -> Vec<Option<f64>> {
    let size = |ix: u32| {
        row_cell(shape, "Character", None, ix, "Size")
            .and_then(|c| c.value.as_ref())
            .and_then(Value::number)
            .map(|inches| (inches * 720.0).round() / 10.0)
    };
    let mut row = 0;
    let mut out = Vec::new();
    for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(chars) => out.extend(chars.matches('\n').map(|_| size(row))),
            _ => {}
        }
    }
    out.push(size(row));
    out
}

/// The line sizes of the one shape read from `paragraphs`.
fn read_sizes(paragraphs: &str) -> Vec<Option<f64>> {
    line_sizes(only(&open(&drawing(paragraphs)).doc))
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

/// What stands inside each `text:p` of `content`, in order.
fn paragraphs_of(content: &str) -> Vec<&str> {
    content
        .split("<text:p")
        .skip(1)
        .filter(|rest| rest.starts_with(['>', ' ', '/']))
        .map(|rest| {
            let (tag, inner) = rest.split_once('>').unwrap_or((rest, ""));
            if tag.ends_with('/') { "" } else { inner.split("</text:p>").next().unwrap_or_default() }
        })
        .collect()
}

/// The `fo:font-size` of the text style that the span of the paragraph `inner` names.
fn span_size<'c>(content: &'c str, inner: &str) -> Option<&'c str> {
    let name = inner.split("<text:span text:style-name=\"").nth(1)?.split('"').next()?;
    let from = content.find(&format!("style:name=\"{name}\""))?;
    let style = content.get(from..)?.split("</style:style>").next()?;
    style.split("fo:font-size=\"").nth(1)?.split('"').next()
}

/// The size in points of each line of the shape `element` of a drawing whose letters are 18 points by default.
fn sizes_in(element: &str) -> Vec<f64> {
    let drawing = Drawing::a4().common(EIGHTEEN).auto(STYLES).page(element);
    line_sizes(only(&open(&drawing).doc)).into_iter().map(|size| size.unwrap_or(18.0)).collect()
}

/// `paragraphs` in a rectangle, in a list of a rectangle and in a custom shape.
fn holders(paragraphs: &[&str]) -> [(&'static str, String); 3] {
    let frame = r#"draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="6cm""#;
    let plain = paragraphs.concat();
    let list: String = paragraphs.iter().map(|p| format!("<text:list-item>{p}</text:list-item>")).collect();
    let geometry = r#"<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/>"#;
    [
        ("a rectangle", format!("<draw:rect {frame}>{plain}</draw:rect>")),
        ("a list", format!("<draw:rect {frame}><text:list>{list}</text:list></draw:rect>")),
        ("a custom shape", format!("<draw:custom-shape {frame}>{plain}{geometry}</draw:custom-shape>")),
    ]
}

#[test]
fn a_paragraph_with_no_letters_gives_its_end_the_look_of_its_span() {
    let middle = read_sizes(&format!("<text:p>a</text:p>{E32}<text:p>c</text:p>"));
    let letters = middle[0];
    assert_ne!(letters, Some(32.0));
    assert_eq!(middle, [letters, Some(32.0), letters], "in the middle");

    let start = read_sizes(&format!("{E32}<text:p>c</text:p>"));
    assert_eq!(start[0], Some(32.0), "at the start: {start:?}");
    assert_ne!(start[1], Some(32.0), "the letters after it keep their own: {start:?}");

    assert_eq!(read_sizes(&format!("<text:p>a</text:p>{E32}")), [letters, Some(32.0)], "at the end");

    let two = read_sizes(&format!("<text:p>a</text:p>{E32}{E24}<text:p>c</text:p>"));
    assert_eq!(two, [letters, Some(32.0), Some(24.0), letters], "two in a row");
    let one_bare = read_sizes(&format!("<text:p>a</text:p>{E32}<text:p/><text:p>c</text:p>"));
    assert_eq!(one_bare, [letters, Some(32.0), letters, letters], "a line with no span does not take the one above it");

    let list: String = ["<text:p>a</text:p>", E32, "<text:p>c</text:p>"].iter().map(|p| format!("<text:list-item>{p}</text:list-item>")).collect();
    assert_eq!(read_sizes(&format!("<text:list>{list}</text:list>")), [letters, Some(32.0), letters], "in a list");
}

#[test]
fn an_empty_line_has_the_size_of_the_last_span_that_states_one_else_of_its_paragraph() {
    for (empty, size) in EMPTY_PARAGRAPHS {
        for (holder, element) in holders(&["<text:p>a</text:p>", empty, "<text:p>c</text:p>"]) {
            assert_eq!(sizes_in(&element), [18.0, size, 18.0], "{empty} in {holder}");
        }
    }
}

#[test]
fn an_empty_line_never_has_the_size_of_the_line_beside_it() {
    let big = r#"<text:p><text:span text:style-name="Big">a</text:span></text:p>"#;
    for (holder, element) in holders(&[big, "<text:p/>", "<text:p>c</text:p>"]) {
        assert_eq!(sizes_in(&element), [32.0, 18.0, 18.0], "after a line of 32 points, in {holder}");
    }
    for (holder, element) in holders(&["<text:p/>", big]) {
        assert_eq!(sizes_in(&element), [18.0, 32.0], "the first paragraph, before a line of 32 points, in {holder}");
    }
    // A line break is a character: the paragraph that holds one is not empty, and a span with no character beside it has no effect.
    let broken = r#"<text:p><text:span text:style-name="Big"/><text:line-break/></text:p>"#;
    for (holder, element) in holders(&["<text:p>a</text:p>", broken, "<text:p>c</text:p>"]) {
        assert!(!sizes_in(&element).contains(&32.0), "in {holder}: {:?}", sizes_in(&element));
    }
}

#[test]
fn of_two_spans_that_state_a_size_the_later_one_gives_an_empty_line_its_look() {
    let line = |spans: &str| read_sizes(&format!("<text:p>a</text:p><text:p>{spans}</text:p><text:p>c</text:p>"))[1];
    assert_eq!(line(r#"<text:span text:style-name="T24"><text:span text:style-name="T32"/></text:span>"#), Some(32.0), "one in the other");
    assert_eq!(line(r#"<text:span text:style-name="T32"><text:span text:style-name="T24"/></text:span>"#), Some(24.0), "one in the other");
    assert_eq!(line(r#"<text:span text:style-name="T32"/><text:span text:style-name="T24"/>"#), Some(24.0), "one after the other");
}

#[test]
fn a_span_with_no_character_beside_letters_has_no_effect() {
    let plain = read_sizes("<text:p>a</text:p><text:p>b</text:p><text:p>c</text:p>");
    for beside in [r#"b<text:span text:style-name="T32"/>"#, r#"<text:span text:style-name="T32"/>b"#] {
        assert_eq!(read_sizes(&format!("<text:p>a</text:p><text:p>{beside}</text:p><text:p>c</text:p>")), plain, "{beside}");
    }
    // A shape whose only paragraph is empty has no text, span or no span.
    assert!(only(&open(&drawing(E32)).doc).text.is_none());
}

#[test]
fn a_line_with_no_span_takes_the_size_that_its_paragraph_style_states() {
    let line = |style: &str| read_sizes(&format!(r#"<text:p>a</text:p><text:p text:style-name="{style}"/><text:p>c</text:p>"#));
    let letters = line("none")[0];
    assert_ne!(letters, Some(24.0));
    assert_eq!(line("Par24"), [letters, Some(24.0), letters], "its own style");
    assert_eq!(line("Par24child"), [letters, Some(24.0), letters], "a parent of its style");
    let after_big =
        read_sizes(r#"<text:p><text:span text:style-name="T32">a</text:span></text:p><text:p text:style-name="Pcentre"/><text:p>c</text:p>"#);
    assert_eq!(
        after_big,
        [Some(32.0), Some(12.0), Some(12.0)],
        "a style that states no size leaves the line on the paragraph's own row, as the words after it"
    );
    // A save from the model says the size once, in the paragraph's style, and writes no span.
    let read = open(&drawing(r#"<text:p>a</text:p><text:p text:style-name="Par24"/><text:p>c</text:p>"#));
    let content = part(&saved(&read.doc), "content.xml");
    assert_eq!(paragraphs_of(&content)[1], "", "{content}");
    let style = content.split("style:name=\"Par24\"").nth(1).and_then(|rest| rest.split("</style:style>").next()).unwrap_or_default();
    assert!(style.contains(r#"fo:font-size="24pt""#), "{content}");
}

#[test]
fn the_style_that_the_shape_names_gives_an_empty_line_the_size_that_words_with_no_span_have() {
    let line = |empty: &str| {
        let big = r#"<text:p><text:span text:style-name="T32">a</text:span></text:p>"#;
        let shape = format!(
            r#"<draw:rect draw:style-name="gr1" draw:text-style-name="Par24" svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="6cm">{big}{empty}<text:p>c</text:p></draw:rect>"#
        );
        line_sizes(only(&open(&Drawing::a4().common(EIGHTEEN).auto(STYLES).page(&shape)).doc))
    };
    // The paragraph with no style, and one whose style states no size. The words `c` take the 24 points of the style that the shape names, as the shape's own size.
    for empty in ["<text:p/>", r#"<text:p text:style-name="Pcentre"/>"#] {
        let sizes = line(empty);
        assert_eq!(sizes[0], Some(32.0), "{empty}: {sizes:?}");
        assert_eq!(sizes[1], sizes[2], "{empty}: the empty line and the words with no span: {sizes:?}");
        assert_ne!(sizes[1], Some(32.0), "{empty}: not the size of the line above: {sizes:?}");
    }
}

#[test]
fn a_face_and_a_language_ride_on_an_empty_line_as_a_size_does() {
    let open = open(&drawing(r#"<text:p>a</text:p><text:p><text:span text:style-name="TF"/></text:p><text:p>c</text:p>"#));
    let shape = only(&open.doc);
    let ix = shape.text.iter().flat_map(|t| t.parts.iter()).find_map(|p| if let TextPart::Cp(ix) = p { Some(*ix) } else { None }).unwrap();
    for name in ["Size", "Font", "LangID"] {
        assert!(row_cell(shape, "Character", None, ix, name).is_some(), "row {ix} has no {name}");
    }
}

/// The drawing of `paragraphs`, saved from the model, has on each paragraph a span of the size in `sizes`, reads with the same lines, and is saved the same a second time.
fn saves_as(paragraphs: &str, sizes: &[Option<&str>]) {
    let read = open(&drawing(paragraphs));
    let bytes = saved(&read.doc);
    let content = part(&bytes, "content.xml");
    let written: Vec<Option<&str>> = paragraphs_of(&content).iter().map(|inner| span_size(&content, inner)).collect();
    assert_eq!(written, sizes, "{content}");
    let again = open_bytes(bytes);
    assert_eq!(line_sizes(only(&again.doc)), line_sizes(only(&read.doc)), "{content}");
    assert_eq!(part(&saved(&again.doc), "content.xml"), content, "a second save changes nothing");
}

/// Of the spans with no character of an empty paragraph, the one that states the line's size is written, and none where no span states one.
#[test]
fn a_save_from_the_model_writes_the_span_that_states_an_empty_line_s_size() {
    for (empty, size) in [
        (r#"<text:p><text:span text:style-name="Big"/><text:span text:style-name="Red"/></text:p>"#, Some("32pt")),
        (r#"<text:p text:style-name="Parsmall"><text:span text:style-name="Big"/></text:p>"#, Some("32pt")),
        (r#"<text:p text:style-name="Parbig"><text:span text:style-name="Small"/></text:p>"#, Some("10pt")),
        (r#"<text:p><text:span text:style-name="Twice"/></text:p>"#, None),
    ] {
        saves_as(&format!("<text:p>a</text:p>{empty}<text:p>c</text:p>"), &[None, size, None]);
    }
}

#[test]
fn a_save_from_the_model_writes_the_span_of_an_empty_line_again() {
    for (paragraphs, sizes) in [
        (format!("<text:p>a</text:p>{E32}<text:p>c</text:p>"), vec![None, Some("32pt"), None]),
        (format!("{E32}<text:p>c</text:p>"), vec![Some("32pt"), None]),
        (format!("<text:p>a</text:p>{E32}{E24}<text:p>c</text:p>"), vec![None, Some("32pt"), Some("24pt"), None]),
        // All one size, said by each span: the file had the empty line's span, and it is written.
        (
            format!(
                r#"<text:p><text:span text:style-name="T32">a</text:span></text:p>{E32}<text:p><text:span text:style-name="T32">c</text:span></text:p>"#
            ),
            vec![Some("32pt"), Some("32pt"), Some("32pt")],
        ),
    ] {
        saves_as(&paragraphs, &sizes);
    }
}

/// A shape made in DiaCraft with the text `a`, an empty line and `b`, the `Character` rows `sizes` in inches and the empty line's end on the row `end`.
fn new_shape(sizes: &[&str], end: u32) -> Shape {
    let mut shape = rectangle(11, "R11", (2.0, 3.0, 4.0, 3.0));
    let parts = vec![
        TextPart::Chars(Arc::from("a\n")),
        TextPart::Cp(end),
        TextPart::Chars(Arc::from("\n")),
        TextPart::Cp(0),
        TextPart::Chars(Arc::from("b")),
    ];
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    let mut section = Section::new("Character", None);
    for (ix, size) in (0u32..).zip(sizes) {
        let cells = [(CellName::new("Size"), Cell::read(None, Some(size), Some("PT"), None, &mut 1_000))].into_iter().collect();
        section.rows.push(Arc::new(Row { ix: Some(ix), cells, ..Row::default() }));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape
}

#[test]
fn an_empty_line_gets_a_span_wherever_a_letter_in_that_place_would() {
    for (sizes, end, expected) in
        [(vec![], 0, None), (vec!["0.25"], 0, Some("18pt")), (vec!["0.25", "0.25"], 1, Some("18pt")), (vec!["0.25", "0.5"], 1, Some("36pt"))]
    {
        let mut open = open(&Drawing::a4().page(""));
        push_shape(&mut open.doc, new_shape(&sizes, end));
        let content = part(&saved(&open.doc), "content.xml");
        let empty = paragraphs_of(&content)[1];
        assert_eq!(span_size(&content, empty), expected, "{sizes:?}, end on {end}: {content}");
        assert_eq!(empty.is_empty(), expected.is_none(), "{content}");
    }
}

/// A shape made in DiaCraft with the text of `parts` and the `Character` rows `sizes`, each a row's number and its size in inches.
fn worded(parts: Vec<TextPart>, sizes: &[(u32, &str)]) -> Shape {
    let mut shape = rectangle(11, "R11", (2.0, 3.0, 4.0, 3.0));
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    // The shape follows the root's text look, as the engine's new shape does, so its letters take the root's size.
    Arc::make_mut(&mut shape.sheet).links = diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) };
    let mut section = Section::new("Character", None);
    for (ix, size) in sizes {
        let cells = [(CellName::new("Size"), Cell::read(None, Some(size), Some("PT"), None, &mut 1_000))].into_iter().collect();
        section.rows.push(Arc::new(Row { ix: Some(*ix), cells, ..Row::default() }));
    }
    Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(section));
    shape
}

/// A blank line of a text that states no size stands in the marked span that its letters stand in, is read back with no size of its own, and is saved again as it was.
#[test]
fn a_blank_line_of_a_new_text_gets_the_marked_span_of_its_letters() {
    let plain = |words: &str| vec![TextPart::Chars(Arc::from(words))];
    let bigger = vec![TextPart::Chars(Arc::from("one\n\n")), TextPart::Cp(1), TextPart::Chars(Arc::from("two"))];
    for (parts, sizes, lines) in [
        (plain("one\n\nthree"), &[][..], vec![None; 3]),
        (plain("one\n\n\nthree"), &[][..], vec![None; 4]),
        (plain("\nthree"), &[][..], vec![None; 2]),
        (bigger, &[(1, "0.25")][..], vec![None, None, Some(18.0)]),
    ] {
        let mut made = open(&Drawing::a4().page(""));
        push_shape(&mut made.doc, worded(parts, sizes));
        let bytes = saved(&made.doc);
        let content = part(&bytes, "content.xml");
        assert!(content.contains(r#"diacraft:default-size="true""#), "{content}");
        let paragraphs = paragraphs_of(&content);
        assert_eq!(paragraphs.len(), lines.len(), "{content}");
        for inner in &paragraphs {
            assert_eq!(span_size(&content, inner), Some("12pt"), "{content}");
        }
        let again = open_bytes(bytes);
        assert_eq!(line_sizes(only(&again.doc)), lines, "{content}");
        // With a word of another size a second save from the model writes the plain words with no marked span, with or without a blank line, so it is not asked there.
        if !sizes.is_empty() {
            continue;
        }
        // The second save says the same on every paragraph in the same one style, and a third writes the same bytes of the part.
        let second = saved(&again.doc);
        let second_content = part(&second, "content.xml");
        let sizes = |content: &str| paragraphs_of(content).iter().map(|inner| span_size(content, inner).map(str::to_owned)).collect::<Vec<_>>();
        assert_eq!(sizes(&second_content), sizes(&content), "{second_content}");
        assert_eq!(second_content.matches("diacraft:default-size").count(), 1, "{second_content}");
        assert_eq!(part(&saved(&open_bytes(second).doc), "content.xml"), second_content, "a third save changes nothing");
    }
}
