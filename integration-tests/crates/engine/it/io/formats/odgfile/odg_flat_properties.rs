//! The title and the properties of a flat OpenDocument drawing (`.fodg`), typed in DiaCraft and saved into the file, and the words of the changes
//! that a flat file has no place for.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_reopens_as_saved, assert_saves_again_as_no_edit, four, refused, save, shift};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{DRAWING, Dir};

const NAME: &str = "plan.fodg";

/// The flat drawing of four shapes, its `office:meta` holding `fields` after the generator, opened from a file.
fn flat_with(dir: &Dir, fields: &str) -> Session {
    opened(&dir.write(NAME, four().meta(fields).flat_xml(DRAWING).as_bytes()))
}

fn text(dir: &Dir) -> String {
    String::from_utf8(dir.read(NAME)).unwrap()
}

/// The properties of the file, as a session of its own reads them.
fn in_the_file(dir: &Dir) -> Value {
    run(&mut opened(&dir.path(NAME)), "document.properties", json!({}))
}

/// Saves, and asserts that the save left nothing out and the drawing is saved.
fn save_whole(s: &mut Session) {
    let saved = save(s);
    assert_eq!((&saved["edited"], &saved["form"], &saved["dirty"]), (&json!(true), &json!("flat"), &json!(false)), "{saved}");
    assert_eq!(saved["warnings"], json!([]), "{saved}");
    assert!(!s.is_dirty());
}

#[test]
fn a_title_and_the_properties_typed_in_a_flat_drawing_are_in_its_file() {
    let dir = Dir::new();
    let mut s = flat_with(&dir, "<dc:title>Old</dc:title>");
    let before = text(&dir);
    let typed = json!({
        "title": "Road plan", "subject": "Roads", "author": "A. Planner", "manager": "M. Lead", "company": "Local Works", "category": "Plans",
        "keywords": "road, plan", "comments": "First draft",
        "custom": [{"name": "Client", "type": "text", "value": "Ann"}, {"name": "Checked", "type": "yes_no", "value": "true"}],
    });
    run(&mut s, "document.set_properties", typed.clone());
    save_whole(&mut s);
    let file = in_the_file(&dir);
    for key in ["title", "subject", "author", "manager", "company", "category", "keywords", "comments"] {
        assert_eq!(file[key], typed[key], "{key}");
    }
    for (at, custom) in typed["custom"].as_array().unwrap().iter().enumerate() {
        for key in ["name", "type", "value"] {
            assert_eq!(file["custom"][at][key], custom[key], "{file}");
        }
    }
    // DiaCraft's element at the end holds what office:meta has no place for: the custom properties with their own types.
    let after = text(&dir);
    let (drawing, element) = after.rsplit_once("</office:body>").unwrap();
    assert!(element.contains("<diacraft:document "), "{element}");
    let rest = |text: &str| text.split_once("</office:meta>").unwrap().1.to_owned();
    assert_eq!(rest(drawing), rest(before.rsplit_once("</office:body>").unwrap().0), "the drawing after office:meta keeps its bytes");
    assert_saves_again_as_no_edit(&dir, &mut s, NAME);
}

