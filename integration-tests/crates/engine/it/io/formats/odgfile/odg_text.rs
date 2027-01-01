//! Editing the text of a shape of an `.odg` through the commands: typing across formatted runs, formatting part of a label, adding and removing a paragraph
//! (retext). Each is saved, reopened and
//! compared with the session, and saved again as no edit.

mod automatic_letters;
mod earlier_release;
mod empty_lines;
mod field_swaps;
pub(super) mod style_letters;

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Row, Section, Shape, Text, TextPart};
use diacraft_engine::measure::use_bundled_fonts;
use serde_json::{Value, json};

use crate::io::check::save_check_misses::named;
use crate::io::formats::odgfile::odg_file::{assert_reopens_as_saved, assert_saves_again_as_no_edit, four, save, save_loose, text};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, part_of, rect};

/// What `shape.formatting` says of the characters `start..end` of a shape of the session's drawing, as the fields a person sees.
fn formatting(s: &mut diacraft_engine::Session, name: &str, start: usize, end: usize) -> Value {
    let id = id_of(s.document().unwrap(), 0, name);
    let answer = run(s, "shape.formatting", json!({ "ids": [id], "start": start, "end": end }));
    let one = &answer["shapes"][0];
    json!({ "bold": one["bold"], "italic": one["italic"], "size": one["size"], "font": one["font"], "color": one["color"], "align": one["align"] })
}

/// A session opened on a file that holds the drawing, then reopened from the file after each save.
fn reopened(dir: &Dir, name: &str) -> diacraft_engine::Session {
    let mut again = diacraft_engine::Session::isolated();
    run(&mut again, "file.open", json!({ "path": dir.path(name) }));
    again
}

#[test]
fn part_of_a_label_made_bold_is_saved_as_a_span_and_reads_back_bold() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [a], "start": 1, "end": 3, "bold": true }));
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    let mut again = reopened(&dir, "a.odg");
    for (start, end) in [(0, 1), (1, 3), (3, 5)] {
        assert_eq!(formatting(&mut s, "A", start, end), formatting(&mut again, "A", start, end), "{start}..{end}");
    }
    assert_eq!(formatting(&mut again, "A", 1, 3)["bold"], json!(true));
    assert_eq!(formatting(&mut again, "A", 3, 5)["bold"], json!(false));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    // Typing across the edge of the bold run (the `l` that is bold and the `l` that is not) is written too.
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "XY", "start": 2, "end": 4 }));
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_eq!(text(&s, 0, "A"), "heXYo");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    let mut again = reopened(&dir, "a.odg");
    for (start, end) in [(0, 1), (1, 2), (2, 4), (4, 5)] {
        assert_eq!(formatting(&mut s, "A", start, end), formatting(&mut again, "A", start, end), "{start}..{end}");
    }
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// **The plain letters after a word made bold are no difference**: the drawing holds them in a row of their own, and the file's reader gives them its first row, which leans on the styles. Letters that have
/// another look in the file are named still: bold ones that were plain, and ones that lost their size.
#[test]
fn the_letters_after_a_word_made_bold_are_no_difference_and_another_look_of_theirs_is_named() {
    let bold_middle = |dir: &Dir| {
        let mut s = open_drawing(dir, &four());
        let a = id_of(s.document().unwrap(), 0, "A");
        run(&mut s, "text.format", json!({ "ids": [a], "start": 1, "end": 3, "bold": true }));
        (s, a)
    };
    let dir = Dir::new();
    let (mut s, _) = bold_middle(&dir);
    assert_eq!(save(&mut s)["edited"], true);
    // The last letters are put on the row `row` of the file read back, whose rows after the second are taken out.
    let put_last_letters_on = |row: u32| {
        move |doc: &mut Document| {
            let shape = Arc::make_mut(doc.pages.get_mut(0).and_then(|page| Arc::make_mut(page).shapes.get_mut(0)).unwrap());
            let text = Arc::make_mut(shape.text.as_mut().unwrap());
            *text.parts.iter_mut().rev().find(|part| matches!(part, TextPart::Cp(_))).unwrap() = TextPart::Cp(row);
            for section in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|x| x.name.as_str() == "Character") {
                Arc::make_mut(section).rows.retain(|x| x.ix.is_none_or(|ix| ix < 2));
            }
        }
    };
    for (what, size, row) in [("bold in the file", None, 1), ("without their size in the file", Some(20.0), 0)] {
        let dir = Dir::new();
        let (mut s, a) = bold_middle(&dir);
        if let Some(points) = size {
            run(&mut s, "text.format", json!({ "ids": [a], "start": 3, "end": 5, "size": points }));
        }
        let saved = diacraft_engine::check::seams::with_tamper(put_last_letters_on(row), || save_loose(&mut s));
        assert_eq!(named(&saved), ["text-formatting"], "{what}: {saved}");
    }
}

