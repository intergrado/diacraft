//! The words the list takes from the tables, not from a macro of the window: the names of the commands a person can meet and of the steps of the undo history, and the tips
//! and the titles of the sections of help. Each is a row by its English text, with the context of its kind.
//!
//! A step of the undo history is named by the table of the engine, by the text its edit gives (`.edit("…", …)`) or by a name chosen away from the edit, which `step!("…")`
//! marks. Each is a row.

use std::collections::BTreeSet;
use std::path::Path;

use diacraft_help::Target;
use diacraft_help::tables::{Sections, Tips};

use super::areas::lines;
use super::extract::{Rows, is_ribbon_file};
use super::source::{Literal, literals};
use crate::pages::commands;
use crate::pages::help::engine_commands;
use crate::pages::help::translated::pieces;

/// The context of the name of a command and of a menu, and of a step of the undo history.
const COMMAND: &str = "command";
/// The context of what a tip says a control does.
const TIP: &str = "tip";
/// The context of the words people type to find a control, one row for all the words of one tip.
const TIP_WORDS: &str = "tip.words";
/// The context of the title of a section of the help home.
const HELP: &str = "help";
/// The context of an item of a shape's own right-click menu.
const SHAPE_MENU: &str = "shape.menu";

const TIPS: &str = "help/tips.tsv";
const SECTIONS: &str = "help/sections.tsv";
const TOPICS: &str = "help/topics";
const STEPS: &str = "crates/engine/src/session/undo_label.rs";
const SHAPE_MENUS: &str = "i18n/app/shape-menu.txt";
const RAIL: &str = "crates/ui-egui/src/backstage.rs";
/// The sources whose edits name undo steps, beside the window's.
const ENGINE: &str = "crates/engine/src";
/// The calls whose first argument is the name of the undo step they make.
const STEP_CALLS: [&str; 5] = [".edit", ".edit_if", ".edit_named", ".edit_always", ".grouped"];
/// The marker of a name that is chosen away from its edit.
const STEP_MARK: &str = "step!";

/// Adds to `rows` the words of the tables of `root`; `window` is the window's sources. A tree that lacks a table takes no word of it.
pub(super) fn add(root: &Path, window: &[(String, String)], rows: &mut Rows) -> Result<(), String> {
    command_names(root, window, rows)?;
    rail_names(window, rows);
    step_names(root, window, rows)?;
    shape_menus(root, rows)?;
    tip_words(root, rows)?;
    section_titles(root, rows)
}

fn add_row(rows: &mut Rows, context: &str, english: &str, place: &str) {
    rows.entry((context.to_owned(), english.to_owned())).or_default().places.insert(place.to_owned());
}

/// The text of the file `path` of `root`, or nothing where the tree has none.
fn held(root: &Path, path: &str) -> Result<Option<String>, String> {
    let file = root.join(path);
    if !file.is_file() {
        return Ok(None);
    }
    std::fs::read_to_string(file).map(Some).map_err(|e| format!("{path}: {e}"))
}

/// The names of the commands a person can meet: those in a menu, those the File view runs, those the ribbon's tables name and those a topic of the help links to, whose link the
/// help pane writes as the command's name. Their menus' names go with them.
fn command_names(root: &Path, window: &[(String, String)], rows: &mut Rows) -> Result<(), String> {
    if !root.join(engine_commands::FOLDER).is_dir() {
        return Ok(());
    }
    let mut met: BTreeSet<String> = window
        .iter()
        .filter(|(path, _)| is_ribbon_file(path) || path == RAIL)
        .flat_map(|(_, text)| literals(text))
        .map(|literal| literal.text)
        .collect();
    met.extend(linked_commands(root)?);
    for command in commands::named(root)? {
        if command.menu.is_empty() && !met.contains(&command.id) {
            continue;
        }
        for name in std::iter::once(&command.label).chain(&command.menu) {
            add_row(rows, COMMAND, name, &command.file);
        }
    }
    Ok(())
}

/// The ids of the commands that the topics of the help link to.
fn linked_commands(root: &Path) -> Result<BTreeSet<String>, String> {
    if !root.join(TOPICS).is_dir() {
        return Ok(BTreeSet::new());
    }
    let id = |target: &Target| match target {
        Target::Command(id) => Some(id.clone()),
        _ => None,
    };
    Ok(pieces::topics(root)?.values().flat_map(|topic| topic.links().into_iter().filter_map(|(_, target)| id(target)).collect::<Vec<_>>()).collect())
}

/// The names on the rail of the File view: the labels of its entries.
fn rail_names(window: &[(String, String)], rows: &mut Rows) {
    let is_entry_label = |literal: &&Literal| literal.field.as_deref() == Some("label") && literal.callee() == "Entry";
    for (path, text) in window.iter().filter(|(path, _)| path == RAIL) {
        for literal in literals(text).iter().filter(is_entry_label) {
            add_row(rows, COMMAND, &literal.text, path);
        }
    }
}

/// The names of the steps of the undo history: the texts of the constants of the table, which stand in no call and no block, then the names that the edits of the engine and
/// the window give and the marked ones.
fn step_names(root: &Path, window: &[(String, String)], rows: &mut Rows) -> Result<(), String> {
    if let Some(text) = held(root, STEPS)? {
        for literal in literals(&text).iter().filter(|literal| literal.call().is_none()) {
            add_row(rows, COMMAND, &literal.text, STEPS);
        }
    }
    let engine = if root.join(ENGINE).is_dir() { super::read_under(root, &[ENGINE])? } else { Vec::new() };
    for (path, text) in engine.iter().chain(window) {
        for literal in literals(text).iter().filter(|literal| names_a_step(literal)) {
            add_row(rows, COMMAND, &literal.text, path);
        }
    }
    Ok(())
}

/// Whether `literal` is the name of an undo step: the first argument of an edit, or a marked name.
fn names_a_step(literal: &Literal) -> bool {
    let callee = literal.callee();
    callee == STEP_MARK || (STEP_CALLS.contains(&callee) && literal.call().is_some_and(|call| call.arg == 0))
}

/// The items of the menus that the built-in masters bring to their shapes: the lines of their list.
fn shape_menus(root: &Path, rows: &mut Rows) -> Result<(), String> {
    for line in lines(SHAPE_MENUS, &held(root, SHAPE_MENUS)?.unwrap_or_default()) {
        add_row(rows, SHAPE_MENU, &line.text, SHAPE_MENUS);
    }
    Ok(())
}

fn tip_words(root: &Path, rows: &mut Rows) -> Result<(), String> {
    let Some(text) = held(root, TIPS)? else { return Ok(()) };
    let (tips, problems) = Tips::parse(&text);
    if let Some(problem) = problems.first() {
        return Err(format!("{TIPS}: {problem}"));
    }
    for tip in tips.rows() {
        add_row(rows, TIP, &tip.description, TIPS);
        if !tip.keywords.is_empty() {
            add_row(rows, TIP_WORDS, &tip.keywords.join(" "), TIPS);
        }
    }
    Ok(())
}

fn section_titles(root: &Path, rows: &mut Rows) -> Result<(), String> {
    let Some(text) = held(root, SECTIONS)? else { return Ok(()) };
    let (sections, problems) = Sections::parse(&text);
    if let Some(problem) = problems.first() {
        return Err(format!("{SECTIONS}: {problem}"));
    }
    for section in sections.sections() {
        add_row(rows, HELP, &section.title, SECTIONS);
    }
    Ok(())
}
