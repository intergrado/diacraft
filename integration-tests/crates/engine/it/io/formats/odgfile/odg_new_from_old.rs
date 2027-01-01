//! **A new element that a save makes from a shape of an opened `.odg` says for other programs what a new shape says**: a duplicate, a shape of a page that was copied, and the copy of a background page for pages of
//! another size. The shape that it is made from may have held no words and say nothing of their size, or of a frame that keeps its height; the drawing read again says nothing of that, so the markup is looked at.

use diacraft_engine::Session;
use serde_json::{Value, json};

use super::odg_frameglue::inches;
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, part_of, rect_on};

/// A background page with a stencil shape and a drawn one, on the theme's style, under a page of another size, as 0.3.0 saved it from the steps in `theme-background-steps.jsonl`.
const SAVED_BY_0_3_0: &[u8] = include_bytes!("odg_saved_by_a_release/theme-background-saved-by-0.3.0.odg");

/// What the style of a custom shape says of its look and its frame.
const LOOK: [&str; 7] =
    ["style:parent-style-name", "draw:fill", "draw:fill-color", "draw:stroke", "svg:stroke-color", "svg:stroke-width", "draw:auto-grow-height"];

/// A custom shape of a file.
#[derive(Debug)]
struct Element {
    /// The characters of its words.
    words: String,
    /// What its graphic style says of [`LOOK`].
    look: Vec<Option<String>>,
    /// The `fo:font-size` of the style of each run of its words.
    sizes: Vec<Option<String>>,
    has_a_text_style: bool,
}

/// A command and what it is given.
type Call = (&'static str, Value);

fn attribute(markup: &str, name: &str) -> Option<String> {
    let (_, rest) = markup.split_once(&format!(" {name}=\""))?;
    Some(rest[..rest.find('"')?].to_owned())
}

/// What `style` says of `name`: the width of a line in inches, since a file of an earlier release says it in another unit than a new style does.
fn said(style: &str, name: &str) -> Option<String> {
    let value = attribute(style, name)?;
    Some(if name == "svg:stroke-width" { format!("{:.5}in", inches(&value)) } else { value })
}

/// The characters between the tags of `markup`.
fn characters(markup: &str) -> String {
    markup.split('<').skip(1).filter_map(|piece| piece.split_once('>')).map(|(_, text)| text).collect()
}

/// The style `name` of the part `part`, from its start tag to its end.
fn style_of<'p>(part: &'p str, name: &str) -> &'p str {
    let at = part.find(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}"));
    let rest = &part[at..];
    let is_empty = rest[..rest.find('>').unwrap()].ends_with('/');
    &rest[..rest.find(if is_empty { "/>" } else { "</style:style>" }).unwrap()]
}

/// The custom shapes of each page of `content.xml`, or of each master page of `styles.xml` that has any.
fn elements(bytes: &[u8], part: &str) -> Vec<Vec<Element>> {
    let markup = part_of(bytes, part);
    let start = if part == "content.xml" { "<draw:page " } else { "<style:master-page " };
    let of_a_shape = |shape: &str| {
        let shape = shape.split("</draw:custom-shape>").next().unwrap();
        let style = style_of(&markup, &attribute(shape, "draw:style-name").unwrap());
        let sizes = |span: &str| attribute(style_of(&markup, &attribute(span, "text:style-name").unwrap()), "fo:font-size");
        Element {
            words: characters(shape),
            look: LOOK.iter().map(|name| said(style, name)).collect(),
            sizes: shape.split("<text:span").skip(1).map(sizes).collect(),
            has_a_text_style: attribute(&shape[..shape.find('>').unwrap()], "draw:text-style-name").is_some(),
        }
    };
    let pages = markup.split(start).skip(1).map(|page| page.split("<draw:custom-shape").skip(1).map(of_a_shape).collect::<Vec<_>>());
    pages.filter(|shapes| !shapes.is_empty()).collect()
}

/// Whether the frame of the shape keeps its height whatever its words take up.
fn keeps_its_height(shape: &Element) -> bool {
    shape.look.last().unwrap().as_deref() == Some("false")
}

fn words(page: u32, id: u32, text: &str) -> Call {
    ("shape.set_text", json!({ "page": page, "id": id, "text": text }))
}

fn dropped(page: u32) -> Call {
    ("shape.drop", json!({ "page": page, "stencil": "flowchart", "master": "Process", "x": 2, "y": 2 }))
}

