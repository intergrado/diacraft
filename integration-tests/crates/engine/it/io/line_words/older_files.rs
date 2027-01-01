//! A file whose connectors hold the block of an older program: it is read and written as it is until a page of it is edited, and then the connectors of that page go by their words.

use serde_json::json;

use super::*;
use crate::support::native_common::opened;
use crate::support::sheet_files_world::parts_of;

/// A file with a connector on each of two pages, written with the cells that the drawing holds.
fn older_file(dir: &Dir) {
    let mut s = joined_before(WAYS[5].1, "Yes");
    run(&mut s, "page.add", json!({ "name": "Second" }));
    let line = join(&mut s, 2, WAYS[3].1, "No");
    for (cell, formula) in [("TxtWidth", "Width*1"), ("TxtHeight", "Height*1")] {
        run(&mut s, "sheet.set_cell", json!({ "id": line, "page": 2, "cell": cell, "formula": formula }));
    }
    dir.write("old.vsdx", &diacraft_vsdx::write(s.document().unwrap(), None).unwrap());
    let file = in_the_file(dir, "old.vsdx");
    assert_eq!((said(&file, LINE, "TxtWidth"), said_on(&file, 2, line, "TxtWidth")), ("Width*1".into(), "Width*1".into()));
}

#[test]
fn a_save_with_no_edit_writes_the_bytes_of_the_file() {
    let dir = Dir::new();
    older_file(&dir);
    let old = dir.read("old.vsdx");
    let mut s = opened(&dir.path("old.vsdx"));
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("old.vsdx"), old);
}

#[test]
fn an_edited_page_has_the_new_block_and_the_other_page_keeps_its_bytes() {
    let dir = Dir::new();
    older_file(&dir);
    let before = parts_of(&dir.read("old.vsdx"));
    let mut s = opened(&dir.path("old.vsdx"));
    run(&mut s, "shape.move", json!({ "ids": [2], "page": 1, "dx": 0.5, "dy": 0.25 }));
    run(&mut s, "file.save", json!({}));
    let file = in_the_file(&dir, "old.vsdx");
    assert!(goes_by_the_words(&said(&file, LINE, "TxtWidth")), "{}", said(&file, LINE, "TxtWidth"));
    assert_eq!((said(&file, LINE, "TxtHeight"), said(&file, LINE, "TxtAngle")), ("TEXTHEIGHT(TheText,TxtWidth)".into(), UPRIGHT.into()));
    let after = parts_of(&dir.read("old.vsdx"));
    assert_eq!(after["/visio/pages/page2.xml"], before["/visio/pages/page2.xml"], "the page that nobody touched");
    assert_ne!(after["/visio/pages/page1.xml"], before["/visio/pages/page1.xml"]);
}

#[test]
fn a_save_as_gives_every_page_the_new_block() {
    let dir = Dir::new();
    older_file(&dir);
    let mut s = opened(&dir.path("old.vsdx"));
    save_as(&dir, &mut s, "new.vsdx");
    let file = in_the_file(&dir, "new.vsdx");
    for (page, shape) in [(1, LINE), (2, LINE)] {
        assert!(goes_by_the_words(&said_on(&file, page, shape, "TxtWidth")), "page {page}: {}", said_on(&file, page, shape, "TxtWidth"));
    }
}

#[test]
fn a_file_with_the_new_block_is_written_again_as_it_is() {
    let dir = Dir::new();
    let mut s = joined_before(WAYS[5].1, "Yes");
    run(&mut s, "page.add", json!({ "name": "Second" }));
    join(&mut s, 2, WAYS[3].1, "No");
    save_as(&dir, &mut s, "a.vsdx");
    let first = dir.read("a.vsdx");
    // In the session that wrote it, and in one that opened it.
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.vsdx"), first, "saved again");
    let mut again = opened(&dir.path("a.vsdx"));
    run(&mut again, "file.save", json!({}));
    assert_eq!(dir.read("a.vsdx"), first, "opened and saved");
    // An edit of the first page leaves the second as it is, whose connector was written with the block.
    run(&mut again, "shape.move", json!({ "ids": [2], "page": 1, "dx": 0.5, "dy": 0.25 }));
    run(&mut again, "file.save", json!({}));
    let (before, after) = (parts_of(&first), parts_of(&dir.read("a.vsdx")));
    assert_eq!(after["/visio/pages/page2.xml"], before["/visio/pages/page2.xml"]);
    let file = in_the_file(&dir, "a.vsdx");
    assert!(goes_by_the_words(&said(&file, LINE, "TxtWidth")) && has_a_row(&file, 1, LINE));
}
