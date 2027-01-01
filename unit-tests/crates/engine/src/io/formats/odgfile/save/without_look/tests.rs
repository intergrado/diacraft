use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_odg::Variant;
use serde_json::json;

use super::super::{Beside, save_model_with, save_with};
use super::*;
use crate::across::Options;
use crate::error::failed;

/// A drawing with a rectangle, with the theme `theme`.
fn drawing(theme: Option<&str>) -> crate::Session {
    let mut s = crate::Session::new();
    s.execute("file.new", &json!({})).unwrap();
    s.execute("shape.drop", &json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 2.0 })).unwrap();
    if let Some(theme) = theme {
        s.execute("theme.apply", &json!({ "theme": theme, "variant": 1 })).unwrap();
    }
    s
}

/// Saves the drawing of `s` as a writer that refuses every look of `refused` does, and gives the looks that were asked for.
fn saved(s: &crate::Session, refused: &[Look]) -> (Result<Saved, NotMade>, Vec<Look>) {
    let doc = Arc::new(s.document().unwrap().clone());
    let asked = RefCell::new(Vec::new());
    let made = where_refused(&doc, |look| {
        asked.borrow_mut().push(look);
        if refused.contains(&look) {
            return Err(NotMade::of(failed("file.save_as", format!("refused {look:?}")), false));
        }
        save_model_with("file.save_as", &s.save_inputs().unwrap(), &doc, Variant::Drawing, Options::default(), look)
    });
    (made, asked.into_inner())
}

/// A drawing whose look the writer refuses is saved without the look, and the save says so.
#[test]
fn a_look_that_is_refused_is_left_out_and_said() {
    let s = drawing(Some("tidepool"));
    let (with, asked) = saved(&s, &[]);
    let with = with.unwrap();
    assert_eq!(asked, [Look::Said], "one save where nothing is refused");
    assert!(!with.warnings.iter().any(|words| words == LEFT_OUT), "{:?}", with.warnings);
    let (without, asked) = saved(&s, &[Look::Said]);
    let without = without.unwrap();
    assert_eq!(asked, [Look::Said, Look::LeftOut]);
    assert_eq!(without.warnings.iter().filter(|words| *words == LEFT_OUT).count(), 1, "{:?}", without.warnings);
    let colors = |saved: &Saved| {
        let drawing = diacraft_odg::read(&saved.bytes, &diacraft_odg::Limits::default()).unwrap().0;
        let shape = drawing.pages.get(0).unwrap().shapes.get(0).unwrap();
        (shape.sheet.links, shape.sheet.cell("FillForegnd").cloned())
    };
    assert_eq!(colors(&without), colors(&with), "the shape follows the theme in either file");
    assert_ne!(without.bytes, with.bytes, "the look is in one file alone");
}

/// A drawing that is refused without the look too, or that has no theme, is refused in the first words.
#[test]
fn a_refusal_that_the_look_does_not_make_stands() {
    let words = |made: Result<Saved, NotMade>| made.err().expect("a refusal").to_string();
    let (made, asked) = saved(&drawing(Some("tidepool")), &[Look::Said, Look::LeftOut]);
    assert!(words(made).contains("refused Said"));
    assert_eq!(asked, [Look::Said, Look::LeftOut]);
    let (made, asked) = saved(&drawing(None), &[Look::Said]);
    assert!(words(made).contains("refused Said"));
    assert_eq!(asked, [Look::Said], "a drawing with no theme is saved once");
}

/// A session with the drawing `bytes` open, from a file in a folder of its own, and the folder.
fn opened(bytes: &[u8]) -> (crate::Session, PathBuf) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!("diacraft-engine-net-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("a.odg");
    std::fs::write(&path, bytes).unwrap();
    let mut s = crate::Session::new();
    s.execute("file.open", &json!({ "path": path.to_str().unwrap() })).unwrap();
    (s, dir)
}

