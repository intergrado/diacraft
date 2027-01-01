//! A save of a fill of marks: the file's keys as they were while the fill pattern is the one they give, and
//! else the keys of the pattern.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, SheetRef};
use diacraft_engine::draw::DrawioSave;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{key_of, letter, one_page, rect, reopen, save, style_of};
use crate::{blank_session, run};

/// The keys of a fill of marks, in the order a save writes them.
const KEYS: [&str; 4] = ["fillStyle", "hachureGap", "hachureAngle", "fillWeight"];

/// The first fifteen rows: the keys of a box, and the pattern they open as.
const ROWS: [(&str, f64); 17] = [
    ("fillStyle=hatch", 2.0),
    ("fillStyle=hatch;strokeWidth=3", 2.0),
    ("fillStyle=hatch;hachureAngle=45;hachureGap=8", 5.0),
    ("fillStyle=hatch;hachureAngle=0", 19.0),
    ("fillStyle=hatch;hachureAngle=90;hachureGap=10", 7.0),
    ("fillStyle=hatch;hachureAngle=60;hachureGap=6", 5.0),
    ("fillStyle=hatch;hachureAngle=170;hachureGap=8", 6.0),
    ("fillStyle=hatch;hachureGap=3", 22.0),
    ("fillStyle=hatch;fillWeight=3", 16.0),
    ("fillStyle=dashed", 2.0),
    ("fillStyle=zigzag", 2.0),
    ("fillStyle=zigzag-line", 2.0),
    ("fillStyle=cross-hatch", 4.0),
    ("fillStyle=cross-hatch;hachureAngle=0;hachureGap=10", 3.0),
    ("fillStyle=dots", 11.0),
    ("fillStyle=dots;fillWeight=3;hachureGap=6", 11.0),
    ("fillStyle=dots;fillWeight=4;hachureGap=5", 9.0),
];

/// The table: the keys a save writes for a pattern that no row gives, in the table's own order. [`kept_of`] puts them in the order of a save.
const TABLE: [(u8, &str); 23] = [
    (2, "fillStyle=hatch;hachureAngle=-45;hachureGap=6;fillWeight=1"),
    (3, "fillStyle=cross-hatch;hachureAngle=0;hachureGap=8;fillWeight=1"),
    (4, "fillStyle=cross-hatch;hachureAngle=-45;hachureGap=6;fillWeight=1"),
    (5, "fillStyle=hatch;hachureAngle=45;hachureGap=6;fillWeight=1"),
    (6, "fillStyle=hatch;hachureAngle=0;hachureGap=8;fillWeight=1"),
    (7, "fillStyle=hatch;hachureAngle=90;hachureGap=8;fillWeight=1"),
    (8, "fillStyle=dots;hachureGap=4;fillWeight=4"),
    (9, "fillStyle=dots;hachureGap=4;fillWeight=3.2"),
    (10, "fillStyle=dots;hachureGap=4;fillWeight=2.7"),
    (11, "fillStyle=dots;hachureGap=4;fillWeight=2"),
    (12, "fillStyle=dots;hachureGap=4;fillWeight=1.4"),
    (13, "fillStyle=hatch;hachureAngle=0;hachureGap=4;fillWeight=2"),
    (14, "fillStyle=hatch;hachureAngle=90;hachureGap=4;fillWeight=2"),
    (15, "fillStyle=hatch;hachureAngle=45;hachureGap=3;fillWeight=1.5"),
    (16, "fillStyle=hatch;hachureAngle=-45;hachureGap=3;fillWeight=1.5"),
    (17, "fillStyle=dots;hachureGap=4;fillWeight=3.2"),
    (18, "fillStyle=dots;hachureGap=4;fillWeight=3.5"),
    (19, "fillStyle=hatch;hachureAngle=0;hachureGap=4;fillWeight=0.5"),
    (20, "fillStyle=hatch;hachureAngle=90;hachureGap=4;fillWeight=0.5"),
    (21, "fillStyle=hatch;hachureAngle=45;hachureGap=3;fillWeight=0.5"),
    (22, "fillStyle=hatch;hachureAngle=-45;hachureGap=3;fillWeight=0.5"),
    (23, "fillStyle=cross-hatch;hachureAngle=0;hachureGap=4;fillWeight=0.5"),
    (24, "fillStyle=dots;hachureGap=4;fillWeight=3.2"),
];