/// Changes each `Character` row of the first shape of the first page.
fn change_runs(doc: &mut Document, change: impl Fn(&mut Row)) {
    let shape = Arc::make_mut(doc.pages.get_mut(0).and_then(|page| Arc::make_mut(page).shapes.get_mut(0)).unwrap());
    for section in Arc::make_mut(&mut shape.sheet).sections.iter_mut().filter(|x| x.name.as_str() == "Character") {
        Arc::make_mut(section).rows.iter_mut().for_each(|row| change(Arc::make_mut(row)));
    }
}

/// The plain letters after each of two bold ones are of one look, which the file holds in a row after its first. That row says no size of a complex script where the drawing leaves it to the text, which is
/// no difference; a size of its own that the file lacks is named.
#[test]
fn the_letters_after_two_bold_ones_are_no_difference_and_a_complex_size_they_lost_is_named() {
    let two_bold = |dir: &Dir| {
        let mut s = open_drawing(dir, &four());
        let a = id_of(s.document().unwrap(), 0, "A");
        for (start, end) in [(0, 1), (2, 3)] {
            run(&mut s, "text.format", json!({ "ids": [a], "start": start, "end": end, "bold": true }));
        }
        s
    };
    let dir = Dir::new();
    let mut s = two_bold(&dir);
    assert_eq!(save(&mut s)["edited"], true);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    let dir = Dir::new();
    let mut s = two_bold(&dir);
    s.edit("Test edit", |doc| {
        change_runs(doc, |row| {
            if row.ix == Some(3) {
                row.cells.put("ComplexScriptSize", Cell::constant(diacraft_doc::Value::from_text("0.3")));
            }
        });
        Ok(())
    })
    .unwrap();
    // No attribute says that size, so a save into the file is refused. A file made from the model carries the rows in DiaCraft's data.
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let mut s = opened(&dir.path("b.diacraft"));
    let mut save_as = |name: &str| run(&mut s, "file.save_as", json!({ "path": dir.path(name) }));
    let kept = save_as("c.odg");
    assert_eq!(named(&kept), Vec::<String>::new(), "{kept}");
    let without = |doc: &mut Document| change_runs(doc, |row| drop(row.cells.remove("ComplexScriptSize")));
    let saved = diacraft_engine::check::seams::with_tamper(without, || save_as("d.odg"));
    assert_eq!(named(&saved), ["text-formatting"], "{saved}");
}

