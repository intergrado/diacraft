//! A text that says "none" for a bullet or a face over one that something above it gives: a master's shape, a style sheet, or a style that the file's text
//! was read through. No attribute says a "none", so the text rides with its rows in DiaCraft's data; over nothing it carries none, as it did.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Master, Owner, Resolver, Row, RowKey, Section, Shape, ShapeList, ShapeRef, Sheet, SheetRef, TextPart, Value,
};
use diacraft_odg::{WriteOptions, write_with};

use crate::ext::carry::repack;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};
use crate::write::text::write_runs::{chars, chars_of, id_of, row_cell, set_parts, set_row, shape, the_shape};

/// The three cells of a run that name a face.
const FACES: [&str; 3] = ["Font", "AsianFont", "ComplexScriptFont"];

/// Text properties that name a face for the letters of each type of script.
const ARIAL: &str = r#"<style:text-properties fo:font-family="Arial" style:font-family-asian="Arial" style:font-family-complex="Arial"/>"#;

/// The automatic style of a shape whose parent is the common style `Above`.
const UNDER_ABOVE: &str =
    r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Above"><style:graphic-properties/></style:style>"#;

/// The shape `x` holding `inner`, on the automatic style `gr1`.
fn styled(inner: &str) -> String {
    shape("x", "1cm", inner).replacen("draw:name=\"x\"", "draw:name=\"x\" draw:style-name=\"gr1\"", 1)
}

/// Gives `cell` of the row `ix` of `section` the value `value`, in a row that is made where `sheet` has none.
fn put_cell(sheet: &mut Sheet, section: &str, ix: u32, cell: &str, value: &str) {
    let at = match sheet.sections.iter().position(|s| s.name.as_str() == section) {
        Some(at) => at,
        None => {
            sheet.sections.push(Arc::new(Section::new(section, None)));
            sheet.sections.len() - 1
        }
    };
    let section = Arc::make_mut(sheet.sections.get_mut(at).unwrap());
    let mut row = section.rows.iter().find(|row| row.ix == Some(ix)).map_or_else(|| Row { ix: Some(ix), ..Row::default() }, |row| Row::clone(row));
    row.cells.insert(CellName::new(cell), Cell::constant(Value::from_text(value)));
    match section.rows.iter().position(|row| row.ix == Some(ix)) {
        Some(at) => section.rows[at] = Arc::new(row),
        None => section.rows.push(Arc::new(row)),
    }
}

/// Says "none" for `cell` in the row `ix` of the shape's text, and leaves its other cells.
fn say_none(o: &mut Open, section: &str, ix: u32, cell: &str) {
    let id = id_of(&o.doc);
    put_cell(Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet), section, ix, cell, "0");
}

/// What the shape shows for `cell` on the row `ix` of its text: 0 where nothing gives it a value.
fn shown(o: &Open, section: &str, ix: u32, cell: &str) -> String {
    let page = o.doc.pages.get(0).unwrap();
    let place = page.shapes.iter().position(|s| s.id == id_of(&o.doc)).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), u32::try_from(place).unwrap()));
    let resolver = Resolver::new(&o.doc);
    let found = resolver.resolve_or_root(&at, &CellAddr::in_row(section, None, RowKey::Ix(ix), cell));
    let value = found.and_then(|found| found.value.cell).and_then(|cell| cell.value.clone());
    value.map_or_else(|| "0".to_owned(), |value| value.text().to_owned())
}

/// The row that the last characters of the shape's text are on.
fn last_row(o: &Open) -> u32 {
    the_shape(&o.doc).text.iter().flat_map(|t| t.parts.iter()).fold(0, |row, p| if let TextPart::Cp(ix) = p { *ix } else { row })
}

fn content(o: &Open) -> String {
    part(&o.bytes, "content.xml")
}

/// Whether DiaCraft's data in the drawing's file holds the shape's text or its rows.
fn carries(content: &str) -> bool {
    [" diacraft:text=\"", " diacraft:s-Character", " diacraft:s-Paragraph"].iter().any(|name| content.contains(name))
}

