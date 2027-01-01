//! **Words changed in a cell of a table go into the file's own table**: the changed paragraph alone, the heights that go with the words, and the small picture of the
//! table taken out. Everything else of the table stays byte for byte.
//!
//! The window cannot change a cell's words yet, so a test changes them as the window will: the member's text, its mark and the group's stamps.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, HeldGroup, MemberMark, Page, RowKey, Shape, TableMark, Text, TextPart, looks_stamp, words_stamp};
use diacraft_engine::Session;
use serde_json::json;

use super::odg_table_join::set_text as type_in;
use crate::io::formats::odgfile::odg_file::save;
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, open_bytes_in, part_bytes, part_of, rect};

const LINKS: &str = "xlink:type=\"simple\" xlink:show=\"embed\" xlink:actuate=\"onLoad\"";
pub(super) const PREVIEW: &str = "Pictures/TablePreview1.svm";

/// The automatic styles of a table: columns of 3 cm, rows of 1 cm, a black line round each cell and no fill, and a bold run.
pub(super) const STYLES: &str = "<style:style style:name=\"col3\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"3cm\"/></style:style><style:style style:name=\"row1\" style:family=\"table-row\"><style:table-row-properties style:row-height=\"1cm\"/></style:style><style:style style:name=\"cell\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-left=\"0.1cm\" fo:padding-right=\"0.1cm\" fo:padding-top=\"0.05cm\" fo:padding-bottom=\"0.05cm\"/><style:paragraph-properties fo:border=\"1pt solid #000000\"/></style:style>";

pub(super) const TABLE: &str = "<table:table xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\">";

pub(super) const CM: f64 = 1.0 / 2.54;

pub(super) fn cell(content: &str) -> String {
    format!("<table:table-cell table:style-name=\"cell\">{content}</table:table-cell>")
}

pub(super) fn paragraph(words: &str) -> String {
    format!("<text:p>{words}</text:p>")
}

/// A table of two columns and two rows whose cells hold `cells`.
pub(super) fn table(cells: [&str; 4]) -> String {
    let row = |a: &str, b: &str| format!("<table:table-row table:style-name=\"row1\">{}{}</table:table-row>", cell(a), cell(b));
    let column = "<table:table-column table:style-name=\"col3\"/>";
    format!("{TABLE}{column}{column}{}{}</table:table>", row(cells[0], cells[1]), row(cells[2], cells[3]))
}

pub(super) fn plain_table() -> String {
    table([&paragraph("a1"), &paragraph("b1"), &paragraph("a2"), &paragraph("b2")])
}

pub(super) fn image() -> String {
    format!("<draw:image xlink:href=\"./{PREVIEW}\" {LINKS}/>")
}

/// The frame `name` of `element` at `y` cm, `height` cm high, with the picture that stands for it.
pub(super) fn frame(name: &str, y: f64, height: &str, element: &str) -> String {
    format!(
        "<draw:frame draw:style-name=\"gr1\" draw:layer=\"layout\" draw:name=\"{name}\" svg:width=\"6cm\" svg:height=\"{height}\" svg:x=\"2cm\" svg:y=\"{y}cm\">{element}{}</draw:frame>",
        image()
    )
}

pub(super) fn drawing(shapes: &str) -> Drawing {
    let mut drawing = Drawing::new().page(shapes).file(PREVIEW, b"VCLMTF-preview");
    drawing.auto.push_str(STYLES);
    drawing
}

pub(super) fn one_table(element: &str) -> Drawing {
    drawing(&frame("T", 9.0, "2cm", element))
}

/// The `ID` of the shape called `name`, on any page.
pub(super) fn id_anywhere(doc: &Document, name: &str) -> u32 {
    let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape));
    shapes.into_iter().find(|shape| shape.name_u.as_deref() == Some(name)).expect("the shape").id
}

