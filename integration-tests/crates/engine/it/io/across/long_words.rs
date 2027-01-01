//! The wider block that a file for other programs holds for a label with a word longer than its box (of `docs/commands/file.md`): what a VSDX file and an `.odg` say, and that
//! the drawing in the session never has it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape, Value};
use diacraft_engine::Session;
use diacraft_engine::draw::text_block_place;
use diacraft_engine::formatting::{Rgb, look_of};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use diacraft_testkit::mxfile::{ROOT_CELLS, mxfile};
use serde_json::json;

use crate::draw::shapes::edit::id_of;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::theme::colours::theme_words_file::as_another_program_reads;

const ONE_WORD: &str = "IF(ISERR(FIND(\" \",SHAPETEXT(TheText))),MAX(Width,TEXTWIDTH(TheText)),Width*1)";
const LONG: &str = "Internationalisation";
const SEVERAL: &str = "Data entry Applications";

/// The labels of the table of `docs/commands/file.md`.
const LABELS: [(&str, &str); 9] = [
    (LONG, "align=center;"),
    (LONG, "align=left;"),
    (LONG, "align=right;"),
    (SEVERAL, "align=center;"),
    (SEVERAL, "align=left;"),
    (SEVERAL, "align=right;"),
    ("Data entry", "align=center;"),
    (LONG, "horizontal=0;align=left;"),
    (LONG, "verticalLabelPosition=bottom;verticalAlign=top;align=right;"),
];

/// Labels at a side on flipped boxes, whose words draw.io draws where those of a box with no flip stand.
const FLIPPED: [(&str, &str); 4] =
    [(LONG, "align=left;flipH=1;"), (LONG, "align=right;flipH=1;"), (SEVERAL, "align=left;flipH=1;flipV=1;"), (LONG, "align=left;flipV=1;")];

/// A draw.io file with a box for each label and the keys beside `whiteSpace=wrap`, 60 by 60 px, 150 px apart. A shape's `ID` is its place in the list.
fn drawing(labels: &[(&str, &str)]) -> String {
    let cells: String = labels
        .iter()
        .enumerate()
        .map(|(i, (label, keys))| {
            format!(
                "<mxCell id=\"c{i}\" value=\"{label}\" style=\"whiteSpace=wrap;html=1;fontFamily=DejaVu Sans;{keys}\" vertex=\"1\" parent=\"1\"><mxGeometry x=\"{}\" y=\"100\" width=\"60\" height=\"60\" as=\"geometry\"/></mxCell>",
                100 + 150 * i
            )
        })
        .collect();
    mxfile(&[format!(
        "<diagram id=\"p\" name=\"Page-1\"><mxGraphModel page=\"1\" pageScale=\"1\" pageWidth=\"2850\" pageHeight=\"1100\"><root>{ROOT_CELLS}{cells}</root></mxGraphModel></diagram>"
    )])
}

/// The drawing of `labels`, opened from a file of `dir`.
fn session(dir: &Dir, labels: &[(&str, &str)]) -> Session {
    opened(&dir.write("words.drawio", drawing(labels).as_bytes()))
}

/// The drawing as the file `name` holds it, read with nothing taken off.
fn in_the_file(dir: &Dir, name: &str) -> Document {
    let bytes = dir.read(name);
    if name.ends_with(".odg") {
        diacraft_odg::read(&bytes, &diacraft_odg::Limits::default()).unwrap().0
    } else {
        diacraft_vsdx::read(&bytes, &diacraft_vsdx::Limits::default()).unwrap().0
    }
}

fn save_as(dir: &Dir, s: &mut Session, name: &str) {
    run(s, "file.save_as", json!({ "path": dir.path(name) }));
}

fn shape(doc: &Document, at: usize) -> &Shape {
    doc.first_foreground_page().expect("a page").shapes.get(at).expect("a shape")
}

/// What the cell `name` of the shape at `at` says: its formula, or its number, and "" for no cell.
fn said(doc: &Document, at: usize, name: &str) -> String {
    let Some(cell) = shape(doc, at).sheet.cell(name) else { return String::new() };
    cell.formula.text().map_or_else(|| cell.value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default(), str::to_owned)
}

fn number(doc: &Document, at: usize, name: &str) -> f64 {
    shape(doc, at).sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or_else(|| panic!("{name} of shape {at} holds no number"))
}

/// The three cells of the block of each shape.
fn blocks(doc: &Document) -> Vec<[String; 3]> {
    let count = doc.first_foreground_page().expect("a page").shapes.len();
    (0..count).map(|at| ["TxtWidth", "TxtPinX", "TxtLocPinX"].map(|name| said(doc, at, name))).collect()
}