/// The drawing saved into its file, and the file read.
fn saved(o: &Open) -> Open {
    open_bytes(real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}")).bytes)
}

/// The drawing written with no file under it, and what was written read.
fn written_anew(o: &Open) -> Open {
    open_bytes(write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not written: {e}")).bytes)
}

/// `o` in each file it is written to: the one it was read from, a new one, and a new one made of what the first is read as. A save of the first again is no edit.
fn files_of(o: &Open) -> [(&'static str, Open); 3] {
    let into = saved(o);
    let again = real(&into.doc, &into.bytes, &into.index).unwrap_or_else(|e| panic!("not saved again: {e}"));
    assert!(!again.edited && again.bytes == into.bytes, "a second save is an edit: {}", content(&into));
    let anew = written_anew(&into);
    [("saved into the file", into), ("written anew", written_anew(o)), ("saved, opened and written anew", anew)]
}

/// Gives the first paragraph of `o`, which shows the bullet that something above its shape gives, none: each file it is written to shows none.
#[track_caller]
fn assert_no_bullet_stays(mut o: Open) {
    assert_eq!(shown(&o, "Paragraph", 0, "Bullet"), "1", "the bullet from above shows");
    assert!(!carries(&content(&o)), "the text does not ride before: {}", content(&o));
    say_none(&mut o, "Paragraph", 0, "Bullet");
    for (what, file) in files_of(&o) {
        assert_eq!(row_cell(the_shape(&file.doc), "Paragraph", 0, "Bullet"), Some(0.0), "{what}: {}", content(&file));
        assert_eq!(shown(&file, "Paragraph", 0, "Bullet"), "0", "{what}");
        assert_eq!(chars_of(the_shape(&file.doc)), "one", "{what}");
    }
}

/// The style sheet holds the bullet in DiaCraft's data, as a common style of an `.odg` has no attribute for one.
#[test]
fn no_bullet_over_a_style_sheet_that_gives_one_stays() {
    let common = r#"<style:style style:name="Above" style:family="graphic"/>"#;
    let mut o = open(&Drawing::a4().common(common).auto(UNDER_ABOVE).page(&styled("<text:p>one</text:p>")));
    let at = o.doc.styles.iter().position(|s| s.name_u.as_deref() == Some("Above")).unwrap();
    let style = Arc::make_mut(o.doc.styles.get_mut(at).unwrap());
    put_cell(Arc::make_mut(&mut style.sheet), "Paragraph", 0, "Bullet", "1");
    assert_no_bullet_stays(saved(&o));
}

#[test]
fn no_bullet_over_a_master_that_gives_one_stays() {
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>one</text:p>")));
    let mut above = Shape::new(71);
    put_cell(Arc::make_mut(&mut above.sheet), "Paragraph", 0, "Bullet", "1");
    let shapes = ShapeList::from_vec(vec![Arc::new(above)]);
    o.doc.masters.push(Arc::new(Master { id: 7, name: Some(Arc::from("Above")), shapes, ..Master::default() }));
    let id = id_of(&o.doc);
    shape_mut(&mut o.doc, 0, id).master = Some(7);
    assert_no_bullet_stays(saved(&o));
}

/// The face stands in each place that a run reads one from, and each of the three cells is told "none" by itself while the other two keep their face.
#[test]
fn no_font_over_a_style_that_names_one_stays() {
    let style = |name: &str, family: &str, parent: &str, inner: &str| {
        let parent = if parent.is_empty() { String::new() } else { format!(" style:parent-style-name=\"{parent}\"") };
        format!("<style:style style:name=\"{name}\" style:family=\"{family}\"{parent}>{inner}</style:style>")
    };
    let bold = r#"<style:text-properties fo:font-weight="bold"/>"#;
    let centred = r#"<style:paragraph-properties fo:text-align="center"/>"#;
    let paragraph = shape("x", "1cm", r#"<text:p text:style-name="P1">one</text:p>"#);
    let span = shape("x", "1cm", r#"<text:p>ab<text:span text:style-name="T1">one</text:span></text:p>"#);
    let cases = [
        ("the paragraph's style", String::new(), style("P1", "paragraph", "", ARIAL), paragraph.clone()),
        ("the parent of the paragraph's", style("Above", "paragraph", "", ARIAL), style("P1", "paragraph", "Above", centred), paragraph),
        ("the style of a span", String::new(), style("T1", "text", "", ARIAL), span.clone()),
        ("the parent of a span's", style("Above", "text", "", ARIAL), style("T1", "text", "Above", bold), span),
        ("the style sheet", style("Above", "graphic", "", ARIAL), UNDER_ABOVE.to_owned(), styled("<text:p>one</text:p>")),
    ];
    let mut lost = Vec::new();
    for (place, common, auto, body) in cases {
        for cell in FACES {
            let mut o = open(&Drawing::a4().common(&common).auto(&auto).page(&body));
            let row = last_row(&o);
            assert_eq!(FACES.map(|face| shown(&o, "Character", row, face)), ["Arial"; 3], "{place} gives the three faces");
            say_none(&mut o, "Character", row, cell);
            let wanted = FACES.map(|face| if face == cell { "0" } else { "Arial" });
            for (what, file) in files_of(&o) {
                let found = FACES.map(|face| shown(&file, "Character", last_row(&file), face));
                if found != wanted || !chars_of(the_shape(&file.doc)).ends_with("one") {
                    lost.push(format!("{cell} over {place}, {what}: {found:?}\n{}", content(&file)));
                }
            }
        }
    }
    assert!(lost.is_empty(), "{} lost\n{}", lost.len(), lost.join("\n"));
}

/// A paragraph with no letter names a style too, and no row of the text says what it gives: letters put into it with no face of their own show none, whichever style of the file names one.
#[test]
fn no_font_in_a_paragraph_that_was_empty_stays() {
    let above = format!(r#"<style:style style:name="Above" style:family="paragraph">{ARIAL}</style:style>"#);
    let own = format!(r#"<style:style style:name="P1" style:family="paragraph">{ARIAL}</style:style>"#);
    let under = r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Above"/>"#.to_owned();
    let body = shape("x", "1cm", r#"<text:p/><text:p text:style-name="P1"/>"#);
    for (place, common, auto) in [("the paragraph's style", String::new(), own), ("its parent", above, under)] {
        let mut o = open(&Drawing::a4().common(&common).auto(&auto).page(&body));
        set_parts(&mut o, vec![TextPart::Pp(0), chars("\n"), TextPart::Cp(0), chars("one")]);
        for cell in FACES {
            say_none(&mut o, "Character", 0, cell);
        }
        for (what, file) in files_of(&o) {
            let found = FACES.map(|face| shown(&file, "Character", last_row(&file), face));
            assert_eq!(found, ["0"; 3], "{place}, {what}: {}", content(&file));
            assert_eq!(chars_of(the_shape(&file.doc)), "\none", "{place}, {what}");
        }
    }
}

/// Rows as the text commands make them hold a 0 for a face and a bullet that nothing gives: the file is the one that the same rows without them make, byte for byte.
#[test]
fn a_formatted_text_over_nothing_carries_no_data() {
    let formatted = |nones: bool| {
        let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>abcd</text:p><text:p>ef</text:p>")));
        set_parts(&mut o, vec![TextPart::Cp(0), TextPart::Pp(0), chars("ab"), TextPart::Cp(1), chars("cd\n"), TextPart::Pp(1), chars("ef")]);
        set_row(&mut o, "Character", 0, &[("Size", 0.125)]);
        set_row(&mut o, "Character", 1, &[("Size", 0.125), ("Style", 1.0)]);
        set_row(&mut o, "Paragraph", 0, &[("HorzAlign", 1.0), ("SpLine", -1.0)]);
        set_row(&mut o, "Paragraph", 1, &[("HorzAlign", 2.0), ("SpLine", -1.0)]);
        for ix in (0..2).filter(|_| nones) {
            FACES.iter().for_each(|face| say_none(&mut o, "Character", ix, face));
            say_none(&mut o, "Paragraph", ix, "Bullet");
        }
        content(&saved(&o))
    };
    let (plain, with_nones) = (formatted(false), formatted(true));
    assert!(!carries(&with_nones), "{with_nones}");
    assert_eq!(with_nones, plain);
    // Written anew, a text whose one row says no more than that it has no face is the text of no row.
    let mut o = open(&Drawing::a4().page(&shape("x", "1cm", "<text:p>abcd</text:p>")));
    let plain = content(&written_anew(&o));
    FACES.iter().for_each(|face| say_none(&mut o, "Character", 0, face));
    let with_nones = content(&written_anew(&o));
    assert!(!carries(&with_nones), "{with_nones}");
    assert_eq!(with_nones, plain);
}

/// The style of the run is given another face by a program that keeps DiaCraft's data: the text has that face when it is opened, and the "none" of the data is left.
#[test]
fn another_programs_font_wins() {
    let auto = r#"<style:style style:name="T1" style:family="text" style:parent-style-name="Above"><style:text-properties fo:font-family="Arial"/></style:style>"#;
    let common = r#"<style:style style:name="Above" style:family="text"><style:text-properties fo:font-family="Arial"/></style:style>"#;
    let body = shape("x", "1cm", r#"<text:p><text:span text:style-name="T1">one</text:span></text:p>"#);
    let mut o = open(&Drawing::a4().common(common).auto(auto).page(&body));
    let row = last_row(&o);
    say_none(&mut o, "Character", row, "Font");
    let file = saved(&o);
    assert_eq!(shown(&file, "Character", last_row(&file), "Font"), "0", "{}", content(&file));
    let span = "<style:style style:name=\"Other\" style:family=\"text\"><style:text-properties fo:font-family=\"Verdana\"/></style:style>";
    let edited = open_bytes(repack(&file.bytes, "content.xml", |xml| {
        let xml = xml.replacen("</office:automatic-styles>", &format!("{span}</office:automatic-styles>"), 1);
        let from = xml.find("<text:p").expect("the paragraph");
        let to = from + xml[from..].find("</draw:custom-shape>").expect("the end of the shape");
        let geometry = xml[from..to].find("<draw:enhanced-geometry").map_or("", |at| &xml[from + at..to]);
        format!("{}<text:p><text:span text:style-name=\"Other\">one</text:span></text:p>{geometry}{}", &xml[..from], &xml[to..])
    }));
    assert_eq!(chars_of(the_shape(&edited.doc)), "one");
    assert_eq!(shown(&edited, "Character", last_row(&edited), "Font"), "Verdana", "{}", content(&edited));
}

/// On a page of texts whose rows say "none" where nothing above says more, a save takes no more than a look at each sheet above for each of the four cells: here they are the root, and the style
/// that a shape with none has.
#[test]
fn a_page_of_formatted_texts_over_nothing_costs_one_look_for_each_cell() {
    const SHAPES: usize = 5_000;
    const LOOKS: u64 = 4 * 3;
    let steps = |character: [&str; 3], paragraph: &str| {
        let shapes: String = (0..SHAPES).map(|k| shape(&format!("s{k}"), "1cm", "<text:p>one</text:p>")).collect();
        let mut o = open(&Drawing::a4().page(&shapes));
        let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
        for at in 0..SHAPES {
            let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet);
            character.iter().for_each(|cell| put_cell(sheet, "Character", 0, cell, "0"));
            put_cell(sheet, "Paragraph", 0, paragraph, "0");
        }
        let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
        assert!(!carries(&part(&written.bytes, "content.xml")));
        written.work.cells_compared
    };
    let (nones, others) = (steps(FACES, "Bullet"), steps(["Strikethru", "Overline", "Pos"], "Flags"));
    println!("COST {SHAPES} texts: {nones} steps with a none in each of four cells, {others} with another 0");
    assert!(nones <= others + LOOKS * SHAPES as u64, "{nones} steps against {others}");
}