/// Changes the group of the table `name` and stamps it again.
fn in_group(s: &mut Session, name: &str, change: impl FnOnce(&mut Shape)) {
    let table = id_anywhere(s.document().unwrap(), name);
    s.open_tables();
    s.edit("change a table", |doc| {
        let (n, at) =
            doc.pages.iter().enumerate().find_map(|(n, page)| Some((n, page.shapes.iter().position(|shape| shape.id == table)?))).expect("the table");
        let mut page = Page::clone(doc.pages.get(n).unwrap());
        let mut group = Shape::clone(page.shapes.get(at).unwrap());
        change(&mut group);
        restamp(&mut group);
        let _ = page.shapes.set(at, Arc::new(group));
        let _ = doc.pages.set(n, Arc::new(page));
        Ok(())
    })
    .unwrap();
}

fn restamp(group: &mut Shape) {
    let mut mark = TableMark::of(&group.ext.get().unwrap().odf).expect("a table");
    mark.looks = looks_stamp(group.children.iter().map(|member| &**member));
    mark.words = words_stamp(group.children.iter().map(|member| &**member));
    let odf = &mut group.ext.make_mut().odf;
    odf.held.retain(|held| held.group != HeldGroup::Table);
    odf.held.extend(mark.held());
}

/// The member of the cell at `at` (row, column) of the group.
fn member_of(group: &Shape, at: (u32, u32)) -> usize {
    group
        .children
        .iter()
        .position(|member| {
            let mark = member.ext.get().and_then(|data| MemberMark::of(&data.odf));
            matches!(mark, Some(MemberMark::Cell(cell)) if (cell.row, cell.column) == at)
        })
        .expect("the cell")
}

/// Changes one member of the group.
fn in_member(group: &mut Shape, at: usize, change: impl FnOnce(&mut Shape)) {
    let mut member = Shape::clone(group.children.get(at).unwrap());
    change(&mut member);
    let _ = group.children.set(at, Arc::new(member));
}

/// Changes the words of the cell at `at` of the table `name` and marks it.
fn retype(s: &mut Session, name: &str, at: (u32, u32), change: impl FnOnce(&mut Shape)) {
    in_group(s, name, |group| {
        let member = member_of(group, at);
        in_member(group, member, |member| {
            change(member);
            let Some(MemberMark::Cell(mut mark)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { panic!("a cell") };
            mark.old_height = Some(0.0);
            let odf = &mut member.ext.make_mut().odf;
            odf.held.retain(|held| held.group != HeldGroup::Table);
            odf.held.push(MemberMark::Cell(mark).held());
        });
    });
}

/// Puts `words` in place of `old` in the characters of the member's text.
fn replace_words(member: &mut Shape, old: &str, words: &str) {
    let text = Arc::make_mut(member.text.get_or_insert_with(Default::default));
    let mut done = false;
    for part in &mut text.parts {
        if let TextPart::Chars(chars) = part
            && chars.contains(old)
        {
            *part = TextPart::Chars(chars.replacen(old, words, 1).into());
            done = true;
            break;
        }
    }
    assert!(done, "no words {old} in {:?}", text.parts);
}

fn set_text(member: &mut Shape, parts: Vec<TextPart>) {
    let text: &mut Text = Arc::make_mut(member.text.get_or_insert_with(Default::default));
    text.parts = parts;
}

/// The words of every cell of the table `name`, in table order.
pub(super) fn words(s: &Session, name: &str) -> Vec<String> {
    let doc = s.document().unwrap();
    let table = id_anywhere(doc, name);
    let group = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape)).into_iter().find(|shape| shape.id == table).unwrap();
    let mut cells: Vec<((u32, u32), String)> = group
        .children
        .iter()
        .filter_map(|member| {
            let Some(MemberMark::Cell(mark)) = member.ext.get().and_then(|data| MemberMark::of(&data.odf)) else { return None };
            let text = member.text.as_deref().map_or_else(String::new, |text| {
                text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
            });
            Some(((mark.row, mark.column), text.trim_end_matches('\n').to_owned()))
        })
        .collect();
    cells.sort();
    cells.into_iter().map(|(_, text)| text).collect()
}

/// Saves, then saves again with no edit, which writes the same bytes. → the bytes.
#[track_caller]
pub(super) fn saved_twice(s: &mut Session, dir: &Dir, name: &str) -> Vec<u8> {
    save(s);
    let first = dir.read(name);
    save(s);
    assert_eq!(dir.read(name), first, "a save with no edit changed the file");
    first
}

