//! The items that the built-in masters bring to the right-click menu of a shape: each has a line in the list that `cargo xtask i18n extract` makes its row from, so that the window can show it
//! in its language.

use std::collections::BTreeSet;

use diacraft_doc::{Shape, Value as CellValue};
use diacraft_engine::Session;
use diacraft_engine::stencil::{ensure_master, stencils};
use serde_json::json;

const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/shape-menu.txt"));

/// The items of the list that no master made by the program has: a border of a page brings the first, the frame of a pool the second, and the plants in the stencil files the third.
const OF_NO_MASTER: [&str; 3] = ["Hide Footer", "BPMN Attributes...", "Repeat Plants..."];

/// The threads that share the stencils.
const THREADS: usize = 8;

/// The words of a `Menu` cell without its marks: `%` and `_` first, and the `&` before a letter or a digit, of which `&&` is one that shows.
fn words(menu: &str) -> String {
    let mut out = String::new();
    let mut rest = menu.trim_start_matches(['%', '_']).chars().peekable();
    while let Some(letter) = rest.next() {
        if letter == '&' {
            match rest.peek() {
                Some('&') => {
                    rest.next();
                }
                Some(key) if key.is_alphanumeric() => continue,
                _ => {}
            }
        }
        out.push(letter);
    }
    out
}

/// Puts the words of the menu of `shape` and of the shapes in it into `found`.
fn read(shape: &Shape, found: &mut BTreeSet<String>) {
    for section in shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Actions") {
        for row in &section.rows {
            let menu = row.cells.get("Menu").and_then(|cell| cell.value.as_ref()).map(CellValue::text).unwrap_or_default();
            found.insert(words(menu));
        }
    }
    shape.children.iter().for_each(|child| read(child, found));
}

/// The menu words of the masters of every `THREADS`th stencil from `first`, in a drawing of each unit system: an item that names a size differs between the two, and the list holds both.
fn of_the_stencils(first: usize) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for stencil in stencils().iter().skip(first).step_by(THREADS) {
        for units in ["metric", "us"] {
            let mut s = Session::isolated();
            s.execute("file.new", &json!({"units": units})).expect("a new drawing");
            let mut doc = s.document().expect("the new drawing").clone();
            for master in stencil.listed() {
                ensure_master(&mut doc, master).unwrap_or_else(|e| panic!("{} cannot be copied into a drawing: {e:?}", master.id));
            }
            doc.masters.iter().flat_map(|master| master.shapes.iter()).for_each(|shape| read(shape, &mut found));
        }
    }
    found
}

#[test]
fn every_item_of_a_masters_menu_has_a_line_in_the_list_and_no_line_is_idle() {
    let mut found: BTreeSet<String> = std::thread::scope(|scope| {
        let parts: Vec<_> = (0..THREADS).map(|first| scope.spawn(move || of_the_stencils(first))).collect();
        parts.into_iter().flat_map(|part| part.join().expect("a part of the stencils")).collect()
    });
    // An item with no word, such as a dash, has nothing to translate.
    found.retain(|item| item.chars().filter(|letter| letter.is_alphabetic()).count() > 1);
    found.extend(OF_NO_MASTER.map(str::to_owned));
    let listed: BTreeSet<String> = LIST.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).map(str::to_owned).collect();
    assert!(listed.len() > 1_000, "the list holds the words of all the stencils: {}", listed.len());
    let lacking: Vec<&String> = found.difference(&listed).collect();
    assert!(lacking.is_empty(), "add to i18n/app/shape-menu.txt: {lacking:?}");
    let idle: Vec<&String> = listed.difference(&found).collect();
    assert!(idle.is_empty(), "no menu says these any more, take them out of i18n/app/shape-menu.txt: {idle:?}");
}