#[test]
fn a_paragraph_added_and_a_paragraph_removed_are_saved_and_read_back() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "hello\nthere\nagain" }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_eq!(text(&s, 0, "A"), "hello\nthere\nagain");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    // The two paragraphs the file has after that, one taken away.
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "hello\nagain" }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    // A file that holds two paragraphs, set to one.
    let dir = Dir::new();
    let two = Drawing::new().page(&rect("A", (2.0, 3.0, 4.0, 2.0), "").replace("<text:p/>", "<text:p>one</text:p><text:p>two</text:p>"));
    let mut s = open_drawing(&dir, &two);
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "one" }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A colour and a font a person chose (`RGB(r,g,b)` in a row of the model, and a new name in the document's table of faces) are saved: the colour as an
/// attribute of a text style, the font as a `style:font-face` declaration beside it.
#[test]
fn a_text_colour_and_a_font_a_person_chose_are_saved_and_read_back() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [a], "start": 1, "end": 3, "color": "#cc0000", "font": "Papyrus", "italic": true }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("fo:color=\"#cc0000\""), "{content}");
    assert!(content.contains("<style:font-face style:name=\"Papyrus\" svg:font-family=\"'Papyrus'\"/>"), "{content}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    let mut again = reopened(&dir, "a.odg");
    for (start, end) in [(0, 1), (1, 3), (3, 5)] {
        assert_eq!(formatting(&mut s, "A", start, end), formatting(&mut again, "A", start, end), "{start}..{end}");
    }
    let (run_one, run_two) = (formatting(&mut again, "A", 1, 3), formatting(&mut again, "A", 0, 1));
    assert_eq!((run_one["font"].clone(), run_one["italic"].clone()), (json!("Papyrus"), json!(true)), "{run_one}");
    assert_ne!(run_one["color"], run_two["color"], "the colour is the run's");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    // Another colour for the same run, and a second font: the declaration of the first stays.
    run(&mut s, "text.format", json!({ "ids": [a], "start": 3, "end": 5, "color": "#0000cc", "font": "Impact" }));
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(
        content.matches("<style:font-face ").count(),
        2,
        "{}",
        &content[content.find("<office:font-face-decls").unwrap()..content.find("</office:font-face-decls>").unwrap()]
    );
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A numbered list of two items: a paragraph typed at the end, formatted, and saved. The paragraph is
/// written after the list and not inside it, where the reader and LibreOffice would not read it; the file read again has the text the session has.
#[test]
fn a_paragraph_typed_after_a_numbered_list_and_formatted_is_saved_outside_the_list() {
    let list = concat!(
        r#"<text:list text:style-name="N1"><text:list-item><text:p text:style-name="P2">one</text:p></text:list-item>"#,
        r#"<text:list-item><text:p text:style-name="P2">two</text:p></text:list-item></text:list>"#
    );
    let numbered = r#"<text:list-style style:name="N1"><text:list-level-style-number text:level="1" style:num-format="1"/></text:list-style>"#;
    let dir = Dir::new();
    let mut d = Drawing::new();
    d.auto.push_str(numbered);
    d.auto.push_str(r#"<style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#);
    let mut s = open_drawing(&dir, &d.page(&rect("A", (2.0, 3.0, 4.0, 2.0), "").replace("<text:p/>", list)));
    let a = id_of(s.document().unwrap(), 0, "A");
    assert_eq!(text(&s, 0, "A"), "one\ntwo");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "\nnew", "start": 7, "end": 7 }));
    run(&mut s, "text.format", json!({ "ids": [a], "start": 8, "end": 11, "align": "right" }));
    assert_eq!(text(&s, 0, "A"), "one\ntwo\nnew");
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("</text:list><text:p text:style-name="), "{content}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    let again = reopened(&dir, "a.odg");
    assert_eq!(text(&again, 0, "A"), "one\ntwo\nnew", "the paragraph is read again");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The same list, two lines typed at the end and only the first formatted: the first has a row of its own and goes after
