//! **What other programs show of the words of a shape**: the value that a cell of a run has from the theme is in the markup in every shape, and a save that writes a format no `.odg` says names it.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_save_after_save::normal_shape;
use crate::io::formats::odgfile::odg_theme_look::{of_another_vsdx, save_as, shapes, shown, with_the_look};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of};

/// The words of the warning.
const PLAIN: &str = "a format that an .odg cannot say";

/// How many of the warnings of `said` name words that other programs show otherwise.
fn warned(said: &Value) -> usize {
    said["warnings"].as_array().map_or(0, |words| words.iter().filter_map(Value::as_str).filter(|words| words.contains(PLAIN)).count())
}

/// Saves the drawing into its file (`as_new` is none) or as the file `as_new`, asserts that nothing is lost, and gives the answer.
fn save(s: &mut Session, dir: &Dir, as_new: Option<&str>) -> Value {
    let Some(name) = as_new else {
        let said = run(s, "file.save", json!({}));
        assert_eq!(said["checked"]["classes"], json!([]), "{said}");
        with_the_look(&said);
        return said;
    };
    save_as(s, dir, name)
}

/// **A part of a text formatted alone keeps the theme's color in the markup, in a shape that follows the theme by a style of its own** (`Normal`, based on `Theme`): the row of the rest holds the word for the
/// theme's value, which the markup says as what it shows. The word comes back, after a format, an undo and another theme too. (The markup said no color, and other programs showed the words black.)
#[test]
fn the_color_of_the_theme_is_on_the_words_of_a_shape_of_a_style_based_on_the_theme() {
    for as_new in [false, true] {
        let dir = Dir::new();
        let mut s = normal_shape(&dir, "");
        run(&mut s, "shape.set_text", json!({ "page": 1, "id": 1, "text": "Hello words" }));
        run(&mut s, "text.format", json!({ "ids": [1], "start": 0, "end": 5, "underline": true }));
        save_as(&mut s, &dir, "0.odg");
        let mut s = opened(&dir.path("0.odg"));
        let words = |s: &Session| {
            let shape = shapes(s.document().unwrap())[0].clone();
            let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Character");
            rows.flat_map(|section| section.rows.iter().map(|row| row.cells.get("Color").cloned()).collect::<Vec<_>>()).collect::<Vec<_>>()
        };
        for (at, (command, params)) in [
            ("text.format", json!({ "ids": [1], "start": 6, "end": 11, "bold": true })),
            ("edit.undo", json!({})),
            ("theme.apply", json!({ "theme": "cinderglow", "variant": 2 })),
        ]
        .into_iter()
        .enumerate()
        {
            let what = format!("{command}, each save a new file: {as_new}");
            run(&mut s, command, params);
            let name = if as_new { format!("{}.odg", at + 1) } else { "0.odg".to_owned() };
            let said = save(&mut s, &dir, as_new.then_some(name.as_str()));
            assert_eq!(warned(&said), 0, "{what}: other programs show the words as they are: {said}");
            let color = shown(&mut s)[0]["color"].as_str().unwrap().to_owned();
            assert!(content_of(&dir.read(&name)).contains(&format!("fo:color=\"{color}\"")), "{what}: {color}");
            let mut back = opened(&dir.path(&name));
            assert_eq!(shown(&mut back)[0]["color"], color, "{what}");
            assert_eq!(words(&back), words(&s), "{what}: the word for the theme's value comes back");
        }
    }
}

/// **A save that writes words with a format that no `.odg` says names it**, once for the drawing, in a new file and in the file itself: a transparency of a color that is no share from 0 to 1. DiaCraft reads it back with the
/// same value, and other programs show the words without it. A share is in the markup, a transparency of 0 shows as it is, and a save that writes no words names nothing.
#[test]
fn a_format_that_no_odg_says_is_named_by_the_save_that_writes_it() {
    for (transparency, named) in [("1.5", 1), ("0.25", 0), ("0", 0)] {
        let rows = format!("<Section N=\"Character\"><Row IX=\"0\"><Cell N=\"ColorTrans\" V=\"{transparency}\"/></Row></Section>");
        let text = format!("{rows}<Text><cp IX=\"0\"/>Hello</Text>");
        let dir = Dir::new();
        let mut s = of_another_vsdx(&dir, &[("<Text>Hello</Text>", &text)]);
        assert_eq!(warned(&save_as(&mut s, &dir, "0.odg")), named, "{transparency}: a new file");
        let mut s = opened(&dir.path("0.odg"));
        let held = |s: &Session| {
            let shape = shapes(s.document().unwrap())[0].clone();
            let rows = shape.sheet.sections.iter().flat_map(|section| section.rows.iter().cloned().collect::<Vec<_>>());
            rows.filter_map(|row| row.cells.get("ColorTrans").and_then(|cell| cell.value.clone())).collect::<Vec<_>>()
        };
        let was = held(&s);
        assert_eq!(was.len(), 1, "{transparency}: DiaCraft reads it back");
        for as_new in [None, Some("1.odg")] {
            run(&mut s, "text.format", json!({ "ids": [1], "italic": as_new.is_none() }));
            assert_eq!(warned(&save(&mut s, &dir, as_new)), named, "{transparency}, {as_new:?}: the words are written");
            assert_eq!(held(&opened(&dir.path(as_new.unwrap_or("0.odg")))), was, "{transparency}, {as_new:?}: and read back");
        }
        run(&mut s, "shape.format", json!({ "ids": [1], "line": "#ff0000" }));
        assert_eq!(warned(&save(&mut s, &dir, None)), 0, "{transparency}: no words are written");
    }
}

