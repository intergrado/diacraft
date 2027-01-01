//! The picture beside a table, which other programs show in its place: it goes when a save writes other words into a cell, because it shows the words the table had,
//! and it is back once an undo gave the table those words again.

use super::*;
use crate::io::formats::odgfile::odg_table_join::set_text as type_in;
use crate::io::formats::odgfile::odg_table_words::{PREVIEW, drawing, frame, image, one_table, open_table, plain_table};
use crate::support::odg_build::{content_of, part_bytes, part_names};

/// How many images the file has, and how many entries for the picture.
fn pictures(file: &[u8]) -> (usize, usize) {
    (content_of(file).matches("<draw:image ").count(), part_names(file).iter().filter(|name| name.starts_with("Pictures/")).count())
}

/// Each edit of a table that an undo takes back leaves its picture: the words of a cell, their look, a table that goes and one that moves.
#[test]
fn the_picture_of_a_table_is_back_with_its_words() {
    let title = format!("{}<svg:title>Tides</svg:title>", image());
    let titled = frame("T", 9.0, "2cm", &plain_table()).replace(&image(), &title);
    for (what, file) in [("a table", one_table(&plain_table())), ("a table with a title", drawing(&titled))] {
        for edit in ["words", "bold", "gone", "moved"] {
            let what = format!("{what}, {edit}");
            let dir = Dir::new();
            let mut s = open_table(&dir, &file);
            let id = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().id;
            let cell = s.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap().children.get(0).unwrap().id;
            match edit {
                "words" => type_in(&mut s, "T", (0, 0), "apple"),
                "bold" => drop(run(&mut s, "text.format", json!({ "ids": [cell], "bold": true }))),
                "gone" => drop(run(&mut s, "shape.delete", json!({ "ids": [id] }))),
                _ => drop(run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": 0.5 }))),
            }
            for turn in ["edit.undo", "edit.redo", "edit.undo"] {
                save(&mut s);
                let count = if edit == "moved" { (1, 1) } else { (0, 0) };
                assert_eq!(pictures(&dir.read("t.odg")), if turn == "edit.redo" { (1, 1) } else { count }, "{what}, before {turn}");
                run(&mut s, turn, json!({}));
            }
            assert_eq!(save(&mut s)["warnings"], json!([]), "{what}");
            let bytes = dir.read("t.odg");
            assert_eq!(part_bytes(&bytes, PREVIEW).as_deref(), Some(&b"VCLMTF-preview"[..]), "{what}: {}", content_of(&bytes));
            let frame = Parts::of(&bytes).said("draw:frame");
            // (A table that was taken out has a graphic style of its own when it is back, with the look it had.)
            if edit != "gone" {
                assert_eq!(frame, Parts::of(&file.bytes()).said("draw:frame"), "{what}");
            }
            assert_eq!(pictures(&bytes), (1, 1), "{what}: {}", content_of(&bytes));
            assert_saves_again_as_no_edit(&dir, &mut s, "t.odg");
        }
    }
}

/// While one cell still has other words, the picture shows a table that is not there.
#[test]
fn a_table_that_has_some_of_its_words_again_has_no_picture() {
    let dir = Dir::new();
    let mut s = open_table(&dir, &one_table(&plain_table()));
    type_in(&mut s, "T", (0, 0), "apple");
    type_in(&mut s, "T", (1, 1), "plum");
    save(&mut s);
    for expected in [(0, 0), (1, 1)] {
        run(&mut s, "edit.undo", json!({}));
        save(&mut s);
        assert_eq!(pictures(&dir.read("t.odg")), expected);
        assert_saves_again_as_no_edit(&dir, &mut s, "t.odg");
    }
    // The first words typed again are an edit like another: nothing says that the picture is theirs.
    type_in(&mut s, "T", (0, 0), "apple");
    save(&mut s);
    type_in(&mut s, "T", (0, 0), "a1");
    save(&mut s);
    assert_eq!(pictures(&dir.read("t.odg")), (0, 0));
}

/// Two tables that share a picture: each has it again when its own words are back, the second as an entry of its own, as every picture that comes into a file which has one like it.
#[test]
fn two_tables_with_one_picture_have_it_each_again() {
    let dir = Dir::new();
    let shapes = frame("T", 9.0, "2cm", &plain_table()) + &frame("U", 15.0, "2cm", &plain_table());
    let mut s = open_table(&dir, &drawing(&shapes));
    type_in(&mut s, "T", (0, 0), "apple");
    type_in(&mut s, "U", (0, 0), "plum");
    for images in 0..=2 {
        save(&mut s);
        assert_eq!(pictures(&dir.read("t.odg")), (images, images), "{}", content_of(&dir.read("t.odg")));
        assert_saves_again_as_no_edit(&dir, &mut s, "t.odg");
        if images < 2 {
            run(&mut s, "edit.undo", json!({}));
        }
    }
}

/// A flat drawing holds the picture in its markup.
#[test]
fn the_picture_of_a_table_of_a_flat_drawing_is_back() {
    let inside = "<draw:image draw:mime-type=\"image/x-vclgraphic\"><office:binary-data>VkNMTVRG</office:binary-data></draw:image>";
    let text = drawing(&frame("T", 9.0, "2cm", &plain_table())).flat_xml("application/vnd.oasis.opendocument.graphics").replace(&image(), inside);
    let dir = Dir::new();
    diacraft_engine::measure::use_bundled_fonts();
    let mut s = open_bytes_in(&dir, "t.fodg", text.as_bytes());
    type_in(&mut s, "T", (0, 0), "apple");
    let images = |dir: &Dir| String::from_utf8(dir.read("t.fodg")).unwrap().matches("VkNMTVRG").count();
    save(&mut s);
    assert_eq!(images(&dir), 0);
    run(&mut s, "edit.undo", json!({}));
    save(&mut s);
    assert_eq!(images(&dir), 1);
    assert_saves_again_as_no_edit(&dir, &mut s, "t.fodg");
}