pub(super) fn open_table(dir: &Dir, drawing: &Drawing) -> Session {
    diacraft_engine::measure::use_bundled_fonts();
    open_bytes_in(dir, "t.odg", &drawing.bytes())
}

#[test]
fn one_word_of_a_cell_is_written_and_nothing_else_of_the_table_changes() {
    let dir = Dir::new();
    let drawing = one_table(&plain_table());
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "apple"));
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let expected = drawing.content_xml().replace("<text:p>a1</text:p>", "<text:p>apple</text:p>").replace(&image(), "");
    assert_eq!(content_of(&bytes), expected);
    assert_eq!(part_bytes(&bytes, PREVIEW), None, "the picture of the table");
    assert!(!part_of(&bytes, "META-INF/manifest.xml").contains("TablePreview1"));
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), ["apple", "b1", "a2", "b2"]);

    // Undo gives the words back, and the save writes them into the file, and the picture that shows them.
    run(&mut s, "edit.undo", json!({}));
    let back = saved_twice(&mut s, &dir, "t.odg");
    assert_eq!(content_of(&back), drawing.content_xml());
    assert!(part_bytes(&back, PREVIEW).is_some());
}

#[test]
fn a_mark_a_field_and_a_link_of_the_same_paragraph_stay() {
    let dir = Dir::new();
    let kept = [
        "<text:bookmark text:name=\"b\"/>",
        "<text:a xlink:href=\"https://example.org/\" xlink:type=\"simple\">here</text:a>",
        "<text:page-number>1</text:page-number>",
    ];
    let first = format!("<text:p>{}see {} page {} now</text:p>", kept[0], kept[1], kept[2]);
    let drawing = one_table(&table([&first, &paragraph("b1"), &paragraph("a2"), &paragraph("b2")]));
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, " now", " then"));
    let content = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    for element in kept {
        assert!(content.contains(element), "{element} of {content}");
    }
    assert!(content.contains(" then</text:p>"), "{content}");
}

#[test]
fn a_bold_word_makes_a_text_style_and_changes_no_common_style() {
    let dir = Dir::new();
    let drawing = one_table(&table([&paragraph("one two"), &paragraph("b1"), &paragraph("a2"), &paragraph("b2")]));
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| {
        let style = CellAddr::in_row("Character", None, RowKey::Ix(1), "Style");
        Arc::make_mut(&mut member.sheet).set_cell(&style, Cell::number(1.0)).unwrap();
        set_text(member, vec![TextPart::Cp(0), TextPart::Chars("one ".into()), TextPart::Cp(1), TextPart::Chars("two".into())]);
    });
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert!(content.contains("one<text:s/><text:span text:style-name=\"T1\">two</text:span></text:p>"), "{content}");
    assert_eq!(content.matches("fo:font-weight=\"bold\"").count(), 1, "{content}");
    assert_eq!(part_of(&bytes, "styles.xml"), drawing.styles_xml(), "a common style changed");
}

#[test]
fn another_table_of_the_same_style_is_as_it_was() {
    let dir = Dir::new();
    let element = plain_table();
    let drawing = drawing(&format!("{}{}", frame("T", 9.0, "2cm", &element), frame("U", 15.0, "2cm", &element)));
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (1, 1), |member| replace_words(member, "b2", "plum"));
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert!(content.contains(&frame("U", 15.0, "2cm", &element)), "the other table: {content}");
    // The picture both tables name stays for the other one.
    assert!(part_bytes(&bytes, PREVIEW).is_some());
    assert!(content.contains("<text:p>plum</text:p>"));
}

#[test]
fn repeated_rows_and_cells_are_split_where_a_word_goes() {
    let dir = Dir::new();
    let repeated = format!(
        "{TABLE}<table:table-column table:style-name=\"col3\" table:number-columns-repeated=\"2\"/><table:table-row table:style-name=\"row1\" table:number-rows-repeated=\"2\"><table:table-cell table:style-name=\"cell\" table:number-columns-repeated=\"2\"><text:p>x</text:p></table:table-cell></table:table-row></table:table>"
    );
    let drawing = one_table(&repeated);
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (1, 1), |member| replace_words(member, "x", "y"));
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert_eq!(content.matches("<text:p>y</text:p>").count(), 1, "{content}");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), ["x", "x", "x", "y"]);
}

