//! **Words that one run of a paragraph hides, beside words that are shown, in a themed `.odg` that another program saved.** DiaCraft hides whole texts only (`HideText`): a run that hides its own words is ODF's
//! `text:display="none"`, which another program gives and DiaCraft keeps on the run's style.

use diacraft_doc::{Document, TextPart};
use serde_json::json;

use super::odg_theme_look::{LOOKS, save_as, saved_by_another, shapes, themed};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of};

/// What the properties of a run's text say to hide its words.
const HIDES: &str = "text:display=\"none\"";

/// The words of the second shape, run by run, the hidden ones too.
fn runs(doc: &Document) -> Vec<String> {
    let mut runs = vec![String::new()];
    for part in shapes(doc)[1].text.iter().flat_map(|text| text.parts.iter()) {
        match part {
            TextPart::Cp(_) => runs.push(String::new()),
            TextPart::Chars(chars) | TextPart::Hidden(chars) => runs.last_mut().unwrap().push_str(chars),
            _ => {}
        }
    }
    runs.retain(|run| !run.is_empty());
    runs
}

/// The name of the text style of the span that holds `word` and nothing else.
fn style_of_run<'a>(content: &'a str, word: &str) -> &'a str {
    let at = content.find(&format!(">{word}</text:span>")).unwrap_or_else(|| panic!("no run of {word}: {content}"));
    content[..at].rsplit("text:style-name=\"").next().unwrap().split('"').next().unwrap()
}

/// `content` with the run of `word` hidden by its style.
fn hiding(content: &str, word: &str) -> String {
    let style = format!("<style:style style:name=\"{}\"", style_of_run(content, word));
    let from = content.find(&style).unwrap_or_else(|| panic!("no {style}: {content}"));
    let properties = "<style:text-properties ";
    let at = from + content[from..].find(properties).unwrap() + properties.len();
    format!("{}{HIDES} {}", &content[..at], &content[at..])
}

/// The run of `word` is hidden in `content`, and no other words are.
fn only_hides(content: &str, word: &str) {
    let style = style_of_run(content, word);
    assert_eq!(content.matches(HIDES).count(), 1, "{content}");
    assert_eq!(content.matches(&format!("text:style-name=\"{style}\"")).count(), 1, "{style}: {content}");
    let at = content.find(HIDES).unwrap();
    let hiding = content[..at].rsplit("<style:style style:name=\"").next().unwrap().split('"').next().unwrap();
    assert_eq!(hiding, style, "{content}");
}

/// **A run that hides its words keeps them and stays hidden, beside the words that are shown**, when DiaCraft saves them with a theme and another program saves that file, which does not say the cells of the
/// `Theme` style.
#[test]
fn a_hidden_run_beside_shown_words_stays_in_a_themed_file_that_another_program_saved() {
    let dir = Dir::new();
    let mut made = themed(LOOKS[0]);
    run(&mut made, "shape.set_text", json!({ "page": 1, "id": 2, "text": "Shown Hidden" }));
    run(&mut made, "text.format", json!({ "ids": [2], "start": 6, "end": 12, "italic": true }));
    save_as(&mut made, &dir, "made.odg");
    // Another program hides the run of the second word and saves the file. DiaCraft opens that and saves it with the theme, and the other program saves DiaCraft's file.
    let bytes = dir.read("made.odg");
    dir.write("hidden.odg", &saved_by_another(&bytes, hiding(&content_of(&bytes), "Hidden"), false));
    let mut s = opened(&dir.path("hidden.odg"));
    run(&mut s, "theme.apply", json!({ "theme": LOOKS[0].0, "variant": LOOKS[0].1 }));
    save_as(&mut s, &dir, "a.odg");
    let bytes = dir.read("a.odg");
    only_hides(&content_of(&bytes), "Hidden");
    dir.write("b.odg", &saved_by_another(&bytes, content_of(&bytes), false));
    let mut back = opened(&dir.path("b.odg"));
    assert_eq!(runs(back.document().unwrap()), ["Shown ", "Hidden"]);
    // DiaCraft's data hides the one run still: a new file of it says so.
    run(&mut back, "file.save_as", json!({ "path": dir.path("c.odg") }));
    only_hides(&content_of(&dir.read("c.odg")), "Hidden");
}