/// the list, the second has the row of the list's items, which would put it inside the list and ahead of the first. The two lines read alike, so the
/// text would not show them swapped: they are written in the order the session has them.
#[test]
fn two_paragraphs_typed_after_a_numbered_list_and_the_first_formatted_are_saved_in_order() {
    let list = concat!(
        r#"<text:list text:style-name="N1"><text:list-item><text:p text:style-name="P2">one</text:p></text:list-item>"#,
        r#"<text:list-item><text:p text:style-name="P2">two</text:p></text:list-item></text:list>"#
    );
    let numbered = r#"<text:list-style style:name="N1"><text:list-level-style-number text:level="1" style:num-format="1"/></text:list-style>"#;
    let dir = Dir::new();
    let mut d = Drawing::new();
    d.auto.push_str(numbered);
    d.auto.push_str(r#"<style:style style:name="P2" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#);
    let mut s = open_drawing(&dir, &d.page(&rect("A", (2.0, 3.0, 4.0, 2.0), "").replace("<text:p/>", list)));
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "\nx\nx", "start": 7, "end": 7 }));
    run(&mut s, "text.format", json!({ "ids": [a], "start": 8, "end": 9, "align": "right" }));
    assert_eq!(text(&s, 0, "A"), "one\ntwo\nx\nx");
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains("</text:list><text:p text:style-name="), "both after the list: {content}");
    assert_eq!(content.matches("<text:list-item>").count(), 2, "no new item of the list: {content}");
    let mut again = reopened(&dir, "a.odg");
    assert_eq!(text(&again, 0, "A"), "one\ntwo\nx\nx");
    // The first line of the two is the one that is aligned right, in the file as in the session.
    for (start, end) in [(8, 9), (10, 11)] {
        assert_eq!(formatting(&mut s, "A", start, end)["align"], formatting(&mut again, "A", start, end)["align"], "{start}..{end}");
    }
    assert_ne!(formatting(&mut again, "A", 8, 9)["align"], formatting(&mut again, "A", 10, 11)["align"]);
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// Every value of the colour attributes of a part, as the schema of the format says a colour is written (`#` and six hexadecimal digits).
fn colour_values(part: &str) -> Vec<String> {
    let mut out = Vec::new();
    for name in ["fo:color", "draw:fill-color", "svg:stroke-color", "fo:background-color", "draw:shadow-color"] {
        let pattern = format!(" {name}=\"");
        let mut rest = part;
        while let Some(at) = rest.find(&pattern) {
            let value = &rest[at + pattern.len()..];
            let end = value.find('"').unwrap_or(value.len());
            out.push(format!("{name}={}", &value[..end]));
            rest = &value[end..];
        }
    }
    out
}

/// A run formatted without a colour is written with the colour the engine copies from the palette (black, the first of it), here the one the file gives its letters: the attribute is `#000000`, as the
/// schema's colour is, and not `000000` (`Rgba::hex` gives no hash). Every colour attribute of the parts the save
/// wrote is of that form, with a colour a person chose too. In a file that gives no colour the letters are automatic, and the run says none (`automatic_letters.rs`).
#[test]
fn a_run_formatted_with_the_default_colour_is_saved_with_a_valid_colour() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four().common(crate::support::odg_build::BLACK_LETTERS));
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [a], "start": 1, "end": 3, "italic": true }));
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let bytes = dir.read("a.odg");
    let content = content_of(&bytes);
    assert!(content.contains("fo:color=\"#000000\""), "the default colour of the run: {content}");
    run(&mut s, "text.format", json!({ "ids": [a], "start": 3, "end": 5, "color": "#CC0000", "bold": true }));
    assert_eq!(save(&mut s)["edited"], true);
    let bytes = dir.read("a.odg");
    for name in ["content.xml", "styles.xml"] {
        for value in colour_values(&part_of(&bytes, name)) {
            let (attribute, colour) = value.split_once('=').unwrap();
            let digits = colour.strip_prefix('#').unwrap_or_else(|| panic!("{name}: {attribute} is {colour:?}, with no hash"));
            assert!(digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit()), "{name}: {attribute} is {colour:?}");
        }
    }
    assert!(colour_values(&content_of(&bytes)).iter().any(|v| v == "fo:color=#cc0000"), "{:?}", colour_values(&content_of(&bytes)));
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// Text formatting on a shape that holds no text has no run to be written on: it is the shape's in DiaCraft's data, and a word typed after the file is opened again has it.
#[test]
fn text_formatting_on_a_shape_with_no_text_is_saved() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let b = id_of(s.document().unwrap(), 0, "B");
    run(&mut s, "text.format", json!({ "ids": [b], "bold": true, "size": 18 }));
    assert_eq!(save(&mut s)["edited"], true);
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    let mut again = reopened(&dir, "a.odg");
    run(&mut again, "shape.set_text", json!({ "id": b, "text": "word" }));
    let look = formatting(&mut again, "B", 0, 4);
    assert_eq!((&look["bold"], &look["size"]), (&json!(true), &json!(18.0)), "{look}");
}