fn number(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap()
}

/// Gives the rows of the table `name` `heights` inches, the top of the table where it was.
fn rows_of_heights(s: &mut Session, name: &str, heights: [f64; 2]) {
    let total: f64 = heights.iter().sum();
    let doc = s.document().unwrap();
    let id = id_anywhere(doc, name);
    let group = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape)).find(|shape| shape.id == id).unwrap();
    let (x, y) = (number(group, "PinX") - number(group, "LocPinX"), number(group, "PinY") - number(group, "LocPinY"));
    let (width, was) = (number(group, "Width"), number(group, "Height"));
    run(s, "shape.resize", json!({ "id": id, "x": x, "y": y + was - total, "width": width, "height": total }));
    in_group(s, name, |group| place_rows(group, heights));
}

fn place_rows(group: &mut Shape, heights: [f64; 2]) {
    let total: f64 = heights.iter().sum();
    let set = |shape: &mut Shape, name: &str, value: f64| {
        Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(name), Cell::number(value)).unwrap();
    };
    for at in 0..group.children.len() {
        let mark = group.children.get(at).unwrap().ext.get().and_then(|data| MemberMark::of(&data.odf));
        let Some(MemberMark::Cell(mark)) = mark else { continue };
        let row = mark.row as usize;
        let above: f64 = heights.iter().take(row).sum();
        let height: f64 = heights.iter().skip(row).take(mark.rows_spanned as usize).sum();
        in_member(group, at, |member| {
            set(member, "Height", height);
            set(member, "LocPinY", height / 2.0);
            set(member, "PinY", total - above - height / 2.0);
        });
    }
}

#[test]
fn a_row_that_grew_writes_its_height_and_the_frames() {
    let dir = Dir::new();
    let drawing = one_table(&plain_table());
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "a\nb\nc"));
    rows_of_heights(&mut s, "T", [1.5 * CM, CM]);
    let content = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    assert!(content.contains("svg:height=\"2.5cm\""), "{content}");
    assert_eq!(content.matches("style:row-height=\"1.500cm\"").count(), 1, "{content}");
    // The other row keeps the style the two rows had.
    assert_eq!(content.matches("table:table-row table:style-name=\"row1\"").count(), 1, "{content}");
    assert!(content.contains("<style:style style:name=\"row1\""), "{content}");
    // Undo takes back the rows, the size and the words.
    for _ in 0..3 {
        run(&mut s, "edit.undo", json!({}));
    }
    let back = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    assert!(back.contains("<text:p>a1</text:p>") && back.contains("svg:height=\"2cm\""), "{back}");
}

#[test]
fn words_that_need_more_than_the_stated_height_write_every_row_as_it_is_drawn() {
    let dir = Dir::new();
    // Rows of 1 cm in a frame of 4 cm: they are drawn 2 cm high.
    let drawing = drawing(&frame("T", 9.0, "4cm", &plain_table()));
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "a\nb\nc"));
    let content = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    assert!(content.contains("svg:height=\"4cm\""), "{content}");
    assert_eq!(content.matches("style:row-height=\"2.000cm\"").count(), 1, "one style for both rows: {content}");
    assert_eq!(content.matches("table:table-row table:style-name=\"row1\"").count(), 0, "{content}");
    // Nothing names the style that the rows had.
    assert!(!content.contains("<style:style style:name=\"row1\""), "{content}");
}

#[test]
fn an_emptied_cell_keeps_no_paragraph_and_an_empty_one_takes_words() {
    let dir = Dir::new();
    let drawing = one_table(&table([&paragraph("a1"), &paragraph("b1"), "", &paragraph("b2")]));
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| set_text(member, vec![TextPart::Chars("".into())]));
    retype(&mut s, "T", (1, 0), |member| set_text(member, vec![TextPart::Chars("new".into())]));
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert!(content.contains(&format!("{}{}", cell(""), cell(&paragraph("b1")))), "{content}");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), ["", "b1", "new", "b2"]);
}

