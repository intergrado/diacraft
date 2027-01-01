//! The topics the program makes, not written: **Keyboard shortcuts**, from the window's own key table for the system it runs on, and **All
//! commands**, from the ribbon and the registries with the key and the description of each. Both are Help Markdown read by the same parser as a written topic, so
//! they are drawn and searched the same way. Their words are those of the window's language, and the pane makes them again when it changes.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_engine::{command_specs, may_be_left_out};
use diacraft_help::{Topic, md::slug};
use diacraft_i18n::{context_text, n_, tc, text, tl};
use diacraft_sort::SharedSort as _;
use egui::os::OperatingSystem;
use serde_json::Value;

use super::links::{command_label, controls_of};
use crate::commands::label::command_label as label_shown;
use crate::commands::{find_ui_command, known, ui_commands};
use crate::ribbon::spec::{self, Ctl, Kind};
use crate::window::i18n::{RIBBON_TAB, ribbon_label_in};

/// The words that find the two topics, which find them in English too.
// i18n: Words the Help search finds a topic by. It splits them at the comma, so keep the commas.
const KEY_WORDS: &str = n_!("keyboard, shortcuts, keys, hotkeys");

// i18n: Words the Help search finds a topic by. It splits them at the comma, so keep the commas.
const COMMAND_WORDS: &str = n_!("commands, ribbon, tools");

/// Writes a key of the registry (`Cmd+Shift+Z`) the way the window writes keys.
pub(super) type KeyWriter<'a> = &'a dyn Fn(&str) -> String;

/// The title of a topic the program makes.
pub(super) fn title(id: &str) -> Option<&'static str> {
    match id {
        "keyboard-shortcuts" => Some(tl!("Keyboard shortcuts")),
        "all-commands" => Some(tl!("All commands")),
        _ => None,
    }
}

/// The topic `id` on `os` (`web`: in a browser).
pub(super) fn topic(id: &str, os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> Option<Topic> {
    let (summary, keywords, body) = match id {
        "keyboard-shortcuts" => {
            (tl!("Every key of the window on this computer, and what it runs."), with_english(KEY_WORDS), shortcuts(os, web, write))
        }
        "all-commands" => (
            tl!("Every command of the window by tab and group, with its key and what it does."),
            with_english(COMMAND_WORDS),
            commands(os, web, write),
        ),
        _ => return None,
    };
    let (title, summary) = (one_line(title(id)?), one_line(summary));
    let source = format!("---\nid: {id}\ntitle: {title}\nsummary: {summary}\nkeywords: {keywords}\nsite: no\n---\n{body}");
    match diacraft_help::parse(&source) {
        Ok(parsed) => {
            for problem in parsed.problems.iter().take(5) {
                log::warn!("help: the topic {id} the program made: {problem}");
            }
            Some(parsed.topic)
        }
        Err(problem) => {
            log::warn!("help: the topic {id} the program made cannot be read: {problem}");
            None
        }
    }
}

/// The search words `english` in the window's language, followed by the English ones, so that an English word finds the topic in any language.
fn with_english(english: &str) -> String {
    let shown = text(english);
    if shown == english { one_line(shown) } else { format!("{}, {english}", one_line(shown)) }
}

/// A translation as one line of a topic's header.
fn one_line(shown: &str) -> String {
    shown.replace(['\r', '\n'], " ")
}

/// `text` as Help Markdown reads it back: the marks escaped, control characters as spaces.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '*' | '[' | ']' | '(' | ')' | '`' | '|' | '<') {
            // `<` has no escape: it is read as HTML where it starts a tag, so it is written as the word.
            if c == '<' {
                out.push_str(tl!("less than"));
                out.push(' ');
                continue;
            }
            out.push('\\');
        }
        out.push(if c.is_control() { ' ' } else { c });
    }
    out
}

/// A key written as code, as the window writes it.
fn key_code(write: KeyWriter<'_>, key: &str) -> String {
    let shown = write(key);
    if shown.contains('`') { escaped(&shown) } else { format!("`{shown}`") }
}

fn same_args(a: &str, b: &str) -> bool {
    let read = |text: &str| serde_json::from_str::<Value>(text).ok().filter(|_| !text.is_empty());
    read(a) == read(b)
}

/// The ribbon control that runs `command` with `args`, if one does. A menu's "More ..." row is none: its words are about the menu it ends, not about what a key does.
fn control_running(command: &str, args: &str) -> Option<&'static Ctl> {
    for tab in spec::all_tabs() {
        for group in tab.groups {
            let runs = |c: &Ctl| c.command == Some(command) && c.kind != Kind::Heading && !c.label.starts_with("More ") && same_args(c.args, args);
            if let Some((_, ctl)) = controls_of(group).into_iter().find(|(_, c)| runs(c)) {
                return Some(ctl);
            }
        }
    }
    None
}