/// The words typed in such a shape after the file is opened again have the format in the markup, where other programs read it.
#[test]
fn text_formatting_on_a_shape_with_no_text_comes_back_and_is_on_the_words_typed_later() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let b = id_of(s.document().unwrap(), 0, "B");
    run(&mut s, "text.format", json!({ "ids": [b], "bold": true, "size": 18 }));
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    let mut s = crate::support::native_common::opened(&dir.path("a.odg"));
    run(&mut s, "shape.set_text", json!({ "id": b, "text": "typed" }));
    save_loose(&mut s);
    let look = run(&mut s, "shape.formatting", json!({ "ids": [b] }))["shapes"][0].clone();
    assert_eq!((&look["bold"], &look["size"]), (&json!(true), &json!(18.0)), "{look}");
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(">typed<") && content.contains("fo:font-weight=\"bold\"") && content.contains("fo:font-size=\"18pt\""), "{content}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
}

/// The characters of a formatted run deleted leave its row in the sheet, with nothing to use it (the engine does not take a row out): the save is made, and
/// what it writes reads back as the session's text. A refusal of such a row would make a person's italics-then-delete unsaveable.
#[test]
fn a_formatted_run_that_was_deleted_leaves_a_row_the_save_does_not_refuse() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [a], "start": 1, "end": 3, "italic": true }));
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "", "start": 1, "end": 3 }));
    assert_eq!(text(&s, 0, "A"), "hlo");
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// The same with the run at the end of a paragraph, and the paragraph left empty: the format is on a paragraph with no character, which no style of the file says. The text rides with its rows.
/// Letters typed there join the run of the character before them, the line break (`docs/commands/text.md`), in the file opened again as in the session.
#[test]
fn a_formatted_last_paragraph_whose_characters_were_deleted_is_saved_with_its_format() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "hello\nthere" }));
    run(&mut s, "text.format", json!({ "ids": [a], "start": 6, "end": 11, "bold": true, "size": 18 }));
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "", "start": 6, "end": 11 }));
    assert_eq!(text(&s, 0, "A"), "hello\n");
    assert_eq!(save(&mut s)["edited"], true);
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    let mut again = reopened(&dir, "a.odg");
    for session in [&mut s, &mut again] {
        run(session, "shape.set_text", json!({ "id": a, "text": "end", "start": 6, "end": 6 }));
    }
    assert_eq!(formatting(&mut again, "A", 6, 9), formatting(&mut s, "A", 6, 9));
    assert_eq!(formatting(&mut again, "A", 6, 9), formatting(&mut again, "A", 0, 5), "the run before the point");
    assert_eq!(formatting(&mut again, "A", 6, 9)["bold"], json!(false));
}

/// **A run with a cell that no style of the file says** (its transparency, which a drawing of another format may hold) is made bold and saved: the style says the weight, and DiaCraft's data keeps the
/// cell. So is a paragraph with a cell of its own.
#[test]
fn a_format_beside_a_cell_that_no_style_says_is_saved_with_the_cell() {
    for (section, cell, value, format, attribute) in [
        ("Character", "ColorTrans", "0.5", json!({ "bold": true }), r#"fo:font-weight="bold""#),
        ("Paragraph", "TextPosAfterBullet", "0.25", json!({ "align": "right" }), r#"fo:text-align="right""#),
    ] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &four());
        let a = id_of(s.document().unwrap(), 0, "A");
        s.edit("Test edit", |doc| {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let k = page.shapes.iter().position(|shape| shape.id == a).unwrap();
            let shape = Arc::make_mut(page.shapes.get_mut(k).unwrap());
            let mut rows = Section::new(section, None);
            let cells = std::iter::once((CellName::new(cell), Cell::constant(diacraft_doc::Value::from_text(value)))).collect();
            rows.rows.push(Arc::new(Row { ix: Some(0), cells, ..Row::default() }));
            Arc::make_mut(&mut shape.sheet).sections.retain(|s| s.name.as_str() != section);
            Arc::make_mut(&mut shape.sheet).sections.push(Arc::new(rows));
            Ok(())
        })
        .unwrap();
        assert_eq!(save(&mut s)["edited"], true, "{cell}");
        let mut params = format.clone();
        params["ids"] = json!([a]);
        run(&mut s, "text.format", params);
        assert_eq!(save(&mut s)["edited"], true, "{cell} {format}");
        assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        let content = content_of(&dir.read("a.odg"));
        assert!(content.contains(attribute), "{attribute}: {content}");
        let again = reopened(&dir, "a.odg");
        let held = again.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == a).unwrap().sheet.sections.clone();
        let rows = held.iter().filter(|s| s.name.as_str() == section).flat_map(|s| s.rows.iter());
        assert!(rows.filter_map(|row| row.cells.get(cell)).any(|c| c.value.as_ref().is_some_and(|v| v.text() == value)), "{cell} is kept");
    }
}