#[test]
fn a_flat_drawing_takes_the_words_too() {
    let dir = Dir::new();
    let element = plain_table();
    let flat = frame("T", 9.0, "2cm", &element).replace(&image(), "<draw:image><office:binary-data>VkNMTVRG</office:binary-data></draw:image>");
    let mut drawing = Drawing::new().page(&flat);
    drawing.auto.push_str(STYLES);
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = open_bytes_in(&dir, "t.fodg", &drawing.flat_bytes());
    retype(&mut s, "T", (1, 0), |member| replace_words(member, "a2", "pear"));
    let text = String::from_utf8(saved_twice(&mut s, &dir, "t.fodg")).unwrap();
    assert!(text.contains("<text:p>pear</text:p>"), "{text}");
    assert!(!text.contains("<draw:image"), "{text}");
}

#[test]
fn a_native_drawing_with_changed_words_saves_as_a_table_with_them() {
    let dir = Dir::new();
    let drawing = one_table(&plain_table());
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 1), |member| replace_words(member, "b1", "kiwi"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("t.diacraft") }));
    let mut native = Session::isolated();
    run(&mut native, "file.open", json!({ "path": dir.path("t.diacraft") }));
    run(&mut native, "file.save_as", json!({ "path": dir.path("out.odg") }));
    let bytes = dir.read("out.odg");
    let content = content_of(&bytes);
    assert_eq!((content.matches("<table:table ").count(), content.matches(">kiwi<").count()), (1, 1), "{content}");
    assert!(!content.contains("<draw:image"), "{content}");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), ["a1", "kiwi", "a2", "b2"]);
}

#[test]
fn a_vsdx_copy_with_changed_words_saves_as_a_table_with_them() {
    let dir = Dir::new();
    let drawing = one_table(&plain_table());
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (1, 1), |member| replace_words(member, "b2", "fig"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("t.vsdx") }));
    let mut other = Session::isolated();
    run(&mut other, "file.open", json!({ "path": dir.path("t.vsdx") }));
    run(&mut other, "file.save_as", json!({ "path": dir.path("out.odg") }));
    let bytes = dir.read("out.odg");
    let content = content_of(&bytes);
    assert_eq!((content.matches("<table:table ").count(), content.matches(">fig<").count()), (1, 1), "{content}");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), ["a1", "b1", "a2", "fig"]);
}

#[test]
fn a_table_on_a_master_page_takes_the_words_in_the_styles_part() {
    let dir = Dir::new();
    let plain = Drawing::new().page("");
    let element = frame("T", 9.0, "2cm", &plain_table());
    let styles = plain
        .styles_xml()
        .replace(
            "<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\"/>",
            &format!("<style:master-page style:name=\"Default\" style:page-layout-name=\"PM1\">{element}</style:master-page>"),
        )
        .replace("</style:page-layout></office:automatic-styles>", &format!("</style:page-layout>{STYLES}</office:automatic-styles>"));
    let bytes = crate::support::odg_build::package(
        "application/vnd.oasis.opendocument.graphics",
        vec![
            ("content.xml".to_owned(), plain.content_xml().into_bytes()),
            ("styles.xml".to_owned(), styles.clone().into_bytes()),
            ("meta.xml".to_owned(), plain.meta_xml().into_bytes()),
            (PREVIEW.to_owned(), b"VCLMTF-preview".to_vec()),
        ],
    );
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = open_bytes_in(&dir, "t.odg", &bytes);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "master"));
    let saved = saved_twice(&mut s, &dir, "t.odg");
    assert_eq!(part_of(&saved, "styles.xml"), styles.replace("<text:p>a1</text:p>", "<text:p>master</text:p>").replace(&image(), ""));
    assert_eq!(content_of(&saved), plain.content_xml());
}