/// What the window calls the thing that a key does with the value `value` of its command, where no control runs the command with that value alone.
fn value_name(value: &str) -> Option<&'static str> {
    Some(match value {
        "all_caps" => tc!("ribbon", "All Caps"),
        "small_caps" => tc!("ribbon", "Small Caps"),
        "double_underline" => tc!("command", "Double Underline"),
        "subscript" => tl!("Subscript"),
        "superscript" => tl!("Superscript"),
        "double" => tc!("ribbon", "Double Connection Points"),
        "halve" => tc!("ribbon", "Halve Connection Points"),
        "stacked" => tc!("command", "Stack Windows"),
        "next_page" => tc!("command", "Next Page"),
        "previous_page" => tc!("command", "Previous Page"),
        _ => return None,
    })
}

/// The name of what a key runs: the ribbon control's caption, else the window's name for the value the command is run with, else the command's label with its values.
fn name_of(command: &str, args: &str) -> String {
    if let Some(ctl) = control_running(command, args) {
        return ctl.caption().to_owned();
    }
    let read = serde_json::from_str::<Value>(args).unwrap_or_default();
    if let Some(name) = read.as_object().and_then(|values| values.values().find_map(|value| value.as_str().and_then(value_name))) {
        return name.to_owned();
    }
    let label = command_label(command).unwrap_or(command).to_owned();
    let values: Vec<String> = serde_json::from_str::<Value>(args)
        .ok()
        .and_then(|v| v.as_object().cloned())
        .map(|o| o.values().map(|v| v.as_str().map_or_else(|| v.to_string(), |s| s.replace('_', " "))).collect())
        .unwrap_or_default();
    if values.is_empty() { label } else { format!("{label}: {}", values.join(", ")) }
}

/// Where a command sits in the menus: the first word of its menu path.
fn menu_of(command: &str) -> &'static str {
    let menu = match find_ui_command(command) {
        Some(c) => c.menu,
        None => command_specs().iter().find(|c| c.id == command).map_or(&[][..], |c| c.menu),
    };
    menu.first().copied().unwrap_or(n_!("Other"))
}