/// Whether `formula` is `MAX(<own>,<a width> in)`, and the width.
fn width_in(formula: &str, own: &str) -> Option<f64> {
    formula.strip_prefix(&format!("MAX({own},"))?.strip_suffix(" in)")?.parse().ok()
}

/// What a file says of the two pins of a block that states neither: a VSDX file holds every cell of a block, and an `.odg` the ones the drawing has.
fn pins_not_stated(name: &str) -> [&'static str; 2] {
    if name.ends_with(".vsdx") { ["Width*0.5", "TxtWidth*0.5"] } else { ["", ""] }
}

/// Checks what the file `name` of [`LABELS`] holds.
fn is_said_in_the_file(doc: &Document, name: &str) {
    let blocks = blocks(doc);
    let none = String::new;
    let not_stated = pins_not_stated(name);
    assert_eq!(blocks[0][0], ONE_WORD);
    assert_eq!(blocks[0][1..], not_stated);
    assert_eq!(blocks[1], [ONE_WORD, "Width*0", "TxtWidth*0"]);
    assert_eq!(blocks[2], [ONE_WORD, "Width*1", "TxtWidth*1"]);
    for (at, pins) in [(3, not_stated), (4, ["Width*0", "TxtWidth*0"]), (5, ["Width*1", "TxtWidth*1"])] {
        let width = width_in(&blocks[at][0], "Width").unwrap_or_else(|| panic!("{:?}", blocks[at]));
        // "Applications" is 0.733 in wide in DejaVu Sans at 12 px, and the margins are 0.02 in each.
        assert!(width > 0.77 && width < 0.85, "{width}");
        assert!((number(doc, at, "TxtWidth") - width).abs() < 1e-9);
        assert_eq!(blocks[at][1..], pins);
    }
    assert_eq!(blocks[6], [none(), none(), none()], "a label whose words have room");
    // A turned block, and one outside the box, keep the pin they have on the shape: the pin in the block says the side.
    assert!(blocks[7][0].contains("MAX(Height,TEXTWIDTH(TheText)),Height)"), "{:?}", blocks[7]);
    assert_eq!(blocks[7][1..], [not_stated[0], "(Height)*0.5"]);
    assert!(blocks[8][0].contains("MAX((Width),TEXTWIDTH(TheText)),Width)"), "{:?}", blocks[8]);
    assert_eq!(blocks[8][1..], ["Width*0.5".to_owned(), "TxtWidth-(Width)*0.5".to_owned()]);
    // Each block begins, ends or has its middle where the label's own does.
    for (at, share) in [(1, 0.0), (2, 1.0), (4, 0.0), (5, 1.0), (8, 1.0)] {
        let (width, pin, own) = (number(doc, at, "TxtWidth"), number(doc, at, "TxtPinX"), number(doc, at, "TxtLocPinX"));
        assert!(width > 0.7, "{at}: {width}");
        assert!((pin - own + share * width - share * 0.6).abs() < 1e-6, "{at}: {width} {pin} {own}");
    }
    assert!((number(doc, 7, "TxtLocPinX") - 0.3).abs() < 1e-9);
    // Another program reads a pin that is not there as 0: the block of words in the middle has both, at the middle of the shape and of the block.
    for at in [0, 3].into_iter().filter(|_| name.ends_with(".vsdx")) {
        let (width, pin, own) = (number(doc, at, "TxtWidth"), number(doc, at, "TxtPinX"), number(doc, at, "TxtLocPinX"));
        assert!((pin - 0.3).abs() < 1e-9 && (own - width * 0.5).abs() < 1e-8, "{at}: {width} {pin} {own}");
    }
}

#[test]
fn a_file_for_other_programs_holds_a_block_as_wide_as_the_longest_word_and_the_drawing_does_not() {
    let dir = Dir::new();
    let mut s = session(&dir, &LABELS);
    let own = blocks(s.document().unwrap());
    assert!(own.iter().take(7).all(|block| block.iter().all(String::is_empty)), "{own:?}");
    for name in ["words.vsdx", "words.odg"] {
        save_as(&dir, &mut s, name);
        is_said_in_the_file(&in_the_file(&dir, name), name);
        assert_eq!(blocks(s.document().unwrap()), own, "{name}: the drawing that was saved");
        let read = opened(&dir.path(name));
        let there = blocks(read.document().unwrap());
        assert_eq!(there[..7], own[..7], "{name}: the drawing that was opened");
        for (at, cell) in (0..7).flat_map(|at| ["TxtHeight", "TxtPinY", "TxtLocPinY", "TxtAngle"].map(|cell| (at, cell))) {
            assert_eq!(said(read.document().unwrap(), at, cell), "", "{name}, {at}: {cell} of a label that had no cell of a block");
        }
        for (at, block) in there.iter().enumerate().skip(7) {
            assert!(!block.concat().contains("TEXTWIDTH") && !block.concat().contains("MAX"), "{name}, {at}: {block:?}");
            let pin = if own[at][1].is_empty() { pins_not_stated(name)[0] } else { &own[at][1] };
            assert_eq!(block[..2], [own[at][0].as_str(), pin], "{name}, {at}: the width as the draw.io file gave it, and the pin on the shape");
            assert!((number(read.document().unwrap(), at, "TxtWidth") - 0.6).abs() < 1e-9, "{name}, {at}");
        }
    }
}