#[test]
fn a_copy_of_a_table_with_changed_words_is_a_table_with_them() {
    let dir = Dir::new();
    let drawing = one_table(&plain_table());
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "lime"));
    save(&mut s);
    let table = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
    let content = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    assert_eq!((content.matches("<table:table ").count(), content.matches(">lime<").count()), (2, 2), "{content}");
}

/// The rows of the second column of the table `name` are `mm` high.
#[track_caller]
fn rows_are(s: &Session, name: &str, mm: [f64; 3]) {
    let doc = s.document().unwrap();
    let id = id_anywhere(doc, name);
    let group = doc.pages.iter().flat_map(|page| page.shapes.walk().map(|(shape, _)| shape)).find(|shape| shape.id == id).unwrap();
    let heights: Vec<f64> = (0..3).map(|row| number(group.children.get(member_of(group, (row, 1))).unwrap(), "Height") * 25.4).collect();
    assert!(heights.iter().zip(mm).all(|(shown, wanted)| (shown - wanted).abs() < 0.02), "rows of {heights:?} mm, not {mm:?}");
}

#[test]
fn a_merged_cell_from_the_first_row_writes_the_last_row_as_another_program_shows_it() {
    // Three rows of 1 cm, the first cell over the first two. Letters of 10 points need 3.94 mm a line, and the cell's paddings 2 mm.
    let styles = "<style:style style:name=\"col2\" style:family=\"table-column\"><style:table-column-properties style:column-width=\"2cm\"/></style:style><style:style style:name=\"ten\" style:family=\"table-cell\"><style:graphic-properties draw:fill=\"none\" fo:padding-top=\"0.1cm\" fo:padding-bottom=\"0.1cm\"/><style:paragraph-properties fo:border=\"1pt solid #000000\"/><style:text-properties fo:font-family=\"Liberation Sans\" fo:font-size=\"10pt\"/></style:style>";
    let ten = |words: &str| format!("<table:table-cell table:style-name=\"ten\"><text:p>{words}</text:p></table:table-cell>");
    let spanned = "<table:table-cell table:style-name=\"ten\" table:number-rows-spanned=\"2\"><text:p>a</text:p></table:table-cell>";
    let row = |cells: String| format!("<table:table-row table:style-name=\"row1\">{cells}</table:table-row>");
    let column = "<table:table-column table:style-name=\"col2\"/>";
    let element = format!(
        "{TABLE}{column}{column}{}{}{}</table:table>",
        row(format!("{spanned}{}", ten("b1"))),
        row(format!("<table:covered-table-cell/>{}", ten("b2"))),
        row(format!("{}{}", ten("c1"), ten("c2")))
    );
    // The words, the height written for the second row, the frame's height, the rows as typed and the rows as the file is opened again.
    for (words, written, frame_height, typed, opened) in [
        ("a\nb\nc\nd\ne\nf", Some("2.565cm"), 4.565, [10.0, 15.65, 10.0], [10.0, 25.65, 10.0]),
        ("a\nb\nc", Some("1.383cm"), 3.383, [10.0, 10.0, 10.0], [10.0, 13.83, 10.0]),
        ("a\nb", None, 3.0, [10.0, 10.0, 10.0], [10.0, 10.0, 10.0]),
    ] {
        let dir = Dir::new();
        let mut drawing = drawing(&frame("T", 9.0, "3cm", &element).replace("svg:width=\"6cm\"", "svg:width=\"4cm\""));
        drawing.auto.push_str(styles);
        let mut s = open_table(&dir, &drawing);
        type_in(&mut s, "T", (0, 0), words);
        rows_are(&s, "T", typed);
        let bytes = saved_twice(&mut s, &dir, "t.odg");
        let content = content_of(&bytes);
        let height =
            content.split("svg:height=\"").nth(1).and_then(|rest| rest.split_once("cm\"")).and_then(|(number, _)| number.parse::<f64>().ok());
        assert!(height.is_some_and(|height| (height - frame_height).abs() < 1e-6), "{words:?}: {height:?} is not {frame_height}: {content}");
        match written {
            Some(height) => assert_eq!(content.matches(&format!("style:row-height=\"{height}\"")).count(), 1, "{words:?}: {content}"),
            None => assert_eq!(content.matches("table:table-row table:style-name=\"row1\"").count(), 3, "{words:?}: {content}"),
        }
        rows_are(&open_bytes_in(&dir, "again.odg", &bytes), "T", opened);
    }
}

