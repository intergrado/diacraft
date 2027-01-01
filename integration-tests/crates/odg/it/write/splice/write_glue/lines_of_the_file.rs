//! A `draw:line` of the file that the model glued to a shape is written as the `draw:connector` it then is, in its place.

use super::*;

/// The attributes a save writes on the element, whose values are looked at apart.
const WRITTEN: [&str; 10] = [
    "draw:type",
    "draw:start-shape",
    "draw:start-glue-point",
    "draw:end-shape",
    "draw:end-glue-point",
    "svg:d",
    "svg:viewBox",
    "svg:x2",
    "svg:y2",
    "draw:style-name",
];

/// What the line of [`lined`] holds.
const INSIDE: &str = r#"<svg:title>Way</svg:title><svg:desc>From here</svg:desc><text:p>seven</text:p>"#;

/// The line of [`lined`], shape 2: with the attributes of a line that another program wrote, one of a namespace nobody knows among them.
fn way(name: &str) -> String {
    format!(
        r#"<draw:line draw:style-name="ln" draw:layer="layout" draw:name="{name}" draw:caption-id="c" draw:class-names="k" xmlns:ext="urn:example:other" ext:mark="kept" svg:x1="6cm" svg:y1="12cm" svg:x2="9cm" svg:y2="8cm">{INSIDE}</draw:line>"#
    )
}

/// A drawing of A (`a`), the line `l` and B (`b`).
fn lined(line: &str) -> Drawing {
    let style = r##"<style:style style:name="ln" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#112233"/></style:style>"##;
    Drawing::a4().auto(style).page(&format!("{}{line}{}", rect("A", Some("a"), FRAME_A), rect("B", Some("b"), FRAME_B)))
}

/// `tag` without the attributes of [`WRITTEN`].
fn rest_of(tag: &str) -> String {
    let mut out = tag.to_owned();
    for name in WRITTEN {
        while let Some(at) = out.find(&format!(" {name}=\"")) {
            let value = at + name.len() + 3;
            let end = value + out[value..].find('"').unwrap() + 1;
            out.replace_range(at..end, "");
        }
    }
    out
}

/// Glued at a point and at the whole of a shape: the attributes of a connector are added and nothing that the element had goes; the rest of the page keeps its bytes.
#[test]
fn a_line_the_model_glued_is_written_as_a_connector_in_its_place() {
    let d = lined(&way("l"));
    for (part_glued, point) in [(103, Some("1")), (3, None)] {
        let mut o = open(&d);
        glue_end(&mut o.doc, 2, false, Some((A, part_glued)), (6.0, PAGE_H - 4.0));
        straight(&mut o.doc, 2, [(6.0, PAGE_H - 12.0), (6.0, PAGE_H - 4.0)]);
        let (content, back) = saved(&real, &o);
        let tag = tag_of(&content, "l");
        assert_eq!(attr(tag, "draw:type").as_deref(), Some("line"), "{tag}");
        assert_eq!((attr(tag, "draw:end-shape").as_deref(), attr(tag, "draw:end-glue-point").as_deref()), (Some("a"), point), "{tag}");
        assert_eq!(attr(tag, "draw:start-shape"), None, "{tag}");
        assert_eq!((attr(tag, "svg:x2").as_deref(), attr(tag, "svg:y2").as_deref()), (Some("6cm"), Some("4cm")), "{tag}");
        assert_eq!(attr(tag, "svg:d").as_deref(), Some("M 6000 12000 v -8000"), "{tag}");
        let line = way("l").replace("draw:line", "draw:connector");
        assert_eq!(rest_of(tag), rest_of(&line[..line.find('>').unwrap()]), "every other attribute stands");
        assert!(content.contains(&format!("{INSIDE}</draw:connector>")), "and what is inside: {content}");
        for other in [rect("A", Some("a"), FRAME_A), rect("B", Some("b"), FRAME_B)] {
            assert!(content.contains(&other), "{content}");
        }
        assert_eq!(glue_list(&back.doc), [(2, "end", A, part_glued)]);
        same_cells(&o.doc, &back.doc, &[2], &["BeginX", "BeginY", "EndX", "EndY", "Width"]);
        let again = real(&o.doc, &back.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == back.bytes, "a second save of the model is no edit");
    }
}

