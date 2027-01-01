//! A text that rides in DiaCraft's data with the rows its markers name (`docs/diacraft-format.md` 7.3): what is written of it, what stays of the file's own markup
//! beside it, and a file whose rows ride without it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, FormulaSlot, Row, Section, Text, TextPart, Value};
use diacraft_odg::{Limits, WriteError, WriteOptions, Written, text_rides, write_with};

use crate::ext::carry::repack;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, drawing_of, open, open_bytes, part, real, shape_mut};
use crate::write::text::write_runs::{chars, chars_of, id_of, row_cell, set_parts, set_row, shape, show, the_shape};

const STYLES: &str = r#"<style:style style:name="T1" style:family="text"><style:text-properties fo:font-weight="bold"/></style:style>"#;

fn drawing(inner: &str) -> Open {
    open(&Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner)))
}

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

fn blue_by_formula() -> Cell {
    Cell::with_formula("RGB(0,0,255)", Some(Value::from_text("#0000ff")))
}

/// Gives the shape the `Character` rows `rows`, numbered from 0.
fn set_rows(o: &mut Open, rows: Vec<Vec<(&str, Cell)>>) {
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    sheet.sections.retain(|s| s.name.as_str() != "Character");
    let mut section = Section::new("Character", None);
    for (ix, cells) in (0u32..).zip(rows) {
        let cells = cells.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect();
        section.rows.push(Arc::new(Row { ix: Some(ix), cells, ..Row::default() }));
    }
    sheet.sections.push(Arc::new(section));
}

/// The formula of the colour of the row `ix`.
fn colour_formula(o: &Open, ix: u32) -> Option<String> {
    let section = the_shape(&o.doc).sheet.sections.iter().find(|s| s.name.as_str() == "Character")?;
    let cell = section.rows.iter().find(|r| r.ix == Some(ix))?.cells.get("Color")?;
    if let FormulaSlot::Local(_) = cell.formula { cell.formula.text().map(str::to_owned) } else { None }
}

fn saved(o: &Open) -> Open {
    open_bytes(real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}")).bytes)
}

fn content(o: &Open) -> String {
    part(&o.bytes, "content.xml")
}

/// The attribute that carries the text, with its value.
fn carried(content: &str) -> Option<&str> {
    let rest = &content[content.find(" diacraft:text=\"")?..];
    let value = rest.find('"')? + 1;
    Some(&rest[..value + rest[value..].find('"')? + 1])
}

