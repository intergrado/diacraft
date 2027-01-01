//! **A table of an `.odg` written to other formats.** A `.vsdx`, `.drawio`, `.svg` or `.pdf` shows the cells, lines and words, and a `.vsdx` another program changed opens as the group it is.

use diacraft_doc::ShapeType;
use serde_json::json;

use super::odg_tables_apart::{every, has_line, named, open, save_as, saying, square, tables_in, words};
use crate::draw::copy::clip_picture::{readback, svg_root, words_of};
use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::run;
use crate::support::odg_build::Dir;

#[test]
fn a_vsdx_file_shows_the_cells_and_words_of_a_table_and_says_of_no_table_that_it_is_a_picture() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &square("black"));
    let saved = save_as(&mut s, &dir, "t.vsdx");
    let warnings = saved["warnings"].as_array().cloned().unwrap_or_default();
    assert!(!warnings.iter().any(|w| w.as_str().is_some_and(|w| w.contains("table"))), "{saved}");
    let page = entry_text(&dir.read("t.vsdx"), concat!("vi", "sio", "/pages/page1.xml"));
    for word in ["a1", "b1", "a2", "b2"] {
        assert!(page.contains(word), "{word}: {page}");
    }
}

/// `page` with the `Width` of the shape that says `word` made 9, as another program might.
pub(super) fn widened(page: &str, word: &str) -> String {
    let said = page.match_indices("<Text").map(|(at, _)| at).find(|&at| page[at..].split("</Text>").next().is_some_and(|text| text.contains(word)));
    let shape = page[..said.expect("the words of the cell")].rfind("<Shape ").expect("the shape");
    let cell = shape + page[shape..].find("N=\"Width\"").expect("the width");
    let value = cell + page[cell..].find("V=\"").expect("its value") + "V=\"".len();
    let end = value + page[value..].find('"').expect("the end of the value");
    format!("{}9{}", &page[..value], &page[end..])
}

#[test]
fn a_vsdx_file_with_a_cell_another_program_widened_opens_as_a_group_with_its_words() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &square("black"));
    save_as(&mut s, &dir, "t.vsdx");
    let part = concat!("vi", "sio", "/pages/page1.xml");
    let vsdx = dir.read("t.vsdx");
    let changed = widened(&entry_text(&vsdx, part), "a1");
    std::fs::write(dir.path("w.vsdx"), with_entry(&vsdx, part, changed.as_bytes())).expect("written");
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("w.vsdx") }));
    let group = named(&again, "T");
    assert_eq!((group.kind.clone(), group.children.len()), (ShapeType::Group, 5));
    assert_eq!(words(&saying(&again, "a1")), "a1");
    let saved = save_as(&mut again, &dir, "back.odg");
    assert_eq!(tables_in(&dir.read("back.odg")), 0, "it is no table any more");
    let said = json!("1 table was changed by another program, and is saved as a group of shapes");
    assert!(saved["warnings"].as_array().is_some_and(|w| w.contains(&said)), "{saved}");
}

#[test]
fn a_drawio_file_shows_the_cells_lines_and_words_of_a_table() {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &square("black"));
    save_as(&mut s, &dir, "t.drawio");
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("t.drawio") }));
    for word in ["a1", "b1", "a2", "b2"] {
        assert_eq!(words(&saying(&again, word)), word);
    }
    let lines = every(&again).into_iter().filter(|shape| has_line(shape) && words(shape).is_empty() && shape.kind != ShapeType::Group).count();
    assert!(lines > 0, "the lines of the table are a shape of their own: {:?}", every(&again));
}

#[test]
fn the_words_and_lines_of_a_table_are_in_an_svg_and_a_pdf_picture() {
    diacraft_engine::measure::use_bundled_fonts();
    let dir = Dir::new();
    let (mut s, _) = open(&dir, &square("black"));
    run(&mut s, "file.export", json!({ "path": dir.path("t.svg") }));
    let svg = dir.read("t.svg");
    let shown = words_of(&svg_root(&svg));
    let pdf = {
        run(&mut s, "file.export", json!({ "path": dir.path("t.pdf") }));
        dir.read("t.pdf")
    };
    let seen = readback::read(&pdf);
    for word in ["a1", "b1", "a2", "b2"] {
        assert!(shown.contains(word), "{word}: {shown}");
        assert!(seen.text().contains(word), "{word}: {}", seen.text());
    }
    assert!(seen.paths.iter().any(|path| path.stroked), "the lines are drawn");
    let svg = String::from_utf8(svg).expect("text");
    assert!(svg.contains("stroke=\"#000000\""), "the lines are drawn: {svg}");
}