#[test]
fn a_property_taken_back_and_one_changed_are_saved_too() {
    let dir = Dir::new();
    let mut s = flat_with(&dir, r#"<dc:title>Old</dc:title><meta:user-defined meta:name="Client" meta:value-type="string">Ann</meta:user-defined>"#);
    run(&mut s, "document.set_properties", json!({"title": "New", "custom": [{"index": 0, "name": "Client", "type": "text", "value": "Zoe"}]}));
    save_whole(&mut s);
    assert_eq!((&in_the_file(&dir)["title"], &in_the_file(&dir)["custom"][0]["value"]), (&json!("New"), &json!("Zoe")));
    run(&mut s, "edit.undo", json!({}));
    save_whole(&mut s);
    assert_eq!((&in_the_file(&dir)["title"], &in_the_file(&dir)["custom"][0]["value"]), (&json!("Old"), &json!("Ann")));
    run(&mut s, "document.set_properties", json!({"title": "", "custom": [{"index": 0, "remove": true}]}));
    save_whole(&mut s);
    let file = in_the_file(&dir);
    assert_eq!((&file["title"], &file["custom_total"]), (&json!(""), &json!(0)), "{file}");
    assert_saves_again_as_no_edit(&dir, &mut s, NAME);
}

#[test]
fn a_flat_drawing_with_no_office_meta_is_given_one() {
    let dir = Dir::new();
    let xml = four().flat_xml(DRAWING);
    let (head, tail) = (xml.split_once("<office:meta>").unwrap().0, xml.split_once("</office:meta>").unwrap().1);
    let mut s = opened(&dir.write(NAME, format!("{head}{tail}").as_bytes()));
    run(&mut s, "document.set_properties", json!({"title": "Road plan"}));
    save_whole(&mut s);
    assert_eq!(in_the_file(&dir)["title"], "Road plan");
    let after = text(&dir);
    assert!(after.starts_with(&format!("{head}<office:meta><meta:generator>DiaCraft/")) && after.ends_with(tail), "{after}");
    assert_saves_again_as_no_edit(&dir, &mut s, NAME);
}

#[test]
fn what_another_program_put_in_office_meta_stays_with_the_new_title() {
    let dir = Dir::new();
    let kept = [
        r#"<ext:review ext:state="open"><ext:by>Zoe</ext:by></ext:review>"#,
        "<!-- checked twice -->",
        "<meta:editing-cycles>7</meta:editing-cycles>",
    ];
    let mut s = flat_with(&dir, &format!("<dc:title>Old</dc:title>{}", kept.concat()));
    run(&mut s, "document.set_properties", json!({"title": "New"}));
    save_whole(&mut s);
    let after = text(&dir);
    assert!(after.contains("<dc:title>New</dc:title>"), "{after}");
    assert!(kept.iter().map(|node| after.find(node)).is_sorted_by(|a, b| a.is_some() && a < b), "{after}");
    assert_saves_again_as_no_edit(&dir, &mut s, NAME);
}

#[test]
fn a_moved_shape_and_a_new_title_are_saved_together() {
    let dir = Dir::new();
    let mut s = flat_with(&dir, "");
    shift(&mut s, "A", 1.0, 0.5);
    run(&mut s, "document.set_properties", json!({"title": "Moved"}));
    save_whole(&mut s);
    assert_eq!(in_the_file(&dir)["title"], "Moved");
    assert_reopens_as_saved(&dir, &mut s, NAME, 0);
    assert_saves_again_as_no_edit(&dir, &mut s, NAME);
}

#[test]
fn the_language_of_a_flat_drawing_is_saved_as_its_other_properties_are() {
    let dir = Dir::new();
    let mut s = flat_with(&dir, "");
    run(&mut s, "document.language", json!({"language": "pt-BR"}));
    save_whole(&mut s);
    assert_eq!(run(&mut opened(&dir.path(NAME)), "language.at", json!({}))["document"]["language"], "pt-BR");
    assert_saves_again_as_no_edit(&dir, &mut s, NAME);
}

/// A change that a flat file has no place for is refused by its name, with the way out whole after it, and nothing is written.
#[test]
fn a_change_a_flat_file_has_no_place_for_is_refused_by_its_name() {
    let unread = r#"<office:meta xml:id="m">"#;
    let cases = [
        ("theme.apply", json!({"theme": "tidepool"}), "<office:meta>", "(a theme)"),
        ("document.set_properties", json!({"title": "New"}), unread, "the title or the properties"),
    ];
    for (command, params, meta, name) in cases {
        let dir = Dir::new();
        let xml = four().flat_xml(DRAWING).replacen("<office:meta>", meta, 1);
        let mut s = opened(&dir.write(NAME, xml.as_bytes()));
        run(&mut s, command, params);
        let words = refused(&mut s);
        assert!(words.contains(name), "{command}: {words}");
        assert!(words.contains("Undo the change (edit.undo) to save") && words.ends_with("saved only as a flat file by Save."), "{command}: {words}");
        assert_eq!(text(&dir), xml, "{command}: nothing is written");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(save(&mut s)["edited"], false, "{command}: taken back, there is nothing to save");
    }
}