/// A file of an older DiaCraft carries the rows and not the text. Its markers are the ones the spans give, and its rows go over theirs by number.
#[test]
fn a_file_whose_rows_ride_without_their_text_is_read_by_its_spans() {
    let mut o = drawing(r#"<text:p>ab<text:span text:style-name="T1">cd</text:span></text:p>"#);
    set_rows(&mut o, vec![vec![("Color", blue_by_formula())], vec![("Color", blue_by_formula()), ("Style", number(1.0))]]);
    let new = saved(&o);
    let attribute = carried(&content(&new)).expect("the text rides with its rows").to_owned();
    let old = open_bytes(repack(&new.bytes, "content.xml", |xml| xml.replace(&attribute, "")));
    for file in [&new, &old] {
        assert_eq!(show(the_shape(&file.doc)).replace("<pp0>", "").trim_start_matches("<cp0>"), "ab<cp1>cd", "{}", content(file));
        assert_eq!([colour_formula(file, 0), colour_formula(file, 1)], [Some("RGB(0,0,255)".to_owned()), Some("RGB(0,0,255)".to_owned())]);
        assert_eq!(row_cell(the_shape(&file.doc), "Character", 1, "Style"), Some(1.0));
    }
    // A letter typed in the older file: the save carries the text from then on, and both looks stand.
    let mut o = old;
    set_parts(&mut o, vec![chars("abX"), TextPart::Cp(1), chars("cd")]);
    let again = saved(&o);
    assert!(carried(&content(&again)).is_some(), "{}", content(&again));
    assert_eq!(chars_of(the_shape(&again.doc)), "abXcd");
    assert_eq!(colour_formula(&again, 1).as_deref(), Some("RGB(0,0,255)"));
}

/// Characters put on another row that looks the same are no edit of a paragraph; the row they are on comes back, so that a formula of the one is not taken for the other's.
#[test]
fn a_run_put_on_a_row_of_the_same_look_is_saved() {
    let mut o = drawing("<text:p>abcd</text:p>");
    set_rows(&mut o, vec![vec![("Color", blue_by_formula())], vec![("Color", Cell::constant(Value::from_text("#0000ff")))]]);
    let mut o = saved(&o);
    assert_eq!(colour_formula(&o, 0).as_deref(), Some("RGB(0,0,255)"));
    set_parts(&mut o, vec![chars("ab"), TextPart::Cp(1), chars("cd")]);
    let back = saved(&o);
    assert!(show(the_shape(&back.doc)).ends_with("ab<cp1>cd"), "{}", show(the_shape(&back.doc)));
    assert_eq!([colour_formula(&back, 0).is_some(), colour_formula(&back, 1).is_some()], [true, false], "{}", content(&back));
}

/// A long text of one look is said by its paragraph: its rows ride and it does not, and it comes back whole with the formula of its row.
#[test]
fn a_long_text_of_one_look_rides_as_its_rows_alone() {
    let mut o = drawing("<text:p>abcd</text:p>");
    set_rows(&mut o, vec![vec![("Color", blue_by_formula())]]);
    let long = "word ".repeat(30_000);
    set_parts(&mut o, vec![TextPart::Cp(0), chars(long.trim_end())]);
    let back = saved(&o);
    assert!(carried(&content(&back)).is_none());
    assert_eq!(chars_of(the_shape(&back.doc)), long.trim_end());
    assert_eq!(colour_formula(&back, 0).as_deref(), Some("RGB(0,0,255)"));
}

/// The colours of the characters of the shape's text, each with how many characters in a row have it.
fn colours(o: &Open) -> Vec<(String, usize)> {
    let shape = the_shape(&o.doc);
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Character");
    let mut row = 0;
    let mut out: Vec<(String, usize)> = Vec::new();
    for part in shape.text.iter().flat_map(|t| t.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) => {
                let cell = section.and_then(|s| s.rows.iter().find(|r| r.ix == Some(row))?.cells.get("Color")?.value.as_ref());
                let colour = cell.map_or("0", |v| v.text()).to_ascii_lowercase();
                let colour = if colour == "#000000" { "0".to_owned() } else { colour };
                match out.last_mut() {
                    Some(last) if last.0 == colour => last.1 += c.chars().count(),
                    _ => out.push((colour, c.chars().count())),
                }
            }
            _ => {}
        }
    }
    out
}

/// How many times the save said that a shape's text is longer than DiaCraft's data holds.
fn said_long(written: &Written) -> usize {
    written.notes.iter().filter(|note| note.class() == "long_text").count()
}

fn written_anew(o: &Open) -> Written {
    write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"))
}

/// A text of more than one look that is past what an attribute holds is saved into its file, and written anew, with each look on its characters: neither it nor its rows ride, the formula is its
/// value, and each save says so once for the shape.
#[test]
fn a_text_past_what_an_attribute_holds_is_saved_with_each_look_on_its_characters() {
    let mut o = drawing("<text:p>abcd</text:p>");
    set_rows(&mut o, vec![vec![], vec![("Color", blue_by_formula())]]);
    set_parts(&mut o, vec![TextPart::Cp(1), chars("ten letter"), TextPart::Cp(0), chars(&"s".repeat(600_000))]);
    let wanted = vec![("#0000ff".to_owned(), 10), ("0".to_owned(), 600_000)];
    assert_eq!(colours(&o), wanted);
    let into = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{e}"));
    for (what, made) in [("saved", into), ("written anew", written_anew(&o))] {
        assert_eq!(said_long(&made), 1, "{what}: {:?}", made.notes);
        let back = open_bytes(made.bytes);
        assert_eq!(colours(&back), wanted, "{what}");
        assert!(carried(&content(&back)).is_none() && !content(&back).contains("diacraft:s-Character"), "{what}");
    }
}