/// A rectangle of a blank drawing with a book in it, ten letters of it coloured by a formula on the `Character` row `blue` (0 or 1) and the rest on the other row, which holds no cell. Its id.
fn book_in_one_shape(s: &mut diacraft_engine::Session, blue: u32) -> u32 {
    let drawn = run(s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] }));
    let id = u32::try_from(drawn["id"].as_u64().unwrap()).unwrap();
    let long = "s".repeat(600_000);
    s.edit("Test edit", |doc| {
        let (at, k) = doc.pages.iter().enumerate().find_map(|(at, page)| Some((at, page.shapes.iter().position(|x| x.id == id)?))).unwrap();
        let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(k).unwrap());
        let mut character = Section::new("Character", None);
        for ix in 0..2 {
            let colour = Cell::with_formula("RGB(0,0,255)", Some(diacraft_doc::Value::from_text("#0000ff")));
            let cells = (ix == blue).then_some((CellName::new("Color"), colour)).into_iter().collect();
            character.rows.push(Arc::new(Row { ix: Some(ix), cells, ..Row::default() }));
        }
        let sheet = Arc::make_mut(&mut shape.sheet);
        sheet.sections.retain(|x| x.name.as_str() != "Character");
        sheet.sections.push(Arc::new(character));
        let parts = vec![TextPart::Cp(blue), TextPart::Chars("ten letter".into()), TextPart::Cp(1 - blue), TextPart::Chars(long.as_str().into())];
        shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
        Ok(())
    })
    .unwrap();
    id
}

/// A book in one shape, part of it coloured by a formula, in a `.diacraft` drawing: saved as a new `.odg` it is written with each look on its letters and none of it in DiaCraft's data, the
/// save says so, and the check after the save names nothing the save has said (`docs/commands/file.md`).
#[test]
fn a_text_past_what_an_attribute_holds_is_saved_anew_from_a_diacraft_drawing_and_said() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    let id = book_in_one_shape(&mut s, 1);
    run(&mut s, "file.save_as", json!({ "path": dir.path("a.diacraft") }));
    let mut again = opened(&dir.path("a.diacraft"));
    let saved = run(&mut again, "file.save_as", json!({ "path": dir.path("b.odg") }));
    let warnings = saved["warnings"].to_string();
    assert!(warnings.contains("is longer than DiaCraft's data in the file holds"), "{warnings}");
    assert_eq!(named(&saved), Vec::<String>::new(), "{}", saved["checked"]);
    let bytes = std::fs::read(dir.path("b.odg")).unwrap();
    assert!(!content_of(&bytes).contains("diacraft:text=\""), "no data for the text");
    let mut read = reopened(&dir, "b.odg");
    let shown = |s: &mut diacraft_engine::Session, start: usize, end: usize| {
        run(s, "shape.formatting", json!({ "ids": [id], "start": start, "end": end }))["shapes"][0]["color"].clone()
    };
    for (start, end) in [(0, 10), (10, 20)] {
        assert_eq!(shown(&mut read, start, end), shown(&mut again, start, end), "{start}..{end}");
    }
}

/// Takes the colour out of each run of a drawing read back: every colour of a `Character` row becomes black.
fn without_colours(doc: &mut diacraft_doc::Document) {
    for at in 0..doc.pages.len() {
        let page = Arc::make_mut(doc.pages.get_mut(at).unwrap());
        for k in 0..page.shapes.len() {
            let sheet = Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(k).unwrap()).sheet);
            for section in sheet.sections.iter_mut().filter(|x| x.name.as_str() == "Character") {
                for row in Arc::make_mut(section).rows.iter_mut().filter(|row| row.cells.contains_key("Color")) {
                    let black = Cell::constant(diacraft_doc::Value::from_text("#000000"));
                    Arc::make_mut(row).cells.insert(CellName::new("Color"), black);
                }
            }
        }
    }
}

