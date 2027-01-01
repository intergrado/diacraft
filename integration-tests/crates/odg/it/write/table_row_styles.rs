//! The automatic styles of the rows of a table whose height changes: a row takes a style of the file only when that differs in nothing but the height, a part with no
//! `office:automatic-styles` is given one, and a row on a common style keeps what that style says.

use diacraft_odg::{Limits, OriginalPackage, WriteOptions, read, write_with};

use crate::ext::carry::repack;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part};
use crate::write::table_copies::{frame, row_style, rows_on, save_heights};

/// The drawing saved with the heights of the rows of its table, in centimetres.
#[track_caller]
fn saved_at(o: &Open, heights: &[f64]) -> Vec<u8> {
    save_heights(o, heights.iter().map(|cm| cm / 2.54).collect(), 64 * 1024 * 1024).unwrap_or_else(|e| panic!("{e}")).bytes
}

/// The name of the style of each row that names one, in the order of the rows.
fn row_names(content: &str) -> Vec<String> {
    content.split("<table:table-row table:style-name=\"").skip(1).map(|rest| rest.split('"').next().unwrap().to_owned()).collect()
}

/// The automatic style `name`, from its start tag to its end tag.
#[track_caller]
fn style<'t>(content: &'t str, name: &str) -> &'t str {
    let (_, from) = content.split_once(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name} in {content}"));
    from.split_once("</style:style>").unwrap().0
}

/// The heights of the rows that a read of `bytes` finds stated, in centimetres.
fn stated(bytes: &[u8]) -> Vec<f64> {
    let (_, report) = read(bytes, &Limits::default()).unwrap();
    report.tables[0].grid.rows.stated.iter().map(|inches| (inches * 2540.0).round() / 1000.0).collect()
}

/// Asks that the drawing opened from `bytes` and saved with no edit gives the same bytes.
#[track_caller]
fn unedited(bytes: Vec<u8>) {
    let o = open_bytes(bytes);
    let saved = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).unwrap();
    assert!(saved.bytes == o.bytes, "a save with no edit writes other bytes");
}

#[test]
fn a_row_does_not_take_a_style_that_holds_something_else() {
    let picture = "<style:background-image xlink:href=\"Pictures/a.png\" xlink:type=\"simple\"/>";
    let styles = format!(
        "<style:style style:name=\"pic\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\">{picture}</style:table-row-properties></style:style>{}",
        row_style("plain", 2, "")
    );
    let o = open(&Drawing::a4().auto(&styles).page(&frame(1, &format!("{}{}", rows_on("pic", 1), rows_on("plain", 1)))));

    let saved = saved_at(&o, &[2.0, 1.0]);

    let content = part(&saved, "content.xml");
    let names = row_names(&content);
    assert!(style(&content, &names[0]).contains(picture), "the row that had the picture keeps it: {content}");
    assert!(!style(&content, &names[1]).contains(picture), "the other row takes none: {content}");
    assert_eq!(stated(&saved), [2.0, 1.0]);
    unedited(saved);
}

/// A table of one row with no style, in a part whose `office:automatic-styles` is written as `element`.
fn with_styles_element(element: &str) -> Open {
    let drawing = Drawing::a4().page(&frame(1, "<table:table-row><table:table-cell/></table:table-row>"));
    open_bytes(repack(&drawing.bytes(), "content.xml", |xml| xml.replace("<office:automatic-styles></office:automatic-styles>", element)))
}

/// Asks that a new height of the row puts its style inside one `office:automatic-styles`, where a read finds it.
#[track_caller]
fn the_row_takes_a_style_inside(element: &str) {
    let saved = saved_at(&with_styles_element(element), &[2.0]);

    let content = part(&saved, "content.xml");
    let inside = content.split_once("<office:automatic-styles>").and_then(|(_, rest)| rest.split_once("</office:automatic-styles>"));
    assert!(inside.is_some_and(|(inside, _)| inside.contains("style:family=\"table-row\"")), "{content}");
    assert_eq!(stated(&saved), [2.0]);
    unedited(saved);
}

#[test]
fn a_part_with_no_automatic_styles_is_given_them_for_a_row() {
    the_row_takes_a_style_inside("");
}

#[test]
fn a_part_with_empty_automatic_styles_takes_the_style_of_a_row() {
    the_row_takes_a_style_inside("<office:automatic-styles/>");
}

#[test]
fn a_row_on_a_common_style_keeps_what_that_style_says() {
    let tall = "<style:style style:name=\"Tall\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\" fo:background-color=\"#ffcc99\"/></style:style>";
    let o = open(&Drawing::a4().common(tall).page(&frame(1, &rows_on("Tall", 3))));

    let saved = saved_at(&o, &[2.0, 2.0, 3.0]);

    let content = part(&saved, "content.xml");
    let names = row_names(&content);
    for name in &names {
        assert!(style(&content, name).contains("style:parent-style-name=\"Tall\""), "{content}");
    }
    assert_eq!(names[0], names[1], "one style for one height");
    assert_ne!(names[1], names[2]);
    assert_eq!(stated(&saved), [2.0, 2.0, 3.0]);
    assert!(part(&saved, "styles.xml").contains(tall), "the common style is not changed");
    unedited(saved);
}

/// The words of the properties in a comment, a CDATA section, a processing instruction or an attribute's value are no element.
#[test]
fn the_properties_of_a_row_style_are_found_as_an_element() {
    let tag = "<style:table-row-properties style:row-height=\"1cm\"/>";
    let befores = [
        format!("<!-- {tag} -->"),
        format!("<![CDATA[{tag}]]>"),
        format!("<?x {tag} ?>"),
        "<x:note xmlns:x=\"urn:x\" x:said=\"table-row-properties\" style:row-height=\"1cm\"/>".to_owned(),
    ];
    let mut found = Vec::new();
    for before in &befores {
        let kept = row_style("a", 1, before);
        let o = open(&Drawing::a4().auto(&kept).page(&frame(1, &rows_on("a", 2))));

        let saved = saved_at(&o, &[2.0, 1.0]);

        let content = part(&saved, "content.xml");
        assert!(content.contains(&kept), "the style of the other row stays: {content}");
        let holds = style(&content, &row_names(&content)[0]).contains(before.as_str());
        found.push((stated(&saved), holds));
        unedited(saved);
    }
    assert_eq!(found, vec![(vec![2.0, 1.0], true); befores.len()], "the heights read, and whether the new style holds the words as they were");
}