/// The text of the test below, its second look `n` letters long.
fn two_looks(n: usize) -> Vec<TextPart> {
    vec![TextPart::Cp(1), chars("ten letter"), TextPart::Cp(0), chars(&"s".repeat(n))]
}

/// A drawing written anew carries a text up to the last byte an attribute holds, and one letter more leaves its looks to the markup.
#[test]
fn a_drawing_written_anew_carries_a_text_up_to_what_an_attribute_holds() {
    let rides = |n| text_rides(&Text { parts: two_looks(n), ..Text::default() });
    let (mut most, mut past) = (500_000, 600_000);
    assert!(rides(most) && !rides(past));
    while past - most > 1 {
        let middle = (most + past) / 2;
        if rides(middle) {
            most = middle;
        } else {
            past = middle;
        }
    }
    for (n, carries) in [(most, true), (past, false)] {
        let mut o = drawing("<text:p>abcd</text:p>");
        set_rows(&mut o, vec![vec![], vec![("Color", blue_by_formula())]]);
        set_parts(&mut o, two_looks(n));
        let made = written_anew(&o);
        assert_eq!(said_long(&made), usize::from(!carries), "{n}: {:?}", made.notes);
        let back = open_bytes(made.bytes);
        assert_eq!(carried(&content(&back)).is_some(), carries, "{n}");
        assert_eq!((0..2).any(|row| colour_formula(&back, row).is_some()), carries, "{n}");
        assert_eq!(colours(&back), vec![("#0000ff".to_owned(), 10), ("0".to_owned(), n)], "{n}");
    }
}

/// A long text of one look past what an attribute holds is written anew as its rows alone, as a save into a file writes it: the formula rides, so there is nothing to say.
#[test]
fn a_long_text_of_one_look_written_anew_rides_as_its_rows_alone() {
    let mut o = drawing("<text:p>abcd</text:p>");
    set_rows(&mut o, vec![vec![("Color", blue_by_formula())]]);
    let long = "word ".repeat(120_000);
    set_parts(&mut o, vec![TextPart::Cp(0), chars(long.trim_end())]);
    let made = written_anew(&o);
    assert_eq!(said_long(&made), 0, "{:?}", made.notes);
    let back = open_bytes(made.bytes);
    assert!(carried(&content(&back)).is_none());
    assert_eq!(chars_of(the_shape(&back.doc)), long.trim_end());
    assert_eq!(colour_formula(&back, 0).as_deref(), Some("RGB(0,0,255)"));
}

/// A field with no element in the file is its shown text there, so the fields of the file are not those of the drawing's rows by number: none of the rows rides, and a page number stays one.
#[test]
fn a_page_number_after_a_field_written_as_text_stays_a_page_number_in_a_long_text() {
    let mut o = drawing("<text:p>abcd</text:p>");
    set_rows(&mut o, vec![vec![], vec![("Color", blue_by_formula())]]);
    let value = |formula: &str, shown: f64| Cell::with_formula(formula, Value::from_number(shown));
    let mut fields = Section::new("Field", None);
    for (ix, cell) in [value("1+1", 2.0), value("PAGENUMBER()", 1.0)].into_iter().enumerate() {
        let cells = [(CellName::new("Value"), cell)].into_iter().collect();
        fields.rows.push(Arc::new(Row { ix: u32::try_from(ix).ok(), cells, ..Row::default() }));
    }
    let id = id_of(&o.doc);
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).sections.push(Arc::new(fields));
    let field = |ix: u32, shown: &str| TextPart::Fld { ix, text: Arc::from(shown) };
    set_parts(
        &mut o,
        vec![TextPart::Cp(1), chars("ten letter"), TextPart::Cp(0), field(0, "2"), chars(" of "), field(1, "1"), chars(&"s".repeat(600_000))],
    );
    let made = written_anew(&o);
    assert_eq!((said_long(&made), made.notes.iter().filter(|n| n.class() == "field_as_text").count()), (1, 0), "{:?}", made.notes);
    let back = open_bytes(made.bytes);
    let shape = the_shape(&back.doc);
    let kept: Vec<u32> =
        shape.text.iter().flat_map(|t| t.parts.iter()).filter_map(|p| if let TextPart::Fld { ix, .. } = p { Some(*ix) } else { None }).collect();
    assert_eq!(kept.len(), 1, "the page number is the one field of the file");
    let section = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Field").unwrap();
    let cell = section.rows.iter().find(|r| r.ix == Some(kept[0])).and_then(|r| r.cells.get("Value")).unwrap();
    assert_eq!(cell.formula.text(), Some("PAGENUMBER()"));
}