/// **Words that are hidden are shown by no program**, so a save names no format of theirs: in a new file, and in the file itself. (The shape at 5 inches says "Own", and has both the cell that hides
/// and the format.) The same words are named where they are shown.
#[test]
fn a_format_of_hidden_words_is_not_named() {
    let rows = "<Section N=\"Character\"><Row IX=\"0\"><Cell N=\"ColorTrans\" V=\"1.5\"/></Row></Section><Text><cp IX=\"0\"/>Own</Text>";
    let hidden = ("<Cell N=\"PinX\" V=\"5\"", "<Cell N=\"HideText\" V=\"1\"/><Cell N=\"PinX\" V=\"5\"");
    for (changes, named) in [(vec![hidden, ("<Text>Own</Text>", rows)], 0), (vec![("<Text>Own</Text>", rows)], 1)] {
        let dir = Dir::new();
        let mut s = of_another_vsdx(&dir, &changes);
        assert_eq!(warned(&save_as(&mut s, &dir, "0.odg")), named, "a new file");
        let mut s = opened(&dir.path("0.odg"));
        run(&mut s, "text.format", json!({ "ids": [2], "italic": true }));
        assert_eq!(warned(&save(&mut s, &dir, None)), named, "the file itself");
    }
}

/// **A theme that is taken away leaves no face of it on the words** of a part of a text formatted alone, whose row holds the word for the theme's face: without a theme the word stands for no face, and DiaCraft shows
/// its own. The markup names none then, in a shape of the style `Theme` and in one of a style based on it, and an undo brings the face back. (The markup kept the old face, and other programs showed it.)
#[test]
fn a_theme_that_is_taken_away_leaves_no_face_of_it_on_the_words() {
    for (of_normal, as_new) in [(false, false), (false, true), (true, false), (true, true)] {
        let what = format!("a style based on the theme's: {of_normal}, each save a new file: {as_new}");
        let dir = Dir::new();
        let mut s = normal_shape(&dir, "");
        if !of_normal {
            s = opened(&dir.path("made.vsdx"));
        }
        run(&mut s, "shape.set_text", json!({ "page": 1, "id": 1, "text": "Hello words" }));
        run(&mut s, "text.format", json!({ "ids": [1], "start": 0, "end": 5, "underline": true }));
        let face = format!("style:font-name=\"{}\"", shown(&mut s)[0]["font"].as_str().unwrap());
        save_as(&mut s, &dir, "0.odg");
        assert!(content_of(&dir.read("0.odg")).contains(&face), "{what}: {face}");
        let mut s = opened(&dir.path("0.odg"));
        let rows = |s: &Session| shapes(s.document().unwrap())[0].sheet.sections.iter().find(|section| section.name.as_str() == "Character").cloned();
        let was = rows(&s);
        for (at, (command, params, names)) in
            [("theme.apply", json!({ "theme": "none" }), false), ("edit.undo", json!({}), true)].into_iter().enumerate()
        {
            run(&mut s, command, params);
            let name = if as_new { format!("{}.odg", at + 1) } else { "0.odg".to_owned() };
            save(&mut s, &dir, as_new.then_some(name.as_str()));
            assert_eq!(content_of(&dir.read(&name)).contains(&face), names, "{what}: {command}: {face}");
            let mut back = opened(&dir.path(&name));
            assert_eq!(rows(&back), was, "{what}: {command}: the word for the theme's face comes back");
            assert_eq!(shown(&mut back)[0]["font"], shown(&mut s)[0]["font"], "{what}: {command}");
        }
    }
}
