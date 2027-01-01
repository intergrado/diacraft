//! The source check of the window's words: a string literal that holds a letter is a word of a macro or of a table of commands, an id, a key or a line of the allowlist.
//!
//! Every source of the window is judged but what a prefix of `i18n/app/not-yet/` covers. A literal that is marked and never looked up where it is drawn is not
//! seen here: the window's audit in the pseudo language sees it.

use std::collections::{BTreeMap, BTreeSet};

use super::areas::{ALLOW_FOLDER, Line, Lists, TEST_ONLY};
use super::extract::is_ribbon_file;
use super::source::{Call, Literal, literals};

/// The macros whose literals are looked up, or marked to be looked up where they are drawn. The last two are those of the reasons.
const MACROS: &[&str] = &["tl!", "tc!", "tn!", "n_!", "nc_!", "said!", "counted!"];

/// The calls whose first argument is an id, and the macros of the ribbon's tables that take one.
const ID_FIRST: &[&str] =
    &["c", "g", "heading", ".k", "transparency!", "pattern!", "shadow!", "weight!", "dash!", "effect_none!", "marker!", "dash_style!"];

/// The calls whose second argument is a caption.
const CAPTION_SECOND: &[&str] = &["g", "heading", "transparency!", "pattern!", "shadow!", "weight!", "dash!", "effect_none!"];

/// The calls and macros whose words no person reads in the window, each with the reason. A literal anywhere inside one passes, outside the ribbon's files. A
/// name is a function or a method (`ok_or`), a macro (`panic!`) or a function of a type (`Id::new`). An area adds its own, with its reason.
const NOT_SHOWN: &[(&str, &str)] = &[
    ("Err", "an error, for a program: the reasons a person reads are translated with the messages"),
    ("ok_or", "the error of an option that holds nothing"),
    ("ok_or_else", "the error of an option that holds nothing"),
    ("map_err", "an error made of another"),
    ("expect", "the words of a panic, or the reason of a lint"),
    ("panic!", "a fault of the program"),
    ("unreachable!", "a fault of the program"),
    ("assert!", "a fault of the program"),
    ("assert_eq!", "a fault of the program"),
    ("assert_ne!", "a fault of the program"),
    ("debug_assert!", "a fault of the program"),
    ("debug_assert_eq!", "a fault of the program"),
    ("debug_assert_ne!", "a fault of the program"),
    ("log!", "a line of the log"),
    ("error!", "a line of the log"),
    ("warn!", "a line of the log"),
    ("info!", "a line of the log"),
    ("debug!", "a line of the log"),
    ("trace!", "a line of the log"),
    ("Id::new", "an id of the toolkit"),
    ("id_salt", "an id of the toolkit"),
    ("from_id_salt", "an id of the toolkit"),
    ("data_id", "an id of the toolkit"),
    ("json!", "a value a program reads"),
    ("include!", "the name of a file"),
    ("include_str!", "the name of a file"),
    ("include_bytes!", "the name of a file"),
];

/// What is wrong with the window's sources `files` (path from the root, text): the literals outside the macros of the files no prefix covers, then the
/// prefixes and the lines of the allowlist that nothing needs.
pub fn problems(files: &[(String, String)], lists: &Lists) -> Vec<String> {
    let allow = entries(&lists.allow);
    let mut used = BTreeSet::new();
    let judged: Vec<(&str, Vec<String>)> = files
        .iter()
        .filter(|(path, _)| !TEST_ONLY.iter().any(|prefix| covers(prefix, path)))
        .map(|(path, text)| (path.as_str(), file_problems(path, text, &allow, &mut used)))
        .collect();
    let not_yet = |path: &str| lists.not_yet.iter().any(|prefix| covers(&prefix.text, path));
    let mut found: Vec<String> = judged.iter().filter(|(path, _)| !not_yet(path)).flat_map(|(_, found)| found.iter().cloned()).collect();
    found.extend(lists.not_yet.iter().filter_map(|prefix| idle(prefix, &judged)));
    found.extend(unused(&lists.allow, &used));
    found
}

/// The literals of the file at `path` outside the macros that no line of the allowlist covers. The lines that cover one go into `used`.
fn file_problems<'a>(path: &str, text: &str, allow: &BTreeMap<(&str, &str), &'a Line>, used: &mut BTreeSet<(&'a str, &'a str)>) -> Vec<String> {
    let ribbon = is_ribbon_file(path);
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    // `tl!` looks a text up with no context, and the list has the words of the ribbon's files in the context `ribbon`: the row would never be found.
    let misses_its_row = |l: &Literal| ribbon && l.callee() == "tl!";
    for literal in literals(text).iter().filter(|l| misses_its_row(l) || !passes(l) && (ribbon || !is_not_shown(l))) {
        let line = literal.line.checked_sub(1).and_then(|i| lines.get(i)).map_or("", |l| l.trim());
        if let Some(entry) = allow.get(&(path, line)) {
            used.extend(key(entry));
            continue;
        }
        let how = if ribbon {
            format!("write it in `tc!(\"ribbon\", …)` or `n_!(…)`, or allow the line in {ALLOW_FOLDER}/ribbon.txt")
        } else {
            format!("write it in `tl!(…)`, `tc!(…)`, `tn!(…)` or `n_!(…)`, or allow the line in a list of {ALLOW_FOLDER}/")
        };
        found.push(format!("{path}:{}: `{}` is not looked up: {how}", literal.line, literal.text));
    }
    found
}

