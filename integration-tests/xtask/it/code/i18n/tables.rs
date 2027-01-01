//! `cargo xtask i18n extract`: the words it takes from the tables, not from a macro of the window: the names of commands and of undo steps, the tips and the sections of help.

use std::collections::BTreeSet;
use std::path::Path;

use diacraft_help::Target;
use diacraft_help::tables::{Sections, Tips};
use xtask::code::i18n::areas::{Lists, lines};
use xtask::code::i18n::extract::Rows;
use xtask::code::i18n::{self, lint};

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace")
}

fn listed() -> Rows {
    i18n::listed(root()).expect("the list is made from the repository")
}

fn holds(rows: &Rows, context: &str, english: &str) -> bool {
    rows.contains_key(&(context.to_owned(), english.to_owned()))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(root().join(path)).expect(path)
}

/// The text of a cell of a generated table, without the escapes `cargo xtask commands` adds.
fn plain(cell: &str) -> String {
    cell.replace("\\|", "|").replace("\\*", "*").replace("\\]", "]").replace("&lt;", "<").replace("&amp;", "&")
}

/// The id, label and menu path of each command of the generated tables of `docs/commands/`, which `cargo xtask commands --check` holds to the source.
fn documented() -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root().join("docs/commands")).expect("docs/commands") {
        let path = entry.expect("a page").path();
        let text = std::fs::read_to_string(&path).unwrap_or_default();
        let Some((_, block)) = text.split_once("<!-- generated: commands ") else { continue };
        let block = block.split_once("<!-- end generated -->").map_or(block, |(rows, _)| rows);
        for row in block.lines().filter_map(|line| line.strip_prefix("| `")) {
            let mut cells = row.split(" | ");
            let (Some(id), Some(label), Some(menu)) = (cells.next(), cells.next(), cells.next()) else { continue };
            found.push((id.trim_end_matches('`').to_owned(), plain(label), plain(menu)));
        }
    }
    found
}

#[test]
fn the_list_holds_the_label_of_every_command_a_person_can_meet() {
    let rows = listed();
    let commands = documented();
    let in_menus: Vec<_> = commands.iter().filter(|(_, _, menu)| !menu.is_empty()).collect();
    assert!(in_menus.len() > 300, "the tables of docs/commands/ moved: {}", in_menus.len());
    let missing: Vec<String> = in_menus
        .iter()
        .flat_map(|(id, label, menu)| std::iter::once(label.as_str()).chain(menu.split(" > ")).map(move |text| (id, text)))
        .filter(|(_, text)| !holds(&rows, "command", text))
        .map(|(id, text)| format!("{id}: {text}"))
        .collect();
    assert!(missing.is_empty(), "not in the list: {missing:?}");
    // A command with no menu that the ribbon's tables name, the entries of the File view's rail and a step of the undo history that no command names.
    for text in ["Run Shape Action", "Recover", "Feedback", "Move Object", "Insert into List"] {
        assert!(holds(&rows, "command", text), "{text}");
    }
}

/// A topic of the help writes a link to a command as the command's name, so the name of each needs a row, also that of a query and of a command in no menu.
#[test]
fn the_list_holds_the_name_of_every_command_a_topic_of_the_help_links_to() {
    let rows = listed();
    let commands = documented();
    let topics = xtask::pages::help::translated::pieces::topics(root()).expect("the topics of the repository");
    let linked: BTreeSet<&str> = topics
        .values()
        .flat_map(|topic| topic.links())
        .filter_map(|(_, target)| match target {
            Target::Command(id) => Some(id.as_str()),
            _ => None,
        })
        .collect();
    assert!(linked.contains("master.close") && linked.contains("shape.controls"), "the topics link to commands in no menu: {linked:?}");
    let missing: Vec<&str> = commands
        .iter()
        .filter(|(id, label, _)| linked.contains(id.as_str()) && !holds(&rows, "command", label))
        .map(|(id, _, _)| id.as_str())
        .collect();
    assert!(missing.is_empty(), "not in the list: {missing:?}");
}

#[test]
fn a_query_and_a_command_without_a_menu_are_not_in_the_list() {
    let rows = listed();
    assert!(holds(&rows, "command", "Undo"), "a command of a menu");
    let commands = documented();
    for (id, label) in [("help.search", "Search Help"), ("command.batch", "Run Commands Together")] {
        assert!(commands.iter().any(|(i, l, menu)| i == id && l == label && menu.is_empty()), "{id} stands in no menu");
        assert!(!holds(&rows, "command", label), "{label}");
    }
}

#[test]
fn the_list_holds_every_tip_and_every_section_of_help() {
    let rows = listed();
    let tips = Tips::parse(&read("help/tips.tsv")).0;
    assert!(tips.rows().len() > 900, "{}", tips.rows().len());
    for tip in tips.rows() {
        assert!(holds(&rows, "tip", &tip.description), "{}: {}", tip.key, tip.description);
        if !tip.keywords.is_empty() {
            assert!(holds(&rows, "tip.words", &tip.keywords.join(" ")), "{}: {:?}", tip.key, tip.keywords);
        }
    }
    let sections = Sections::parse(&read("help/sections.tsv")).0;
    assert!(!sections.sections().is_empty());
    for section in sections.sections() {
        assert!(holds(&rows, "help", &section.title), "{}", section.title);
    }
}

/// The label and the menu of a table of the window's commands are listed from the table, so they need no macro.
#[test]
fn a_word_of_a_command_table_needs_no_macro() {
    let text =
        r#"const COMMANDS: &[UiCommand] = &[UiCommand { id: "a.b", label: "Do It", menu: &["File", "Print"], shortcut: None, params: "none" }];"#;
    let files = vec![("crates/ui-egui/src/commands/example.rs".to_owned(), text.to_owned())];
    let lists = Lists { allow: lines("i18n/app/lint-allow/commands.txt", ""), not_yet: Vec::new() };
    assert_eq!(lint::problems(&files, &lists), Vec::<String>::new());
}

/// The window names the step of a batch it sends as the value of `label`: each such name is a row, so that the list of steps can show it.
#[test]
fn the_list_holds_the_name_of_every_step_that_the_window_gives_a_batch() {
    let rows = listed();
    let mut named = 0;
    let mut missing = Vec::new();
    for (path, text) in i18n::read_sources(root()).expect("the sources of the window") {
        for (_, rest) in text.match_indices("\"label\": ").map(|(at, mark)| text.split_at(at + mark.len())) {
            let rest = rest.strip_prefix("nc_!(\"command\", ").unwrap_or(rest);
            let Some(name) = rest.strip_prefix('"').and_then(|rest| rest.split_once('"')).map(|(name, _)| name) else { continue };
            named += 1;
            if !holds(&rows, "command", name) && !holds(&rows, "ribbon", name) {
                missing.push(format!("{path}: {name}"));
            }
        }
    }
    assert!(named >= 10, "the window names {named} steps");
    assert!(missing.is_empty(), "not in the list: {missing:?}");
}

/// A step is named by the text its edit gives, by the engine's table or by a marked name chosen away from the edit: each is a row, so that the window can show it.
#[test]
fn the_list_holds_the_names_of_steps_given_at_their_edit_and_marked() {
    let rows = listed();
    for text in [
        "Add layer",
        "Set alt text",
        "Rename Data Set",
        "Automatically Link",
        "Paste Format",
        "Set to Default Size",
        "Apply Background",
        "Attach Event",
        "Assign to layer",
    ] {
        assert!(holds(&rows, "command", text), "{text}");
    }
}