/// Forty such texts in one drawing are each said once, and charged as any text is: by the text copied, by the steps of its shapes and against the save's limits.
#[test]
fn forty_texts_past_what_an_attribute_holds_are_each_said_once_and_charged() {
    const LONG: usize = 530_000;
    let of = |shapes: usize| {
        let mut o = open(&drawing_of(shapes));
        let ids: Vec<u32> = o.doc.pages.get(0).unwrap().shapes.iter().map(|s| s.id).collect();
        for id in ids {
            let shape = shape_mut(&mut o.doc, 0, id);
            let mut character = Section::new("Character", None);
            let blue = [(CellName::new("Color"), blue_by_formula())].into_iter().collect();
            character.rows.push(Arc::new(Row { ix: Some(0), ..Row::default() }));
            character.rows.push(Arc::new(Row { ix: Some(1), cells: blue, ..Row::default() }));
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.sections.retain(|s| s.name.as_str() != "Character");
            sheet.sections.push(Arc::new(character));
            shape.text = Some(Arc::new(Text { parts: two_looks(LONG), ..Text::default() }));
        }
        o
    };
    let (one, forty) = (of(1), of(40));
    let (a, b) = (written_anew(&one), written_anew(&forty));
    assert_eq!((said_long(&a), said_long(&b)), (1, 40));
    assert!(b.work.bytes_copied >= a.work.bytes_copied + 39 * LONG as u64, "{} {}", a.work.bytes_copied, b.work.bytes_copied);
    assert!(b.work.steps_used() <= 40 * a.work.steps_used(), "{} {}", a.work.steps_used(), b.work.steps_used());
    let limits = Limits { max_write_bytes: 10 * LONG as u64, ..Limits::default() };
    let refused = write_with(&forty.doc, None, &WriteOptions { limits, ..WriteOptions::default() }).map(|_| ());
    assert!(matches!(refused, Err(WriteError::Limit { .. })), "{refused:?}");
}

/// A drawing of two paragraphs with a bookmark and a link, whose second row has a colour by a formula: its text rides once it is saved.
fn linked() -> Open {
    let mut o = drawing(
        r#"<text:p>ab<text:bookmark text:name="Here"/>cd <text:a xlink:type="simple" xlink:href="https://example.org/">ef</text:a></text:p><text:p><text:span text:style-name="T1">gh</text:span></text:p>"#,
    );
    let bold = row_cell(the_shape(&o.doc), "Character", 1, "Style");
    assert_eq!(bold, Some(1.0));
    let id = id_of(&o.doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet);
    let section = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Character").unwrap();
    let row = Arc::make_mut(section).rows.iter_mut().find(|r| r.ix == Some(1)).unwrap();
    Arc::make_mut(row).cells.insert(CellName::new("Color"), blue_by_formula());
    o
}