fn drawn(page: u32) -> Call {
    ("shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[4, 4], [6, 5]] }))
}

fn turned() -> Call {
    ("page.orientation", json!({ "page": 1, "orientation": "landscape" }))
}

/// A background page with a stencil shape and a drawn one, behind page 1, which has a stencil shape of its own.
fn with_a_background() -> Vec<Call> {
    let add = ("page.add", json!({ "background": true }));
    vec![("file.new", json!({})), dropped(1), add, dropped(2), drawn(2), ("page.background", json!({ "page": 1, "background": 2 }))]
}

fn played(s: &mut Session, steps: &[Call]) {
    for (command, params) in steps {
        run(s, command, params.clone());
    }
}

/// The bytes of the file after `steps` on the drawing of `start`, saved as an `.odg` and opened between, and the drawing that stays open. The check of the save names nothing.
fn saved_after(dir: &Dir, start: &[Call], steps: &[Call]) -> Vec<u8> {
    let mut first = Session::isolated();
    played(&mut first, start);
    run(&mut first, "file.save_as", json!({ "path": dir.path("a.odg") }));
    saved_again(dir, steps)
}

/// The bytes of `a.odg` after it was opened, edited by `steps` and saved.
fn saved_again(dir: &Dir, steps: &[Call]) -> Vec<u8> {
    let mut s = opened(&dir.path("a.odg"));
    played(&mut s, steps);
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{steps:?}");
    dir.read("a.odg")
}

/// A shape with no words in the file is duplicated, pasted or stands on a page that is copied, and the new shape is given words: its frame keeps its height, and its words say their size.
#[test]
fn the_first_words_of_a_copied_shape_change_no_height_and_say_their_size() {
    let duplicate = ("shape.duplicate", json!({ "ids": [1], "page": 1 }));
    let copy = ("edit.copy", json!({ "ids": [1], "page": 1 }));
    let paste = ("edit.paste", json!({ "page": 1 }));
    let roads: [(&str, Vec<Call>); 4] = [
        ("duplicate", vec![duplicate.clone(), words(1, 2, "neu")]),
        ("words, then duplicate", vec![words(1, 1, "neu"), duplicate]),
        ("paste", vec![copy, paste, words(1, 2, "neu")]),
        ("a copied page", vec![("page.duplicate", json!({ "id": 1 })), words(2, 1, "neu")]),
    ];
    for (kind, shape) in [("stencil", dropped(1)), ("drawn", drawn(1))] {
        for (road, steps) in &roads {
            let bytes = saved_after(&Dir::new(), &[("file.new", json!({})), shape.clone()], steps);
            let found = elements(&bytes, "content.xml");
            let made = found.last().unwrap().last().unwrap();
            assert_eq!(made.words, "neu", "{kind}, {road}");
            assert!(keeps_its_height(made) && made.has_a_text_style, "{kind}, {road}: {made:?}");
            assert!(!made.sizes.is_empty() && made.sizes.iter().all(Option::is_some), "{kind}, {road}: {made:?}");
            let with_words = found.iter().flatten().filter(|shape| !shape.words.is_empty());
            assert!(with_words.into_iter().all(keeps_its_height), "{kind}, {road}");
        }
    }
}

/// The background page of an opened file is written once more for a page of another size, with words that it had, that were changed and that are its first: the copy looks as the page does.
#[test]
fn the_copy_of_a_background_page_looks_as_the_page_does() {
    let with_words = [with_a_background(), vec![words(2, 1, "alt"), words(2, 2, "auch")]].concat();
    let both = vec![words(2, 1, "neu"), words(2, 2, "zwei")];
    let turned_before = |start: &[Call]| [start.to_vec(), vec![turned()]].concat();
    for (name, start, steps) in [
        ("turned after the opening", with_words.clone(), vec![turned()]),
        ("words changed", turned_before(&with_words), both.clone()),
        ("first words", turned_before(&with_a_background()), both),
    ] {
        let pages = elements(&saved_after(&Dir::new(), &start, &steps), "styles.xml");
        let [page, copy] = &pages[..] else { panic!("{name}: {} pages", pages.len()) };
        assert_eq!((page.len(), copy.len()), (2, 2), "{name}");
        for (shape, other) in page.iter().zip(copy) {
            assert_eq!((&shape.look, &shape.words), (&other.look, &other.words), "{name}");
            assert!(keeps_its_height(shape) && other.has_a_text_style, "{name}: {other:?}");
        }
        // (The copy for the other size is the one that says the size of first words; words typed on a shape of the file itself are written as the file's.)
        let says = |shapes: &[Element]| shapes.iter().all(|shape| !shape.sizes.is_empty() && shape.sizes.iter().all(Option::is_some));
        assert!(says(page) || says(copy), "{name}: {page:?} {copy:?}");
    }
}

/// What the style of another program says of the height stays with a duplicate of its shape, and a style that says nothing of it is given `false` for the duplicate alone.
#[test]
fn a_duplicate_keeps_what_the_style_of_its_shape_says_of_the_height() {
    for (given, wanted) in [(Some("true"), "true"), (Some("false"), "false"), (None, "false")] {
        let grows = given.map(|value| format!(" draw:auto-grow-height=\"{value}\"")).unwrap_or_default();
        let mut drawing = Drawing::new().page(&rect_on("gr9", "A", (2.0, 2.0, 5.0, 3.0), "Wort"));
        let properties = format!("<style:graphic-properties draw:fill=\"solid\" draw:fill-color=\"#3465a4\"{grows}/>");
        drawing.auto.push_str(&format!("<style:style style:name=\"gr9\" style:family=\"graphic\">{properties}</style:style>"));
        let dir = Dir::new();
        dir.write("a.odg", &drawing.bytes());
        let found = elements(&saved_again(&dir, &[("shape.duplicate", json!({ "ids": [1] }))]), "content.xml");
        let heights: Vec<Option<&str>> = found[0].iter().map(|shape| shape.look.last().unwrap().as_deref()).collect();
        assert_eq!(heights, [given, Some(wanted)]);
    }
}

/// An edit of a shape or of a page of a drawing with a theme and a background page. The `bool` says whether a page of another size than the background page shows it after the edit.
fn edits() -> Vec<(Call, bool)> {
    let of = |command: &'static str, params: Value| (command, params);
    vec![
        (of("shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.5, "page": 2 })), true),
        (words(2, 1, "Firma"), true),
        (of("shape.format", json!({ "ids": [1], "page": 2, "fill": "#FFCC00" })), true),
        (of("shape.format", json!({ "ids": [1], "page": 2, "weight": 3 })), true),
        (of("shape.draw", json!({ "tool": "rectangle", "points": [[5, 5], [6, 6]], "page": 2 })), true),
        (of("shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.5, "page": 1 })), true),
        (of("page.rename", json!({ "id": 1, "name": "Plan" })), true),
        (of("page.size", json!({ "width": 14, "height": 12, "page": 1 })), true),
        (of("page.size", json!({ "width": 15, "height": 13, "page": 2 })), true),
        (of("page.orientation", json!({ "orientation": "portrait", "page": 1 })), false),
    ]
}

/// Saves the file that `start` gives after each of [`edits`] on its own: no save is refused, and the copy of the background page looks as the page does.
fn takes_every_edit(name: &str, start: impl Fn(&Dir)) {
    for (edit, is_copied) in edits() {
        let dir = Dir::new();
        start(&dir);
        let pages = elements(&saved_again(&dir, std::slice::from_ref(&edit)), "styles.xml");
        assert!(!is_copied || pages.len() == 2, "{name}, {edit:?}: {} pages", pages.len());
        let looks = |page: &Vec<Element>| page.iter().map(|shape| shape.look.clone()).collect::<Vec<_>>();
        assert!(pages.iter().all(|page| looks(page) == looks(&pages[0])), "{name}, {edit:?}: {pages:?}");
        let has_a_look = |shape: &Element| shape.look[1..6].iter().all(Option::is_some);
        assert!(pages.iter().flatten().all(has_a_look), "{name}, {edit:?}: {pages:?}");
    }
}

/// A theme gives the shapes their look by its style: on the page in front, on the background page and on both.
#[test]
fn a_background_page_on_a_theme_takes_every_edit_when_the_file_was_opened() {
    for (name, theme) in [
        ("theme in front", json!({ "theme": "tidepool", "page": 1 })),
        ("theme behind", json!({ "theme": "tidepool", "page": 2 })),
        ("theme on all", json!({ "theme": "tidepool", "scope": "all" })),
    ] {
        takes_every_edit(name, |dir| {
            let mut s = Session::isolated();
            played(&mut s, &with_a_background());
            played(&mut s, &[turned(), ("theme.apply", theme.clone())]);
            run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        });
    }
}

/// The same in the session in which the drawing was made, which was not closed since.
#[test]
fn a_background_page_on_a_theme_takes_every_edit_in_its_first_session() {
    for (edit, _) in edits() {
        let (dir, mut s) = (Dir::new(), Session::isolated());
        played(&mut s, &with_a_background());
        played(&mut s, &[turned(), ("theme.apply", json!({ "theme": "tidepool", "scope": "all" }))]);
        run(&mut s, "file.save_as", json!({ "path": dir.path("a.odg") }));
        played(&mut s, std::slice::from_ref(&edit));
        assert_eq!(run(&mut s, "file.save", json!({}))["checked"]["classes"], json!([]), "{edit:?}");
    }
}

/// A file that 0.3.0 saved, whose background page is on the theme's style.
#[test]
fn a_background_page_on_a_theme_takes_every_edit_in_a_file_of_an_older_release() {
    takes_every_edit("saved by 0.3.0", |dir| {
        dir.write("a.odg", SAVED_BY_0_3_0);
    });
}