/// A file with one box of the style `style`.
fn file(style: &str) -> String {
    format!(
        "<mxfile><diagram id=\"p\" name=\"P\"><mxGraphModel pageWidth=\"850\" pageHeight=\"1100\"><root><mxCell id=\"0\"/><mxCell id=\"1\" parent=\"0\"/><mxCell id=\"2\" style=\"{style}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"40\" y=\"40\" width=\"200\" height=\"100\" as=\"geometry\"/></mxCell></root></mxGraphModel></diagram></mxfile>"
    )
}

/// The number of the shape `id`'s cell `name` on the first page.
fn number(doc: &Document, id: u32, name: &str) -> f64 {
    let res = Resolver::new(doc);
    let page = doc.first_foreground_page().expect("a page").id;
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).expect("the cell");
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0)
}

/// The keys of a fill of marks of the cell `id`, in the order the style has them, joined by `;`.
fn marks_of(xml: &str, id: &str) -> String {
    let style = style_of(xml, id);
    let pairs = style.split(';').filter(|piece| piece.split_once('=').is_some_and(|(key, _)| KEYS.contains(&key)));
    pairs.collect::<Vec<_>>().join(";")
}

/// The keys of `input` that are keys of a fill of marks, in the order a save writes them.
fn kept_of(input: &str) -> String {
    let pairs = KEYS.iter().filter_map(|key| input.split(';').find(|piece| piece.split_once('=').is_some_and(|(k, _)| k == *key)));
    pairs.collect::<Vec<_>>().join(";")
}

fn counted(saved: &DrawioSave) -> u64 {
    saved.written.notes.iter().find(|note| note.class == "drawio_write_fill_pattern").map_or(0, |note| note.count)
}

fn open(input: &str) -> diacraft_engine::Session {
    let mut session = blank_session();
    let built = reopen(&file(&format!("fillColor=#336699;{input}")));
    session
        .edit("build", |doc| {
            *doc = built;
            Ok(())
        })
        .expect("the drawing is built");
    session
}

/// Sets the cell `cell` of the box.
fn set(session: &mut diacraft_engine::Session, cell: &str, formula: &str) {
    let page = session.document().expect("a drawing").first_foreground_page().expect("a page").id;
    run(session, "sheet.set_cell", json!({"id": 1, "page": page, "cell": cell, "formula": formula}));
}

#[test]
fn a_fill_of_marks_that_nobody_changed_is_saved_with_the_keys_of_the_file() {
    for (input, pattern) in ROWS {
        let session = open(input);
        let (xml, saved) = save(session.document().expect("a drawing"));
        assert_eq!(key_of(&xml, "s1", "fillColor").as_deref(), Some("#336699"), "{input}: {xml}");
        assert_eq!(marks_of(&xml, "s1"), kept_of(input), "{input}: {xml}");
        assert_eq!(key_of(&xml, "s1", "sketch"), None, "{input}");
        assert_eq!(counted(&saved), 0, "{input}");
        let back = reopen(&xml);
        assert_eq!(number(&back, 1, "FillPattern"), pattern, "{input}: {xml}");
        assert_eq!(number(&back, 1, "FillBkgndTrans"), 1.0, "{input}");
    }
}

#[test]
fn a_fill_of_marks_whose_color_changed_keeps_the_keys_of_the_file() {
    for (input, _) in ROWS {
        let mut session = open(input);
        set(&mut session, "FillForegnd", "RGB(255,0,0)");
        let (xml, _) = save(session.document().expect("a drawing"));
        assert_eq!(key_of(&xml, "s1", "fillColor").as_deref(), Some("#FF0000"), "{input}: {xml}");
        assert_eq!(marks_of(&xml, "s1"), kept_of(input), "{input}: {xml}");
    }
}

