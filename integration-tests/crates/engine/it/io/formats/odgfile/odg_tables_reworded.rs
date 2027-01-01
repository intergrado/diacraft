//! **A `.vsdx` of a table that another program changed.** When only words changed, they are written into the table. Any other change makes it the group of shapes it shows, and the save says so.

use serde_json::{Value, json};

use super::odg_tables_apart::{open, save_as, square, tables_in};
use crate::io::formats::odgfile::odg_cross_fontname::{entry_text, with_entry};
use crate::run;
use crate::support::odg_build::Dir;

/// The part of a `.vsdx` that holds the shapes of its first page.
const PAGE: &str = concat!("vi", "sio", "/pages/page1.xml");

/// Where the words of the shape that says `word` begin in `page`.
fn words_of(page: &str, word: &str) -> usize {
    let said = page.match_indices("<Text").map(|(at, _)| at).find(|&at| page[at..].split("</Text>").next().is_some_and(|text| text.contains(word)));
    said.expect("the words of the cell")
}

/// `page` with `word` made `new` in the words of the shape that says it.
fn reworded(page: &str, word: &str, new: &str) -> String {
    let at = words_of(page, word);
    format!("{}{}", &page[..at], page[at..].replacen(word, new, 1))
}

/// `page` with a screentip on the shape that says `word`: a cell of it that says nothing of its look.
fn noted(page: &str, word: &str) -> String {
    let shape = page[..words_of(page, word)].rfind("<Shape ").expect("the shape");
    let inside = shape + page[shape..].find('>').expect("the end of the tag") + 1;
    format!("{}<Cell N=\"Comment\" V=\"note\"/>{}", &page[..inside], &page[inside..])
}

/// Saves the drawing of `shapes` as a `.vsdx`, changes its page as another program might, opens that and saves it as an `.odg`. → what the save answered and the parts of the file.
fn there_and_back(shapes: &str, change: impl FnOnce(&str) -> String) -> (Value, usize, String) {
    let dir = Dir::new();
    let (mut s, _) = open(&dir, shapes);
    save_as(&mut s, &dir, "t.vsdx");
    let vsdx = dir.read("t.vsdx");
    let changed = change(&entry_text(&vsdx, PAGE));
    std::fs::write(dir.path("w.vsdx"), with_entry(&vsdx, PAGE, changed.as_bytes())).expect("written");
    let mut again = crate::blank_session();
    run(&mut again, "file.open", json!({ "path": dir.path("w.vsdx") }));
    let saved = save_as(&mut again, &dir, "back.odg");
    let bytes = dir.read("back.odg");
    (saved, tables_in(&bytes), entry_text(&bytes, "content.xml"))
}

/// Whether the save says that a table is saved as a group.
fn says_group(saved: &Value) -> bool {
    let said = json!("1 table was changed by another program, and is saved as a group of shapes");
    saved["warnings"].as_array().is_some_and(|w| w.contains(&said))
}

#[test]
fn a_word_another_program_changed_in_a_vsdx_file_is_written_into_the_table() {
    let (saved, tables, content) = there_and_back(&square("black"), |page| reworded(page, "a1", "fig"));
    assert_eq!((tables, content.matches(">fig<").count(), content.matches(">a1<").count(), says_group(&saved)), (1, 1, 0, false), "{saved}");
}

#[test]
fn a_word_changed_in_a_table_with_merged_cells_is_written_into_the_table() {
    let cell = |word: &str| format!("<table:table-cell table:style-name=\"black\"><text:p>{word}</text:p></table:table-cell>");
    let over_two = cell("a1").replace("table:style-name=\"black\"", "table:style-name=\"black\" table:number-columns-spanned=\"2\"");
    let square = square("black");
    let merged = square.replace(&format!("{}{}", cell("a1"), cell("b1")), &format!("{over_two}<table:covered-table-cell/>"));
    assert_ne!(merged, square, "the first row is one cell");
    let (saved, tables, content) = there_and_back(&merged, |page| reworded(page, "a1", "fig"));
    let kept = content.matches("table:number-columns-spanned=\"2\"").count();
    assert_eq!((tables, content.matches(">fig<").count(), kept), (1, 1, 1), "{saved} {content}");
}

#[test]
fn a_tab_another_program_typed_in_a_vsdx_file_is_written_into_the_table() {
    let (saved, tables, content) = there_and_back(&square("black"), |page| reworded(page, "a1", "a\t1"));
    assert_eq!((tables, content.matches("a<text:tab/>1").count()), (1, 1), "{saved} {content}");
}

#[test]
fn a_word_and_a_cell_another_program_changed_make_the_table_a_group() {
    let (saved, tables, content) = there_and_back(&square("black"), |page| noted(&reworded(page, "a1", "fig"), "fig"));
    assert_eq!((tables, content.matches(">fig<").count(), says_group(&saved)), (0, 1, true), "{saved}");
}

#[test]
fn a_run_or_a_field_another_program_put_in_words_makes_the_table_a_group() {
    for new in ["a<cp IX=\"1\"/>1", "a1<fld IX=\"0\">7</fld>"] {
        let (saved, tables, _) = there_and_back(&square("black"), |page| reworded(page, "a1", new));
        assert_eq!((tables, says_group(&saved)), (0, true), "{new}: {saved}");
    }
}