/// The drawing in `file`, and the one written from its model alone, hold the bookmark and the link of [`linked`] beside the text `words` that rides. Gives the markup of the two.
fn keeps_the_links(file: &Open, words: &str) -> [String; 2] {
    let whole = open_bytes(write_with(&file.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}")).bytes);
    [("saved", file), ("written whole", &whole)].map(|(what, file)| {
        let xml = content(file);
        assert!(carried(&xml).is_some(), "{what}: {xml}");
        assert!(xml.contains(r#"<text:bookmark text:name="Here"/>"#) && xml.contains(r#"xlink:href="https://example.org/""#), "{what}: {xml}");
        assert_eq!(chars_of(the_shape(&file.doc)), words, "{what}");
        assert_eq!(colour_formula(file, 1).as_deref(), Some("RGB(0,0,255)"), "{what}: {xml}");
        xml
    })
}

/// The bookmarks and links of the file's own text stay when the text rides: in the file that is saved, in the drawing read again, and in one written from the model alone.
#[test]
fn the_bookmarks_and_links_of_a_text_stay_when_it_rides() {
    keeps_the_links(&saved(&linked()), "abcd ef\ngh");
}

/// They stay too when the text that rides ends in a line break, which has no paragraph in the file.
#[test]
fn the_bookmarks_and_links_of_a_text_that_rides_stay_when_a_line_break_ends_it() {
    let mut o = saved(&linked());
    let id = id_of(&o.doc);
    let text = Arc::make_mut(shape_mut(&mut o.doc, 0, id).text.as_mut().unwrap());
    text.parts.push(chars("\n"));
    for xml in keeps_the_links(&saved(&o), "abcd ef\ngh\n") {
        assert_eq!((xml.matches("<text:p").count(), xml.contains(r#"text-end="lf""#)), (2, true), "{xml}");
    }
}

/// A size of 0 and both strike-throughs have no attribute that gives them back: the rows ride, and the cells come back as they were.
#[test]
fn a_cell_no_attribute_gives_back_is_kept() {
    let cases: [(&str, &[(&str, f64)]); 2] =
        [("a size of 0", &[("Size", 0.0)]), ("both strikes", &[("Strikethru", 1.0), ("DoubleStrikethrough", 1.0)])];
    for (what, cells) in cases {
        let mut o = drawing("<text:p>abcd</text:p>");
        set_rows(&mut o, vec![vec![], cells.iter().map(|(name, value)| (*name, number(*value))).collect()]);
        set_parts(&mut o, vec![TextPart::Cp(0), chars("ab"), TextPart::Cp(1), chars("cd")]);
        let back = saved(&o);
        for (name, value) in cells {
            assert_eq!(row_cell(the_shape(&back.doc), "Character", 1, name), Some(*value), "{what}: {name}: {}", content(&back));
        }
        assert!(show(the_shape(&back.doc)).ends_with("ab<cp1>cd"), "{what}: {}", show(the_shape(&back.doc)));
    }
}

/// A paragraph on a later row that says no alignment is drawn in the middle, and a paragraph of the file that says none is at the left: the rows ride, so that it stays in the middle, and one that
/// says the left and its line spacing is there with no data beside it.
#[test]
fn a_paragraph_of_a_later_row_keeps_the_alignment_its_row_leaves_out() {
    let said = &[("HorzAlign", 0.0), ("IndLeft", 0.5), ("SpLine", -1.2)][..];
    for (cells, rides) in [(&[("IndLeft", 0.5)][..], true), (&[][..], true), (&[("HorzAlign", 0.0), ("IndLeft", 0.5)][..], true), (said, false)] {
        let mut o = drawing("<text:p>ab</text:p>");
        set_row(&mut o, "Paragraph", 0, &[("HorzAlign", 2.0)]);
        set_row(&mut o, "Paragraph", 1, cells);
        set_parts(&mut o, vec![TextPart::Pp(0), chars("ab\n"), TextPart::Pp(1), chars("cd")]);
        let whole = open_bytes(write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}")).bytes);
        let held = cells.iter().find(|(name, _)| *name == "HorzAlign").map(|(_, value)| *value);
        for (what, back) in [("saved", saved(&o)), ("written whole", whole)] {
            let align = |ix: u32| row_cell(the_shape(&back.doc), "Paragraph", ix, "HorzAlign");
            assert_eq!((align(0), align(1)), (Some(2.0), held), "{what}: {cells:?}: {}", content(&back));
        }
        assert_eq!(carried(&content(&saved(&o))).is_some(), rides, "{cells:?}");
    }
}

/// A shape whose text was taken out keeps the rows of its text, and is saved as a shape with none.
#[test]
fn a_shape_with_rows_and_no_character_is_written_as_one_with_no_text() {
    let mut o = drawing("<text:p>abcd</text:p>");
    set_rows(&mut o, vec![vec![("Color", blue_by_formula())]]);
    for parts in [vec![], vec![chars("")]] {
        set_parts(&mut o, parts);
        let back = open_bytes(write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}")).bytes);
        assert_eq!(chars_of(the_shape(&back.doc)), "");
        assert_eq!(colour_formula(&back, 0).as_deref(), Some("RGB(0,0,255)"), "{}", content(&back));
    }
}

/// **What no markup says of a text comes back though the file had none of it**: a tab stop marker, a transparency of a color that is no share of one, a style that is none, and a formula that has no value. Another
/// program shows the words plain, for the markup says nothing of it; DiaCraft reads the marker and the very cell from its data.
#[test]
fn what_no_markup_says_of_a_text_is_carried() {
    let base = drawing("<text:p>old</text:p>");
    let cells = [None, Some(("ColorTrans", number(1.5))), Some(("Style", number(128.0))), Some(("Color", Cell::with_formula("THEMEVAL()", None)))];
    for cell in cells {
        let what = format!("{cell:?}");
        let mut doc = base.doc.clone();
        let shape = shape_mut(&mut doc, 0, id_of(&base.doc));
        let mark = if cell.is_some() { TextPart::Cp(0) } else { TextPart::Tp(0) };
        let parts = vec![mark, TextPart::Chars(Arc::from("new"))];
        shape.text = Some(Arc::new(diacraft_doc::Text { parts: parts.clone(), ..Default::default() }));
        if let Some((name, cell)) = &cell {
            let mut row = Row { ix: Some(0), ..Row::default() };
            row.cells.insert(CellName::new(name), cell.clone());
            let mut characters = Section::new("Character", None);
            characters.rows.push(Arc::new(row));
            let sheet = Arc::make_mut(&mut shape.sheet);
            sheet.sections.retain(|section| section.name.as_str() != "Character");
            sheet.sections.push(Arc::new(characters));
        }
        let saved = real(&doc, &base.bytes, &base.index).unwrap_or_else(|e| panic!("{what} was refused: {e}"));
        // What another program shows: the words, in the style of the paragraph alone.
        let content = part(&saved.bytes, "content.xml");
        let before = content.split(">new<").next().unwrap();
        assert_ne!(before.len(), content.len(), "{what}: the words are in the markup");
        assert!(
            before[before.rfind('<').unwrap()..].starts_with("<text:p"),
            "{what}: the words are plain: {}",
            &before[before.rfind('<').unwrap()..]
        );
        // What DiaCraft reads back.
        let back = open_bytes(saved.bytes);
        let read = the_shape(&back.doc);
        assert_eq!(read.text.as_ref().unwrap().parts, parts, "{what}");
        if let Some((name, cell)) = &cell {
            let rows = read.sheet.sections.iter().filter(|section| section.name.as_str() == "Character").flat_map(|section| section.rows.iter());
            let held = rows.filter_map(|row| row.cells.get(*name)).next().unwrap_or_else(|| panic!("{what} did not come back"));
            assert_eq!(
                (held.value.as_ref().map(Value::text), held.formula.text()),
                (cell.value.as_ref().map(Value::text), cell.formula.text()),
                "{what}"
            );
        }
    }
}