/// A word with a hyphen, or in Japanese, has places to break and no blank: the block is as wide as its longest part, not as the whole text.
#[test]
fn a_text_with_no_blank_that_may_break_gets_the_width_of_its_longest_part() {
    let dir = Dir::new();
    let mut s = session(&dir, &[("Internationalisation-committee", "")]);
    save_as(&dir, &mut s, "words.vsdx");
    let doc = in_the_file(&dir, "words.vsdx");
    let width = width_in(&said(&doc, 0, "TxtWidth"), "Width").unwrap_or_else(|| panic!("{:?}", blocks(&doc)));
    let mut alone = session(&dir, &[("Internationalisation-", "")]);
    save_as(&dir, &mut alone, "alone.vsdx");
    let alone = number(&in_the_file(&dir, "alone.vsdx"), 0, "TxtWidth");
    assert!((width - alone).abs() < 2e-4, "{width} {alone}");
}

/// A save into the file with no edit writes it as it was, and one with an edit of another shape leaves the block of each label as the file holds it.
#[test]
fn a_file_saved_again_keeps_the_blocks_it_holds() {
    for name in ["words.vsdx", "words.odg"] {
        let dir = Dir::new();
        let mut s = session(&dir, &LABELS);
        save_as(&dir, &mut s, name);
        let written = dir.read(name);
        let first = in_the_file(&dir, name);
        // A session that opened the file. It has a copy of its own: a save refuses a file that another session wrote in the meantime.
        let copy = format!("copy-{name}");
        let mut again = opened(&dir.write(&copy, &written));
        run(&mut again, "file.save", json!({}));
        assert!(dir.read(&copy) == written, "{name}: no edit, other bytes");
        run(&mut again, "shape.set_text", json!({"id": shape(&first, 6).id, "text": "Data"}));
        run(&mut again, "file.save", json!({}));
        let second = in_the_file(&dir, &copy);
        assert_eq!(blocks(&second), blocks(&first), "{name}");
        is_said_in_the_file(&second, name);
        // The session that wrote the file first saves into it the same way.
        run(&mut s, "file.save", json!({}));
        run(&mut s, "shape.set_text", json!({"id": shape(&first, 6).id, "text": "Entry"}));
        run(&mut s, "file.save", json!({}));
        is_said_in_the_file(&in_the_file(&dir, name), name);
    }
}

/// A label whose words are changed is measured again when it is saved: a block that is no longer needed is gone, and a new one is as wide as the new word.
#[test]
fn an_edited_label_is_measured_again() {
    for name in ["words.vsdx", "words.odg"] {
        let dir = Dir::new();
        let mut s = session(&dir, &LABELS);
        save_as(&dir, &mut s, name);
        let mut s = opened(&dir.path(name));
        let ids: Vec<u32> = [4usize, 6].iter().map(|at| shape(s.document().unwrap(), *at).id).collect();
        run(&mut s, "shape.set_text", json!({"id": ids[0], "text": "Data entry"}));
        run(&mut s, "shape.set_text", json!({"id": ids[1], "text": LONG}));
        run(&mut s, "file.save", json!({}));
        let doc = in_the_file(&dir, name);
        assert_eq!(blocks(&doc)[4].concat(), "", "{name}");
        assert_eq!(blocks(&doc)[6][0], ONE_WORD, "{name}");
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "edit.undo", json!({}));
        run(&mut s, "file.save", json!({}));
        is_said_in_the_file(&in_the_file(&dir, name), name);
    }
}