#[test]
fn words_that_a_covered_cell_holds_are_changed_in_the_covered_cell() {
    let dir = Dir::new();
    let merged = format!(
        "{TABLE}<table:table-column table:style-name=\"col3\"/><table:table-column table:style-name=\"col3\"/><table:table-row table:style-name=\"row1\"><table:table-cell table:style-name=\"cell\" table:number-rows-spanned=\"2\"><text:p>a</text:p></table:table-cell>{}</table:table-row><table:table-row table:style-name=\"row1\"><table:covered-table-cell><text:p>zz</text:p></table:covered-table-cell>{}</table:table-row></table:table>",
        cell(&paragraph("b1")),
        cell(&paragraph("b2"))
    );
    let mut s = open_table(&dir, &one_table(&merged));
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "zz", "qq"));
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert!(content.contains("<table:covered-table-cell><text:p>qq</text:p></table:covered-table-cell>"), "{content}");
    assert!(content.contains("table:number-rows-spanned=\"2\"><text:p>a</text:p></table:table-cell>"), "{content}");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T")[0], "a\nqq");
}

#[test]
fn a_row_style_that_says_no_height_gets_one() {
    let dir = Dir::new();
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let row = |style: &str, a: &str, b: &str| {
        format!("<table:table-row table:style-name=\"{style}\">{}{}</table:table-row>", cell(&paragraph(a)), cell(&paragraph(b)))
    };
    let element = format!("{TABLE}{column}{column}{}{}</table:table>", row("bare", "a1", "b1"), row("open", "a2", "b2"));
    let mut drawing = one_table(&element);
    drawing.auto.push_str(
        "<style:style style:name=\"bare\" style:family=\"table-row\"/><style:style style:name=\"open\" style:family=\"table-row\"></style:style>",
    );
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "a\nb\nc"));
    // Heights that no style of the file says: each of the two styles is made anew.
    rows_of_heights(&mut s, "T", [1.5 * CM, 1.2 * CM]);
    let content = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    for height in ["1.500cm", "1.200cm"] {
        let said = format!("style:family=\"table-row\"><style:table-row-properties style:row-height=\"{height}\"/></style:style>");
        assert_eq!(content.matches(&said).count(), 1, "{height}: {content}");
    }
}

#[test]
fn bold_on_a_whole_cell_is_written_though_its_words_are_the_same() {
    let dir = Dir::new();
    let drawing = one_table(&plain_table());
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 1), |member| {
        let style = CellAddr::in_row("Character", None, RowKey::Ix(0), "Style");
        Arc::make_mut(&mut member.sheet).set_cell(&style, Cell::number(1.0)).unwrap();
    });
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert_eq!(content.matches("fo:font-weight=\"bold\"").count(), 1, "{content}");
    assert_eq!(part_bytes(&bytes, PREVIEW), None, "the picture of the table");
}

#[test]
fn a_comment_of_the_files_own_takes_no_words_of_a_copy() {
    let dir = Dir::new();
    let element = plain_table().replacen("<table:table-row", "<!--diacraft paragraphs of cell 0--><table:table-row", 1);
    let drawing = one_table(&element);
    let mut s = open_table(&dir, &drawing);
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "a1", "lime"));
    save(&mut s);
    let table = id_anywhere(s.document().unwrap(), "T");
    run(&mut s, "shape.duplicate", json!({ "ids": [table] }));
    let content = content_of(&saved_twice(&mut s, &dir, "t.odg"));
    // The first cell of each table holds the word, the file's table and the copy alike.
    let first: Vec<&str> = content
        .split("<table:table ")
        .skip(1)
        .filter_map(|table| table.split_once("<table:table-cell")?.1.split("</table:table-cell>").next())
        .collect();
    assert_eq!(first.len(), 2, "{content}");
    assert!(first.iter().all(|cell| cell.contains(">lime<")), "{content}");
}