/// The check after the save still tells a look that the file of such a text lacks, also where the file numbers the rows as the drawing does.
#[test]
fn a_colour_lost_from_a_text_past_what_an_attribute_holds_is_told_by_the_check() {
    let dir = Dir::new();
    let mut s = crate::blank_session();
    book_in_one_shape(&mut s, 0);
    let saved = diacraft_engine::check::seams::with_tamper(without_colours, || run(&mut s, "file.save_as", json!({ "path": dir.path("b.odg") })));
    assert_eq!(named(&saved), vec!["text-formatting".to_owned()], "{}", saved["checked"]);
}

/// What `shape.formatting` says of `key` for the whole text of the shape `A`.
fn whole_text(s: &mut diacraft_engine::Session, key: &str) -> Value {
    let id = id_of(s.document().unwrap(), 0, "A");
    run(s, "shape.formatting", json!({ "ids": [id] }))["shapes"][0][key].clone()
}

/// A bullet that a shape has from its master is taken off its text: the file opens with none. Undone after that save and saved again, the file opens with the bullet. (A flat drawing has no place
/// for a master.)
#[test]
fn a_bullet_of_a_master_taken_off_a_text_stays_off_in_the_file() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &four());
    s.edit("Test edit", |doc| {
        let mut row = Row { ix: Some(0), ..Row::default() };
        row.cells.put("Bullet", Cell::constant(diacraft_doc::Value::from_text("1")));
        let mut paragraph = Section::new("Paragraph", None);
        paragraph.rows.push(Arc::new(row));
        let mut above = Shape::new(901);
        Arc::make_mut(&mut above.sheet).sections.push(Arc::new(paragraph));
        let mut master = Master { id: 90, name: Some(Arc::from("Listed")), name_u: Some(Arc::from("Listed")), ..Master::default() };
        master.shapes.push(Arc::new(above));
        doc.masters.push(Arc::new(master));
        let shape = Arc::make_mut(doc.pages.get_mut(0).and_then(|page| Arc::make_mut(page).shapes.get_mut(0)).unwrap());
        shape.master = Some(90);
        // (An instance has no link of its own, which would go before what its master says.)
        Arc::make_mut(&mut shape.sheet).links = diacraft_doc::Links::default();
        Ok(())
    })
    .unwrap();
    save(&mut s);
    assert_eq!(whole_text(&mut reopened(&dir, "a.odg"), "bullet"), json!(1), "the file gives the shape the bullet of its master");
    let a = id_of(s.document().unwrap(), 0, "A");
    run(&mut s, "text.format", json!({ "ids": [a], "bullet": 0 }));
    save(&mut s);
    assert_eq!(whole_text(&mut reopened(&dir, "a.odg"), "bullet"), json!(0), "{}", content_of(&dir.read("a.odg")));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(whole_text(&mut reopened(&dir, "a.odg"), "bullet"), json!(1), "{}", content_of(&dir.read("a.odg")));
}

/// A text whose style in the file names a face is given none of its own, in a package and in a flat drawing: the file opens so, and undone after that save it has the face again.
#[test]
fn a_font_taken_off_a_text_stays_off_in_a_package_and_in_a_flat_drawing() {
    let mut drawing = four();
    drawing.auto.push_str(r#"<style:style style:name="P2" style:family="paragraph"><style:text-properties fo:font-family="Verdana"/></style:style>"#);
    drawing.pages = drawing.pages.replacen("<text:p>hello", "<text:p text:style-name=\"P2\">hello", 1);
    for (name, bytes) in [("a.odg", drawing.bytes()), ("a.fodg", drawing.flat_bytes())] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, name, &bytes);
        assert_eq!(whole_text(&mut s, "font"), json!("Verdana"), "{name}");
        s.edit("Test edit", |doc| {
            change_runs(doc, |row| {
                row.cells.put("Font", Cell::constant(diacraft_doc::Value::from_text("0")));
            });
            Ok(())
        })
        .unwrap();
        let without = whole_text(&mut s, "font");
        assert_ne!(without, json!("Verdana"), "{name}");
        save(&mut s);
        assert_eq!(whole_text(&mut reopened(&dir, name), "font"), without, "{name}: the text has no face of its own");
        assert_saves_again_as_no_edit(&dir, &mut s, name);
        run(&mut s, "edit.undo", json!({}));
        save(&mut s);
        assert_eq!(whole_text(&mut reopened(&dir, name), "font"), json!("Verdana"), "{name}: the face is back");
    }
}