/// What is wrong with a line of the not-yet lists: it covers no file, or nothing under it needs it.
fn idle(prefix: &Line, judged: &[(&str, Vec<String>)]) -> Option<String> {
    let mut covered = judged.iter().filter(|(path, _)| covers(&prefix.text, path)).peekable();
    let at = format!("{}:{}:", prefix.list, prefix.number);
    if covered.peek().is_none() {
        return Some(format!("{at} `{}` covers no file: take the line out", prefix.text));
    }
    let done = covered.all(|(_, found)| found.is_empty());
    done.then(|| format!("{at} no file under `{}` has a word left outside a lookup: take the line out", prefix.text))
}

/// Whether the file at `path`, from the root, is under the `prefix` of the window's sources.
fn covers(prefix: &str, path: &str) -> bool {
    path.strip_prefix(super::SOURCES).and_then(|rest| rest.strip_prefix('/')).is_some_and(|rest| rest.starts_with(prefix))
}

/// The path and the line an entry of the allowlist names: `path :: whole line`.
fn key(entry: &Line) -> Option<(&str, &str)> {
    entry.text.split_once(" :: ").map(|(path, line)| (path.trim(), line.trim()))
}

/// The entries of the allowlist by what they name.
fn entries(allow: &[Line]) -> BTreeMap<(&str, &str), &Line> {
    allow.iter().filter_map(|entry| Some((key(entry)?, entry))).collect()
}

/// The lines of the allowlist that cover no literal, and those that are no entry.
fn unused<'a>(allow: &'a [Line], used: &'a BTreeSet<(&str, &str)>) -> impl Iterator<Item = String> + 'a {
    allow.iter().filter_map(move |entry| {
        let at = format!("{}:{}:", entry.list, entry.number);
        match key(entry) {
            Some(named) if used.contains(&named) => None,
            Some((path, line)) => Some(format!("{at} the entry `{path} :: {line}` covers no line that needs it")),
            None => Some(format!("{at} `{}` is not `path :: whole line`", entry.text)),
        }
    })
}

/// Whether `literal` may stand outside a macro.
pub fn passes(literal: &Literal) -> bool {
    let plain = without_placeholders(&literal.text);
    if !plain.chars().any(char::is_alphabetic) || MACROS.contains(&literal.callee()) || is_listed_by_a_table(literal) {
        return true;
    }
    if is_caption_place(literal) {
        return false;
    }
    is_id_place(literal) || literal.text.starts_with("{\"") || is_id(&plain) || is_key(&plain)
}

/// Whether `literal` is a field of a row of a table of the window's commands, at any depth: the list takes the name and the menu from the table, and the parameters are read by
/// programs.
fn is_listed_by_a_table(literal: &Literal) -> bool {
    literal.calls.iter().any(|call| call.callee.as_deref() == Some("UiCommand"))
}

/// Whether `literal` is inside a call or a macro of [`NOT_SHOWN`], at any depth.
fn is_not_shown(literal: &Literal) -> bool {
    literal.calls.iter().any(|call| NOT_SHOWN.iter().any(|(name, _)| is_call_of(call, name)))
}

/// Whether the bracket `call` is that of `name`: of a function or a method, of a macro, or of `Type::function`.
fn is_call_of(call: &Call, name: &str) -> bool {
    let callee = call.callee.as_deref().unwrap_or_default();
    match name.split_once("::") {
        Some((of, function)) => call.of.as_deref() == Some(of) && callee == function,
        None => callee.strip_prefix('.').unwrap_or(callee) == name,
    }
}

/// A place the ribbon's tables give a caption: never an id, whatever the text looks like.
fn is_caption_place(literal: &Literal) -> bool {
    let arg = literal.call().map_or(0, |c| c.arg);
    let callee = literal.callee();
    (arg == 0 && matches!(callee, ".l" | ".g"))
        || (arg == 1 && CAPTION_SECOND.contains(&callee))
        || (literal.field.as_deref() == Some("label") && matches!(callee, "Tab" | "Group"))
        || (literal.field.as_deref() == Some("text") && callee == "Caption")
}

/// A place that takes an id, a key or a word that is never shown.
fn is_id_place(literal: &Literal) -> bool {
    let arg = literal.call().map_or(0, |c| c.arg);
    (arg == 0 && ID_FIRST.contains(&literal.callee()))
        || matches!(literal.field.as_deref(), Some("id" | "key"))
        || literal.callee() == "ContainerMargin"
}

/// Whether `text` reads as an id: no white space, and either lower case first (a command, a parameter, a file) or CamelCase with
/// two capitals or more.
fn is_id(text: &str) -> bool {
    let id_character = |c: char| c.is_ascii_alphanumeric() || "_-.:/#@".contains(c);
    if !text.chars().all(id_character) {
        return false;
    }
    text.chars().next().is_some_and(|c| !c.is_ascii_uppercase()) || text.chars().filter(char::is_ascii_uppercase).count() >= 2
}

/// Whether `text` is a KeyTip (`H`, `M1`) or a shortcut (`Ctrl+S`).
fn is_key(text: &str) -> bool {
    let tip = text.len() <= 3 && text.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit());
    tip || (text.contains('+') && !text.contains(char::is_whitespace))
}

/// `text` without its `{…}` placeholders.
fn without_placeholders(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut depth = 0usize;
    for c in text.chars() {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            other if depth == 0 => out.push(other),
            _ => {}
        }
    }
    out
}