/// In a file of ODF 1.0 or 1.1 a connector has no place for a path: the line is a connector with its two ends, and nothing is said of a path that goes, for none does.
#[test]
fn a_line_of_a_file_of_an_older_version_has_no_path() {
    for version in ["1.0", "1.1"] {
        let mut d = lined(&way("l"));
        d.version = version.to_owned();
        let mut o = open(&d);
        glue_end(&mut o.doc, 2, false, Some((A, 103)), (6.0, PAGE_H - 4.0));
        let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{version}: the save was refused: {e}"));
        let content = part(&written.bytes, "content.xml");
        let tag = tag_of(&content, "l");
        assert_eq!((attr(tag, "svg:d"), attr(tag, "svg:viewBox")), (None, None), "{version}: {tag}");
        assert_eq!((attr(tag, "draw:type").as_deref(), attr(tag, "draw:end-shape").as_deref()), (Some("line"), Some("a")), "{version}: {tag}");
        assert!(written.notes.is_empty(), "{version}: {:?}", written.notes);
        assert_eq!(glue_list(&open_bytes(written.bytes).doc), [(2, "end", A, 103)], "{version}");
    }
}

/// The bytes of a file with a hundred lines and one glued: the other ninety-nine keep theirs, and a file with no glued line all of them.
#[test]
fn the_other_lines_of_the_page_keep_their_bytes() {
    let lines: String = (0..100).map(|k| way(&format!("l{k}"))).collect();
    let mut o = open(&lined(&lines));
    let unedited = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!unedited.edited && unedited.bytes == o.bytes, "an unedited save is the file");
    glue_end(&mut o.doc, 40, false, Some((A, 103)), (6.0, PAGE_H - 4.0));
    let (content, _) = saved(&real, &o);
    for k in (0..100).filter(|k| *k != 38) {
        assert!(content.contains(&way(&format!("l{k}"))), "the line {k}");
    }
    assert_eq!(content.matches("<draw:connector ").count(), 1);
}

/// A dimension line has no attribute that names a shape and is no line another program would measure as a connector: it is refused in its own words.
#[test]
fn a_dimension_line_is_refused_in_its_words() {
    let measure = r#"<draw:measure draw:name="l" svg:x1="6cm" svg:y1="12cm" svg:x2="9cm" svg:y2="8cm"/>"#;
    let mut o = open(&lined(measure));
    glue_end(&mut o.doc, 2, false, Some((A, 103)), (6.0, PAGE_H - 4.0));
    match real(&o.doc, &o.bytes, &o.index) {
        Err(diacraft_odg::WriteError::Unsupported(words)) => assert!(words.contains("a dimension line glued to a shape"), "{words}"),
        other => panic!("a glued dimension line was not refused in words: {:?}", other.map(|w| w.edited)),
    }
}

/// The cost and the glue of a page of `n` lines that the model glued to A at once.
fn glue_all(n: usize) -> (Cost, usize) {
    let body: String = (0..n).map(|k| way(&format!("l{k}"))).collect();
    let mut o = open(&lined(&body));
    let edits: Vec<Glued> = (0..u32::try_from(n).unwrap()).map(|k| (2 + k, k % 2 == 0, Some((A, 103)), (6.0, PAGE_H - 4.0))).collect();
    glue_ends(&mut o.doc, &edits);
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{n} lines glued at once: the save was refused: {e}"));
    let content = part(&written.bytes, "content.xml");
    assert_eq!(content.matches("<draw:connector ").count(), n);
    assert!(!content.contains("<draw:line "));
    (cost(&written), glue_list(&open_bytes(written.bytes).doc).len())
}

/// **Counted**: five thousand lines glued at once cost five times what a thousand do, and no more.
#[test]
fn thousands_of_lines_glued_at_once_cost_their_count_and_not_its_square() {
    let ((small, _), (large, glued)) = (glue_all(1_000), glue_all(5_000));
    assert_eq!(glued, 5_000, "every line reads back glued");
    let figures = |c: &Cost| [("attributes", c.attributes), ("steps", c.steps), ("compared", c.compared), ("order", c.order), ("edits", c.edits)];
    for ((name, few), (_, many)) in figures(&small).into_iter().zip(figures(&large)) {
        assert!(many <= few * 5 + few / 2, "{name}: {many} for five thousand lines and {few} for a thousand");
    }
}