/// A box with a title and, under it, a line on a style that the parent of its style centres. Both lines typed anew stand in the saved file where the window has them.
#[test]
fn lines_typed_over_a_line_centred_by_a_parent_style_stand_where_they_stood() {
    let dir = Dir::new();
    let middle = r#"<style:style style:name="Middle" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#;
    let lines = r#"<text:p text:style-name="Title">title</text:p><text:p text:style-name="Under">under</text:p>"#;
    let mut drawing = Drawing::new().common(middle).page(&rect("A", (2.0, 3.0, 4.0, 2.0), "").replace("<text:p/>", lines));
    drawing.auto.push_str(r#"<style:style style:name="Title" style:family="paragraph"><style:paragraph-properties fo:margin-bottom="0.2cm"/></style:style><style:style style:name="Under" style:family="paragraph" style:parent-style-name="Middle"><style:paragraph-properties/></style:style>"#);
    let mut s = open_drawing(&dir, &drawing);
    let a = id_of(s.document().unwrap(), 0, "A");
    assert_eq!(formatting(&mut s, "A", 6, 11)["align"], json!("center"), "the second line is centred before");
    run(&mut s, "shape.set_text", json!({ "id": a, "text": "one\ntwo" }));
    assert_eq!(formatting(&mut s, "A", 4, 7)["align"], json!("left"));
    let saved = save_loose(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let mut again = reopened(&dir, "a.odg");
    for (start, end) in [(0, 3), (4, 7)] {
        assert_eq!(
            formatting(&mut s, "A", start, end),
            formatting(&mut again, "A", start, end),
            "{start}..{end}: {}",
            content_of(&dir.read("a.odg"))
        );
    }
    assert_reopens_as_saved(&dir, &mut s, "a.odg", 0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A bulleted text box of another program that grows as wide as its words keeps its longest line on one line: its width counts the gap after the bullet.
#[test]
fn a_bulleted_text_box_that_grows_with_its_words_keeps_its_longest_line_on_one_line() {
    use_bundled_fonts();
    let dir = Dir::new();
    let mut d = Drawing::new();
    d.auto.push_str(r#"<style:style style:name="grow" style:family="graphic"><style:graphic-properties draw:stroke="none" draw:fill="none" draw:textarea-horizontal-align="left" draw:auto-grow-width="true" draw:auto-grow-height="true"/></style:style><text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="•"><style:list-level-properties text:min-label-width="0.6cm"/></text:list-level-style-bullet></text:list-style>"#);
    let frame = r#"<draw:frame draw:name="T" draw:style-name="grow" svg:x="2cm" svg:y="3cm" svg:width="1cm" svg:height="1cm"><draw:text-box><text:list text:style-name="L1"><text:list-item><text:p>Plateau can be rectangular</text:p></text:list-item><text:list-item><text:p>Move</text:p></text:list-item></text:list></draw:text-box></draw:frame>"#;
    let mut s = open_bytes_in(&dir, "a.odg", &d.page(frame).bytes());
    let id = id_of(s.document().unwrap(), 0, "T");
    let mut height_of = |formula: &str| {
        run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Height", "formula": formula }));
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        diacraft_engine::draw::shape_frame(s.document().unwrap(), page, id).unwrap().height
    };
    let as_wide_as_the_block = height_of("TEXTHEIGHT(TheText,TxtWidth)");
    let with_no_limit = height_of("TEXTHEIGHT(TheText,1000)");
    assert!((as_wide_as_the_block - with_no_limit).abs() < 1e-9, "a line broke: {as_wide_as_the_block} in the block, {with_no_limit} unbroken");
}
