//! **What an undo brings back after a save took it out of the file is written into the file whole**: the drawing is opened, a shape is taken
//! away and the drawing saved, and an undo and a save later the file says again what it said. The same goes for a copy, which says no less than what it is a copy of.

mod groups;
mod label_place;
mod links;
mod lists;
mod pages;
mod pictures;
mod points;
mod table_pictures;

use diacraft_container::xml::{El, Node, parse};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save};
use crate::run;
use crate::support::odg_build::{Dir, open_bytes_in, part_of};

/// The two parts of a package that hold shapes and styles.
struct Parts {
    content: El,
    styles: El,
}

impl Parts {
    fn of(bytes: &[u8]) -> Parts {
        let part = |name: &str| parse(part_of(bytes, name).as_bytes()).unwrap();
        Parts { content: part("content.xml"), styles: part("styles.xml") }
    }

    /// The style of `kind`, `text:list-style` or `style:style`, that `name` finds in `part`.
    fn style<'p>(&'p self, part: &'p El, kind: &str, name: &str) -> Option<&'p El> {
        let automatic = part.elements().filter(|el| el.name == "office:automatic-styles");
        let common = self.styles.elements().filter(|el| el.name == "office:styles");
        automatic.chain(common).flat_map(El::elements).find(|el| el.name == kind && attr(el, "style:name") == Some(name))
    }

    /// `el` of `part` as it says things: a style that it names is what that style says, a name of its own and a declaration are nothing, and a paragraph and a span are their characters.
    fn says(&self, part: &El, el: &El) -> String {
        if matches!(el.name.as_str(), "text:p" | "text:span") {
            return format!("({})", words(el));
        }
        let mut says = el.name.clone();
        for (name, value) in el.attrs.iter().filter(|(name, _)| !matches!(name.as_str(), "xml:id" | "style:name") && !name.starts_with("xmlns:")) {
            let kind = if el.name == "text:list" { "text:list-style" } else { "style:style" };
            let value = match name.as_str() {
                "text:style-name" => self.style(part, kind, value).map_or_else(|| format!("no {value}"), |style| self.says(part, style)),
                _ => value.clone(),
            };
            says += &format!(" {name}={value}");
        }
        el.children.iter().fold(says, |all, node| match node {
            Node::El(inner) => format!("{all} [{}]", self.says(part, inner)),
            Node::Text(text) => format!("{all} {text}"),
            _ => all,
        })
    }

    /// What each outermost element called `name` says, of the pages and then of the background pages, in the order of the file.
    fn said(&self, name: &str) -> Vec<String> {
        let pages = [(&self.content, "office:body"), (&self.styles, "office:master-styles")];
        let of = |(part, inside): (&'_ El, &str)| {
            let found: Vec<String> =
                part.elements().filter(|el| el.name == inside).flat_map(|el| outermost(el, name)).map(|el| self.says(part, el)).collect();
            found
        };
        pages.into_iter().flat_map(of).collect()
    }
}

/// The elements called `name` in `el` that stand in no other of them.
fn outermost<'e>(el: &'e El, name: &str) -> Vec<&'e El> {
    if el.name == name { vec![el] } else { el.elements().flat_map(|inner| outermost(inner, name)).collect() }
}

fn attr<'e>(el: &'e El, name: &str) -> Option<&'e str> {
    el.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
}

/// The characters in `el`.
fn words(el: &El) -> String {
    let of = |node: &Node| match node {
        Node::Text(text) => text.clone(),
        Node::El(inner) => words(inner),
        _ => String::new(),
    };
    el.children.iter().map(of).collect()
}

/// The box called `name`, `x` cm from the left, that holds `words`.
fn a_box(name: &str, x: u32, words: &str) -> String {
    format!(
        r#"<draw:custom-shape draw:style-name="gr1" draw:name="{name}" svg:width="4cm" svg:height="3cm" svg:x="{x}cm" svg:y="3cm">{words}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#
    )
}

/// Saves the drawing of `s`, which is `a.odg` in `dir`: the save says nothing of a loss. Gives the file.
#[track_caller]
fn saved(s: &mut Session, dir: &Dir, what: &str) -> Vec<u8> {
    let answer = save(s);
    assert_eq!(answer["warnings"], json!([]), "{what}: {}", part_of(&dir.read("a.odg"), "content.xml"));
    dir.read("a.odg")
}

/// Opens `file`, does `edit` and saves; then takes that back and saves, does it again and saves, and takes it back and saves. Each time that it is taken back, the elements called `kind` say in the file
/// what they said in `file`, in whatever order the shapes stand. Gives the file of the end.
#[track_caller]
fn comes_back(what: &str, file: &[u8], kind: &str, edit: &(&str, Value)) -> Vec<u8> {
    let said = |bytes: &[u8]| {
        let mut said = Parts::of(bytes).said(kind);
        said.sort();
        said
    };
    let first = said(file);
    assert!(!first.is_empty(), "{what}");
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "a.odg", file);
    run(&mut s, edit.0, edit.1.clone());
    save(&mut s);
    assert_ne!(said(&dir.read("a.odg")), first, "{what}: the edit takes something of the file away");
    let mut last = Vec::new();
    for turn in ["the undo", "the redo", "the undo of the redo"] {
        let is_back = turn != "the redo";
        run(&mut s, if is_back { "edit.undo" } else { "edit.redo" }, json!({}));
        let what = format!("{what}, {turn}");
        // (The save after the redo may say what the edit takes away.)
        last = if is_back { saved(&mut s, &dir, &what) } else { save(&mut s).as_object().map(|_| dir.read("a.odg")).unwrap() };
        assert_eq!(said(&last) == first, is_back, "{what}: {}", part_of(&last, "content.xml"));
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
    last
}