/// A width a person typed that reads as one of DiaCraft's comes back as the person's.
#[test]
fn a_width_a_person_typed_is_theirs_again_when_the_file_is_opened() {
    for name in ["words.vsdx", "words.odg"] {
        let dir = Dir::new();
        let mut s = session(&dir, &[(SEVERAL, ""), ("Data", "")]);
        let ids: Vec<u32> = (0..2).map(|at| shape(s.document().unwrap(), at).id).collect();
        for id in &ids {
            run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtWidth", "formula": "MAX(Width,2 in)"}));
        }
        save_as(&dir, &mut s, name);
        assert_eq!(said(&in_the_file(&dir, name), 1, "TxtWidth"), "MAX(MAX(Width,2 in),0 in)", "{name}");
        let read = opened(&dir.path(name));
        for at in 0..2 {
            assert_eq!(said(read.document().unwrap(), at, "TxtWidth"), "MAX(Width,2 in)", "{name}, {at}");
            assert!((number(read.document().unwrap(), at, "TxtWidth") - 2.0).abs() < 1e-9, "{name}, {at}");
        }
    }
}

/// A label's own formulas come back letter for letter from a file that holds a wider block for it: with their blanks, and `Width` alone, which reads as no cell does.
#[test]
fn a_labels_own_formulas_come_back_as_they_were_written() {
    const WORD: &str = "Donaudampfschifffahrtsgesellschaft";
    let several = format!("Data entry {WORD}");
    for name in ["words.vsdx", "words.odg"] {
        for (width, pin) in [("Width * 0.5+1 in", "TxtWidth * 0.5"), ("Width", "TxtWidth*0.5")] {
            let dir = Dir::new();
            // In the middle with a pin of their own, and at the left with none.
            let mut s = session(&dir, &[(WORD, ""), (&several, ""), (WORD, "align=left;"), (&several, "align=right;")]);
            let ids: Vec<u32> = (0..4).map(|at| shape(s.document().unwrap(), at).id).collect();
            for (at, id) in ids.iter().enumerate() {
                run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtWidth", "formula": width}));
                if at < 2 {
                    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtLocPinX", "formula": pin}));
                }
            }
            save_as(&dir, &mut s, name);
            let (file, read) = (in_the_file(&dir, name), opened(&dir.path(name)));
            for (doc, of) in [(s.document().unwrap(), "saved"), (read.document().unwrap(), "opened")] {
                for at in 0..4 {
                    assert_eq!(said(doc, at, "TxtWidth"), width, "{name}, label {at} of the drawing that was {of}");
                    if at < 2 {
                        assert_eq!(said(doc, at, "TxtLocPinX"), pin, "{name}, label {at} of the drawing that was {of}");
                    }
                }
            }
            for at in 0..4 {
                let wider = said(&file, at, "TxtWidth");
                let starts = if at % 2 == 0 { "IF(ISERR(" } else { "MAX(" };
                assert!(wider.starts_with(starts) && wider.contains(width), "{name}, label {at}: {wider}");
                assert!(number(&file, at, "TxtWidth") > 1.5, "{name}, label {at}");
            }
        }
    }
}

/// A pin that a person set in the block says where the block stands: it is left as it is, and so is the block.
#[test]
fn a_block_with_a_pin_of_a_persons_is_left_as_it_is() {
    let dir = Dir::new();
    let mut s = session(&dir, &[(LONG, "")]);
    let id = shape(s.document().unwrap(), 0).id;
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtLocPinX", "formula": "TxtWidth*0.25"}));
    save_as(&dir, &mut s, "words.vsdx");
    assert_eq!(blocks(&in_the_file(&dir, "words.vsdx"))[0], ["Width*1", "Width*0.5", "TxtWidth*0.25"]);
    // The pin stays theirs beside a width of theirs that reads as one of DiaCraft's.
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtWidth", "formula": "MAX(Width,2 in)"}));
    save_as(&dir, &mut s, "words.vsdx");
    assert_eq!(blocks(&in_the_file(&dir, "words.vsdx"))[0], ["MAX(MAX(Width,2 in),0 in)", "Width*0.5", "TxtWidth*0.25"]);
    assert_eq!(blocks(opened(&dir.path("words.vsdx")).document().unwrap())[0], ["MAX(Width,2 in)", "Width*0.5", "TxtWidth*0.25"]);
}

/// The least and the greatest `x` of the block of the shape at `at` on its page.
fn across(doc: &Document, at: usize) -> (f64, f64) {
    let page = doc.first_foreground_page().expect("a page").id;
    let block = text_block_place(doc, page, shape(doc, at).id).expect("a block");
    block.corners.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(least, most), corner| (least.min(corner.0), most.max(corner.0)))
}