/// Tab's walk from shape to shape, whose keys no command holds, and the keys that lead out of the drawing. Alt and F10 show the KeyTips only on a desktop that is not a Mac's.
fn walk_keys(os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> String {
    let [tab, back, enter, panes, tips] = ["Tab", "Shift+Tab", "Enter", "F6", "F10"].map(|key| key_code(write, key));
    let said = if web || os == OperatingSystem::Mac {
        tl!("On the drawing, {tab} and {back} move an outline from shape to shape, and {enter} selects the outlined shape. \
             {panes} leads to the Shapes window and the panes.")
    } else {
        tl!("On the drawing, {tab} and {back} move an outline from shape to shape, and {enter} selects the outlined shape. \
             {panes} leads to the Shapes window and the panes, and Alt or {key} to the ribbon.")
    };
    let said = said.replace("{tab}", &tab).replace("{back}", &back).replace("{enter}", &enter);
    let said = said.replace("{panes}", &panes).replace("{key}", &tips);
    format!("{said}\n\n")
}

fn shortcuts(os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> String {
    let mut by_menu: BTreeMap<&'static str, BTreeMap<String, Vec<String>>> = BTreeMap::new();
    for listed in crate::commands::shortcuts::key_list(os, web) {
        if !known(listed.command) {
            continue;
        }
        let keys = by_menu.entry(menu_of(listed.command)).or_default().entry(name_of(listed.command, listed.params)).or_default();
        let key = key_code(write, listed.key);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let mut out = format!(
        "{}\n\n",
        tl!("The keys of this window, as this computer writes them. A key also works where the ribbon or a menu shows its command.")
    );
    out.push_str(&walk_keys(os, web, write));
    let or = format!(" {} ", tl!("or"));
    for (menu, names) in by_menu {
        out.push_str(&format!("## {} {{#keys-{}}}\n\n", escaped(label_shown(menu)), slug(menu)));
        for (name, keys) in names {
            out.push_str(&format!("- {}: {}\n", escaped(&name), keys.join(&or)));
        }
        out.push('\n');
    }
    out
}

/// Whether a command can run with no value typed: it takes nothing, or every key it takes may be left out. The params doc is
/// prose, and `may_be_left_out` reads from the words of a description, or from the browser version's short form, whether its key may be left out.
pub(super) fn runnable(params: &str) -> bool {
    params == "none" || params.split(';').all(|entry| may_be_left_out(entry.split_once(':').map_or("", |(_, doc)| doc)))
}

/// The description the tips table gives a control, or its command where the control runs it with no values.
fn description(ctl: &Ctl) -> Option<&'static str> {
    let tips = diacraft_help::embedded().tips();
    let by_command = || ctl.command.filter(|_| ctl.args.is_empty()).and_then(|c| tips.get(c));
    tips.get(ctl.id).or_else(by_command).map(|tip| context_text("tip", tip.description.as_str()))
}

/// The menu inside the menu of `top` that `ctl` is a row of: a row such as "25%" says nothing without the menu's name.
fn submenu_of(top: &'static Ctl, ctl: &Ctl) -> Option<&'static Ctl> {
    top.items.iter().find(|menu| menu.items.iter().any(|row| std::ptr::eq(row, ctl)))
}

fn command_row(write: KeyWriter<'_>, label: &str, key: Option<&str>, describes: Option<&str>) -> String {
    let mut row = format!("- **{}**", escaped(label));
    if let Some(key) = key {
        row.push_str(&format!(" {}", key_code(write, key)));
    }
    if let Some(describes) = describes {
        row.push_str(&format!(": {}", escaped(describes)));
    }
    row.push('\n');
    row
}

/// The commands no control reaches that a person can run: in a menu, not a query, and nothing to type. The id, label, menu path of each.
pub(super) fn unreached() -> Vec<(&'static str, &'static str, &'static [&'static str])> {
    let reached: BTreeSet<&str> = spec::all_tabs()
        .into_iter()
        .flat_map(|tab| tab.groups.iter())
        .flat_map(controls_of)
        .filter_map(|(_, ctl)| ctl.command.filter(|command| known(command) && ctl.kind != Kind::Heading))
        .collect();
    let engine = command_specs().iter().filter(|c| c.journal && !c.menu.is_empty()).map(|c| (c.id, c.label, c.menu, c.params));
    let window = ui_commands().filter(|c| !c.menu.is_empty()).map(|c| (c.id, c.label, c.menu, c.params));
    engine
        .chain(window)
        .filter(|(id, _, _, params)| !reached.contains(id) && runnable(params))
        .map(|(id, label, menu, _)| (id, label, menu))
        .collect()
}

fn commands(os: OperatingSystem, web: bool, write: KeyWriter<'_>) -> String {
    let mut out = format!("{}\n\n", tl!("Every command of the ribbon by tab and group, and after them the commands no control reaches."));
    for tab in spec::all_tabs() {
        let mut tab_text = String::new();
        for group in tab.groups {
            let mut seen: Vec<(&str, &str)> = Vec::new();
            let mut rows = String::new();
            for (top, ctl) in controls_of(group) {
                let Some(command) = ctl.command.filter(|c| known(c) && ctl.kind != Kind::Heading) else { continue };
                if seen.iter().any(|(c, a)| *c == command && *a == ctl.args) {
                    continue;
                }
                seen.push((command, ctl.args));
                let key = crate::commands::shortcuts::key_for(os, web, command, ctl.args);
                let label = submenu_of(top, ctl).map_or_else(|| ctl.caption().to_owned(), |menu| format!("{}: {}", menu.caption(), ctl.caption()));
                rows.push_str(&command_row(write, &label, key, description(ctl)));
            }
            if !rows.is_empty() {
                let anchor = slug(&format!("{}-{}", tab.id, group.id));
                tab_text.push_str(&format!("### {} {{#{anchor}}}\n\n{rows}\n", escaped(group.caption())));
            }
        }
        if !tab_text.is_empty() {
            out.push_str(&format!("## {} {{#{}}}\n\n{tab_text}", escaped(ribbon_label_in(RIBBON_TAB, tab.label)), slug(tab.id)));
        }
    }
    let mut others: Vec<(String, String)> = Vec::new();
    for (id, label, menu) in unreached() {
        let key = crate::commands::shortcuts::key_for(os, web, id, "");
        let describes = diacraft_help::embedded().tips().get(id).map(|tip| context_text("tip", tip.description.as_str()));
        let place = menu.iter().map(|menu| label_shown(menu)).collect::<Vec<_>>().join(", ");
        let label = label_shown(label);
        let row = command_row(write, label, key, describes.or(Some(place.as_str())));
        others.push((label.to_owned(), row));
    }
    others.shared_sort();
    if !others.is_empty() {
        out.push_str(&format!("## {} {{#other-commands}}\n\n", escaped(tl!("Other commands"))));
        for (_, row) in others {
            out.push_str(&row);
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/help/generated/tests.rs"]
mod tests;