/// draw.io takes the gap of the marks from the line's width also where no line is drawn, so a save keeps the width there.
#[test]
fn a_fill_of_marks_with_no_line_keeps_the_width_that_its_gap_goes_by() {
    let session = open("strokeColor=none;strokeWidth=16;fillStyle=hatch");
    let (xml, _) = save(session.document().expect("a drawing"));
    assert_eq!(key_of(&xml, "s1", "strokeColor").as_deref(), Some("none"), "{xml}");
    assert_eq!(key_of(&xml, "s1", "strokeWidth").as_deref(), Some("16"), "{xml}");
    assert_eq!(number(&reopen(&xml), 1, "FillPattern"), 16.0, "{xml}");
}

#[test]
fn a_changed_pattern_is_saved_with_the_keys_of_the_new_one() {
    let mut session = open("fillStyle=hatch");
    set(&mut session, "FillPattern", "7");
    let (xml, saved) = save(session.document().expect("a drawing"));
    assert_eq!(marks_of(&xml, "s1"), kept_of("fillStyle=hatch;hachureAngle=90;hachureGap=8;fillWeight=1"), "{xml}");
    assert_eq!(counted(&saved), 0);
    assert_eq!(number(&reopen(&xml), 1, "FillPattern"), 7.0);
}

/// A drawing of DiaCraft's own with one box of the pattern `pattern` and the ground's transparency `ground`.
fn drawn(pattern: u8, ground: &str) -> Document {
    let shape = rect(1, 4.0, 5.0, 2.0, 1.0).cell("FillForegnd", "#336699").cell("FillPattern", &pattern.to_string()).cell("FillBkgndTrans", ground);
    one_page(letter().shape(shape))
}

#[test]
fn every_pattern_from_2_to_24_is_saved_with_the_keys_of_the_table_and_read_back() {
    for (pattern, keys) in TABLE {
        let keys = kept_of(keys);
        let (xml, saved) = save(&drawn(pattern, "1"));
        let style = style_of(&xml, "s1");
        assert!(style.contains(&format!("fillColor=#336699;{keys};")), "{pattern}: {style}");
        assert_eq!(counted(&saved), 0, "{pattern}: nothing is lost where the ground is empty");
        let read_back = if matches!(pattern, 17 | 18 | 24) { 9 } else { pattern };
        assert_eq!(number(&reopen(&xml), 1, "FillPattern"), f64::from(read_back), "{pattern}: {style}");

        let (xml, saved) = save(&drawn(pattern, "0"));
        assert!(style_of(&xml, "s1").contains(&format!("fillColor=#336699;{keys};")), "{pattern}: {xml}");
        assert_eq!(counted(&saved), 1, "{pattern}: the color of the ground is lost");
    }
}

#[test]
fn a_pattern_with_no_keys_is_saved_solid_and_counted() {
    let (xml, saved) = save(&drawn(30, "1"));
    assert_eq!(marks_of(&xml, "s1"), "", "{xml}");
    assert_eq!(key_of(&xml, "s1", "fillColor").as_deref(), Some("#336699"));
    assert_eq!(counted(&saved), 1);
}

#[test]
fn a_row_that_anyone_wrote_puts_no_key_of_its_own_into_the_file() {
    let mut session = open("fillStyle=hatch");
    set(&mut session, "User.drawio_fill_style", "\"fillStyle=x;shape=image;hachureGap=1\"");
    let (xml, _) = save(session.document().expect("a drawing"));
    let style = style_of(&xml, "s1");
    assert!(!style.contains("shape=image") && !style.contains("fillStyle=x"), "{style}");
    assert_eq!(marks_of(&xml, "s1"), kept_of("fillStyle=hatch;hachureAngle=-45;hachureGap=6;fillWeight=1"), "{style}");
}