/// What DiaCraft shows of the look of every shape of the page, members after their group.
fn shown(s: &mut crate::Session) -> serde_json::Value {
    let ids: Vec<u32> = s.document().unwrap().pages.get(0).unwrap().shapes.walk().map(|(shape, _)| shape.id).collect();
    s.execute("shape.formatting", &json!({ "page": 1, "ids": ids })).unwrap()["shapes"].clone()
}

/// What the drawing in `bytes` shows when it is opened.
fn shown_again(bytes: &[u8]) -> serde_json::Value {
    let (mut s, dir) = opened(bytes);
    let look = shown(&mut s);
    let _ = std::fs::remove_dir_all(dir);
    look
}

/// Asserts that `now` shows what `was` does, and names each value that is another. **A shadow no longer follows the theme** (`shadow_theme`): the file says of each shape whether it has one, and nothing of where
/// that is from. It is drawn the same, and a later theme leaves it as it is.
fn same_look(now: &serde_json::Value, was: &serde_json::Value, what: &str) {
    let mut other = Vec::new();
    for (now, was) in now.as_array().unwrap().iter().zip(was.as_array().unwrap()) {
        let differs = was.as_object().unwrap().iter().filter(|(name, value)| *name != "shadow_theme" && now.get(name.as_str()) != Some(value));
        other.extend(differs.map(|(name, value)| format!("shape {} {name}: {value} is now {}", was["id"], now[name])));
    }
    assert!(other.is_empty() && now.as_array().map(Vec::len) == was.as_array().map(Vec::len), "{what}: {other:#?}");
}

/// **A file made without the look shows the theme's look when DiaCraft opens it again**: a new file, and a file that was opened and is given another theme. Its shapes are one with words, one with a color of
/// its own, a connector with an arrow and a label, and a group.
#[test]
fn a_file_made_without_the_look_shows_it_in_diacraft() {
    let mut s = drawing(None);
    for (command, params) in [
        ("shape.set_text", json!({ "page": 1, "id": 1, "text": "Hello" })),
        ("shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 2.0 })),
        ("shape.format", json!({ "ids": [2], "fill": "#ff0000" })),
        ("connector.add", json!({ "page": 1, "from": { "id": 1 }, "to": { "id": 2 } })),
        ("shape.set_text", json!({ "page": 1, "id": 3, "text": "label" })),
        ("shape.format", json!({ "ids": [3], "end_arrow": 4 })),
        ("shape.drop", json!({ "master": "rectangle", "page": 1, "x": 2.0, "y": 6.0 })),
        ("shape.drop", json!({ "master": "rectangle", "page": 1, "x": 5.0, "y": 6.0 })),
        ("shape.group", json!({ "page": 1, "ids": [4, 5] })),
        ("theme.apply", json!({ "theme": "tidepool", "variant": 1 })),
    ] {
        s.execute(command, &params).unwrap();
    }
    let plain = shown(&mut drawing(None));
    let look = shown(&mut s);
    assert_ne!(look[0]["fill"], plain[0]["fill"], "the theme gives a look");
    let new = saved(&s, &[Look::Said]).0.unwrap();
    same_look(&shown_again(&new.bytes), &look, "a new file");

    let (mut s, dir) = opened(&saved(&s, &[]).0.unwrap().bytes);
    s.execute("theme.apply", &json!({ "theme": "cinderglow", "variant": 2 })).unwrap();
    let another = shown(&mut s);
    assert_ne!(another, look, "another theme gives another look");
    let inputs = s.save_inputs().unwrap();
    let source = inputs.source.as_ref().unwrap();
    let beside = Beside { history: s.history(), baseline: inputs.baseline.as_deref(), ..Beside::default() };
    let into = save_with("file.save", &inputs.doc, source, true, beside, (None, Options::default()), Look::LeftOut).unwrap();
    same_look(&shown_again(&into.bytes), &another, "a file that was opened");
    let _ = std::fs::remove_dir_all(dir);
}