#[test]
fn the_wider_block_of_a_flipped_shape_begins_or_ends_on_the_page_where_the_labels_own_does() {
    let dir = Dir::new();
    let mut s = session(&dir, &FLIPPED);
    save_as(&dir, &mut s, "flipped.vsdx");
    let (own, held) = (s.document().unwrap(), in_the_file(&dir, "flipped.vsdx"));
    // The share of the block, from its left on the page, that stays: the left edge for words at the left, the right edge for words at the right.
    for (at, share) in [(0, 0.0), (1, 1.0), (2, 0.0), (3, 0.0)] {
        let (was, now) = (across(own, at), across(&held, at));
        assert!(now.1 - now.0 > was.1 - was.0 + 0.1, "{at}: the block is wider: {was:?} {now:?}");
        let edge = |(least, most): (f64, f64)| least + share * (most - least);
        assert!((edge(now) - edge(was)).abs() < 1e-6, "{at}: {was:?} {now:?}");
    }
}

/// A master's larger text measures its instance again in the file: the block that was written for the smaller text grows.
#[test]
fn a_larger_master_text_gives_its_instance_a_wider_block_in_the_file() {
    let dir = Dir::new();
    let master = MasterBuilder::new().name("Box").shape(
        ShapeBuilder::new(1)
            .cell("Width", "0.6")
            .cell("Height", "0.3")
            .cell("PinX", "0.3")
            .cell("PinY", "0.15")
            .cell("LocPinX", "Width*0.5")
            .cell("LocPinY", "Height*0.5")
            .row_cell("Character", None, RowKey::Ix(0), "Font", "DejaVu Sans")
            .row_cell("Character", None, RowKey::Ix(0), "Size", "0.1666666666666667"),
    );
    let instance = ShapeBuilder::new(10)
        .master(1)
        .cell("PinX", "3")
        .cell("PinY", "5")
        .inh("Width", Some("0.6"))
        .inh("Height", Some("0.3"))
        .text(LONG)
        .row_cell("User", None, RowKey::name("DiaCraftWrap"), "Value", "1");
    let page = PageBuilder::new().cell("PageWidth", "8.5").cell("PageHeight", "11").shape(instance);
    let mut s = Session::with_test_document(DocBuilder::new().master(1, master).page(1, page).build()).unwrap();
    save_as(&dir, &mut s, "words.vsdx");
    let before = number(&in_the_file(&dir, "words.vsdx"), 0, "TxtWidth");
    let written = dir.read("words.vsdx");
    let mut s = opened(&dir.path("words.vsdx"));
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("words.vsdx"), written, "a save with no change writes the file's own bytes");
    let at = s.document().unwrap().masters.iter().position(|master| master.name.as_deref() == Some("Box")).expect("the master");
    s.edit("test: the master's text is larger", |doc| {
        let master = Arc::make_mut(doc.masters.get_mut(at).unwrap());
        let shape = Arc::make_mut(master.shapes.get_mut(0).unwrap());
        let size = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
        Arc::make_mut(&mut shape.sheet).set_cell(&size, Cell::constant(Value::from_text("0.3333333333333333"))).unwrap();
        Ok(())
    })
    .unwrap();
    run(&mut s, "file.save", json!({}));
    let after = number(&in_the_file(&dir, "words.vsdx"), 0, "TxtWidth");
    assert!(after > before + 0.05, "the block grows with the master's larger text: {before} -> {after}");
}

#[test]
fn saving_a_themed_ring_keeps_the_dark_letters_in_its_hole() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    let id = id_of(&run(&mut s, "shape.drop", json!({"master": "callouts.rounded-stamp", "stencil": "callouts", "page": 1, "x": 4.0, "y": 4.0})));
    run(&mut s, "shape.format", json!({"ids": [id], "fill": "#701010"}));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Ink"}));
    let colour = |doc: &Document| look_of(doc, 1, &[id]).unwrap().remove(0).color;
    let dark = Rgb(0x14, 0x23, 0x2b);
    assert_eq!(colour(s.document().unwrap()), dark, "letters over the paper in the hole");
    run(&mut s, "file.export", json!({"path": dir.path("ring.png"), "dpi": 96}));
    save_as(&dir, &mut s, "ring.vsdx");
    let file = in_the_file(&dir, "ring.vsdx");
    assert_eq!(colour(&as_another_program_reads(&file)), dark, "the colour said by the theme cells in the file");
    let mut back = opened(&dir.path("ring.vsdx"));
    run(&mut back, "file.export", json!({"path": dir.path("reopened.png"), "dpi": 96}));
    assert_eq!(dir.read("reopened.png"), dir.read("ring.png"), "the reopened drawing has the same picture");
}