#[test]
fn a_covered_cell_repeated_under_two_merged_cells_is_split_where_a_word_goes() {
    let dir = Dir::new();
    let spanned =
        |words: &str| format!("<table:table-cell table:style-name=\"cell\" table:number-rows-spanned=\"2\">{}</table:table-cell>", paragraph(words));
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let element = format!(
        "{TABLE}{column}{column}<table:table-row table:style-name=\"row1\">{}{}</table:table-row><table:table-row table:style-name=\"row1\"><table:covered-table-cell table:number-columns-repeated=\"2\"><text:p>zz</text:p></table:covered-table-cell></table:table-row></table:table>",
        spanned("a"),
        spanned("b")
    );
    let mut s = open_table(&dir, &one_table(&element));
    retype(&mut s, "T", (0, 0), |member| replace_words(member, "zz", "qq"));
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    assert_eq!((content.matches("<text:p>qq</text:p>").count(), content.matches("<text:p>zz</text:p>").count()), (1, 1), "{content}");
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), ["a\nqq", "b\nzz"]);
}

/// Two tables with a rectangle between them: `T` of two columns whose rows after the first are `rows`, and `U` as [`plain_table`].
fn two_tables(rows: &str) -> Drawing {
    let column = "<table:table-column table:style-name=\"col3\"/>";
    let first = format!("<table:table-row table:style-name=\"row1\">{}{}</table:table-row>", cell(&paragraph("a1")), cell(&paragraph("b1")));
    let element = format!("{TABLE}{column}{column}{first}{rows}</table:table>");
    let between = rect("A", (10.0, 14.0, 4.0, 2.0), "between");
    drawing(&format!("{}{between}{}", frame("T", 9.0, "3cm", &element), frame("U", 18.0, "2cm", &plain_table())))
}

/// Types `text` into the cell at `at` of `T`, changes `U` with `change`, and saves: the drawing saves, and each table and the rectangle between them is in the file once.
#[track_caller]
fn saves_both(rows: &str, (at, text): ((u32, u32), &str), change: impl FnOnce(&mut Session, u32), cells: &[&str]) {
    let dir = Dir::new();
    let mut s = open_table(&dir, &two_tables(rows));
    type_in(&mut s, "T", at, text);
    let other = id_anywhere(s.document().unwrap(), "U");
    change(&mut s, other);
    let bytes = saved_twice(&mut s, &dir, "t.odg");
    let content = content_of(&bytes);
    for (words, times) in [("<draw:frame ", 2), ("<table:table ", 2), (">between<", 1), (&format!(">{text}<"), 1)] {
        assert_eq!(content.matches(words).count(), times, "{words} of {content}");
    }
    let again = open_bytes_in(&dir, "again.odg", &bytes);
    assert_eq!(words(&again, "T"), cells);
}

/// The last row of a table, standing for two rows of the words `a2` and `b2`.
fn repeated_last_row() -> String {
    format!(
        "<table:table-row table:style-name=\"row1\" table:number-rows-repeated=\"2\">{}{}</table:table-row>",
        cell(&paragraph("a2")),
        cell(&paragraph("b2"))
    )
}

fn narrower(s: &mut Session, id: u32) {
    run(s, "shape.size", json!({ "ids": [id], "width": 2.0 }));
}

#[test]
fn a_word_in_a_repeated_last_row_and_another_table_resized_save() {
    saves_both(&repeated_last_row(), ((2, 0), "pear"), narrower, &["a1", "b1", "a2", "b2", "pear", "b2"]);
}

#[test]
fn a_word_in_an_empty_last_row_and_another_table_resized_save() {
    saves_both("<table:table-row/>", ((1, 0), "new"), narrower, &["a1", "b1", "new", ""]);
}

#[test]
fn a_word_in_a_repeated_last_row_and_an_alt_text_on_another_table_save() {
    let titled = |s: &mut Session, id| {
        run(s, "shape.alt_text", json!({ "id": id, "title": "second" }));
    };
    saves_both(&repeated_last_row(), ((2, 0), "pear"), titled, &["a1", "b1", "a2", "b2", "pear", "b2"]);
}
