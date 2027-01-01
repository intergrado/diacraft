//! The numbers of the styles of a drawing and of its file: 1 to 4 are of the names Text Only, None, Normal and Guide, 6 is of Theme, and any other style is
//! numbered from 7, since the program that opens a VSDX file names the styles 1 to 3 itself.

use diacraft_doc::{Document, Links};
use diacraft_engine::Session;
use diacraft_engine::theme::theme_style_id;
use serde_json::{Value, json};

use super::own_style::{drawn, give, links, weight};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

/// The number and the name of each style after the root, in the order of the drawing.
pub(super) fn numbers(d: &Document) -> Vec<(u32, String)> {
    d.styles.iter().skip(1).map(|style| (style.id, style.name_u.as_deref().unwrap_or_default().to_owned())).collect()
}

pub(super) fn named(held: &[(u32, &str)]) -> Vec<(u32, String)> {
    held.iter().map(|(id, name)| (*id, (*name).to_owned())).collect()
}

pub(super) fn all(style: u32) -> Links {
    Links { line: Some(style), fill: Some(style), text: Some(style) }
}

/// The three styles Own 1 to Own 3 with lines of 2, 4 and 6 pt, and Loud based on the first.
pub(super) fn own_styles(s: &mut Session) -> [u32; 4] {
    let [one, two, three] =
        [1, 2, 3].map(|n| id_of(&run(s, "style.add", json!({ "name": format!("Own {n}"), "shape_format": { "weight": 2.0 * f64::from(n) } }))));
    [one, two, three, id_of(&run(s, "style.add", json!({ "name": "Loud", "based_on": one })))]
}

pub(super) fn saved(s: &mut Session, dir: &Dir, name: &str) -> Value {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    // (A `.diacraft` file is the drawing itself, and nothing is checked.)
    assert!(saved["checked"].is_null() || saved["checked"]["classes"] == json!([]), "{name}: {saved}");
    saved
}

#[test]
fn the_styles_of_a_person_are_numbered_from_seven_in_a_new_drawing_and_in_each_kind_of_file() {
    let dir = Dir::new();
    let mut s = pinned();
    let shape = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] })));
    assert_eq!(own_styles(&mut s), [7, 8, 9, 10]);
    give(&mut s, 9, &[shape], false);
    let picture = drawn(doc(&s));
    for name in ["own.vsdx", "own.vsdm", "own.vstx", "own.vssx", "own.diacraft", "own.odg"] {
        saved(&mut s, &dir, name);
        let read = opened(&dir.path(name));
        let d = doc(&read);
        assert_eq!(numbers(d), named(&[(7, "Own 1"), (8, "Own 2"), (9, "Own 3"), (10, "Loud")]), "{name}");
        assert_eq!(d.style(10).unwrap().sheet.links, all(7), "{name}");
        // (A new `.odg` says the look of a person's style on the shape itself, for other programs.)
        if !name.ends_with(".odg") {
            assert_eq!(links(d, shape), all(9), "{name}");
        }
        assert_eq!(weight(d, shape), 6.0, "{name}");
        assert!(drawn(d) == picture, "{name}: the picture");
    }
}

#[test]
fn the_style_of_a_theme_has_the_number_six() {
    let form = named(&[(6, "Theme"), (3, "Normal"), (1, "Text Only"), (2, "None")]);
    let dir = Dir::new();
    let mut s = pinned();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let shape = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] })));
    assert_eq!(theme_style_id(doc(&s)), Some(6));
    assert_eq!(links(doc(&s), shape), all(6));
    let picture = drawn(doc(&s));
    for name in ["themed.vsdx", "themed.diacraft", "themed.odg"] {
        saved(&mut s, &dir, name);
        let read = opened(&dir.path(name));
        assert_eq!((numbers(doc(&read)), links(doc(&read), shape)), (form.clone(), all(6)), "{name}");
        assert!(drawn(doc(&read)) == picture, "{name}: the picture");
    }
}

/// The styles of an `.odg` are numbered by their places when it is opened. One made then is not at the place of its number, and the file says the number: it is saved into, again and again.
#[test]
fn a_style_made_in_the_drawing_of_an_odg_keeps_its_number_in_the_file() {
    let dir = Dir::new();
    let mut s = pinned();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    saved(&mut s, &dir, "plain.odg");
    let mut read = opened(&dir.path("plain.odg"));
    let held = numbers(doc(&read));
    let one = id_of(&run(&mut read, "style.add", json!({ "name": "Own 1", "shape_format": { "weight": 6.0 } })));
    assert_eq!((held.len(), one), (0, 7));
    give(&mut read, one, &[shape], false);
    let file_saved = run(&mut read, "file.save", json!({}));
    assert_eq!(file_saved["checked"]["classes"], json!([]), "{file_saved}");
    run(&mut read, "theme.apply", json!({ "theme": "tidepool" }));
    let picture = drawn(doc(&read));
    let file_saved = run(&mut read, "file.save", json!({}));
    assert_eq!(file_saved["checked"]["classes"], json!([]), "{file_saved}");
    let again = opened(&dir.path("plain.odg"));
    assert_eq!(numbers(doc(&again)), named(&[(7, "Own 1"), (6, "Theme"), (3, "Normal"), (1, "Text Only"), (2, "None")]));
    assert_eq!((links(doc(&again), shape), weight(doc(&again), shape)), (all(7), 6.0));
    assert!(drawn(doc(&again)) == picture, "the picture");
}
