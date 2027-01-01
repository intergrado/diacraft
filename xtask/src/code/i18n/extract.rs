//! The rows of the list of translated words: the texts of the lookup and marker macros, with their context and their places.
//!
//! The macros are `tl!`, `tc!`, `n_!`, `nc_!` and `tn!`. A macro with no context of its own (`tl!`, `n_!`) takes the context `ribbon`
//! in the ribbon and in Options, Language, and none elsewhere. A count (`tn!`) makes one row, of the context [`PLURAL`].

use std::collections::{BTreeMap, BTreeSet};

use super::source::{Literal, literals};

/// The files whose plain macros take the context `ribbon`: the ribbon and the Language page.
pub const RIBBON_FILES: &[&str] = &[
    "crates/ui-egui/src/ribbon/",
    "crates/ui-egui/src/ribbon.rs",
    "crates/ui-egui/src/backstage/options_dialog/language.rs",
    "crates/ui-egui/src/window/proof/editing_languages.rs",
    "crates/ui-egui/src/window/proof/states.rs",
];

/// The sources beside the window's whose words the list takes: the texts the built-in templates put in a drawing, and their names, texts and kinds, the names of the rule sets that the
/// ribbon lists, the names and descriptions of the reports, and the words of lists that the engine gives. A text there is marked `nc_!`, which names its context. A name ending in `/` is a folder. The lint does not judge them.
pub const CONTENT_SOURCES: &[&str] = &[
    "crates/engine/src/template/starters/",
    "crates/engine/src/template/catalogue/",
    "crates/engine/src/template/catalogue.rs",
    "crates/engine/src/template/variants.rs",
    "crates/engine/src/validate/rule_sets.rs",
    "crates/engine/src/solutions/report/defs.rs",
    // The units, families, variants, format words and folders that lists of the window show.
    "crates/engine/src/units/lengths.rs",
    "crates/engine/src/units/data_units.rs",
    "crates/engine/src/draw/page/paper.rs",
    "crates/engine/src/theme/catalogue.rs",
    "crates/engine/src/draw/data/shapedata/kind.rs",
    "crates/engine/src/stencil/model/names.rs",
    "crates/engine/src/template/sample.rs",
];

/// The context of a count's row: its English is the form for one and the form for other numbers, joined by `|`.
pub const PLURAL: &str = "@plural";

/// What the folders of [`RIBBON_FILES`] hold that is no part of the ribbon: the mini toolbar and the gallery previews.
const NOT_RIBBON_FILES: &[&str] =
    &["crates/ui-egui/src/ribbon/gallery_preview.rs", "crates/ui-egui/src/ribbon/mini_toolbar.rs", "crates/ui-egui/src/ribbon/mini_toolbar/"];

/// What a row holds besides its key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// The files that hold the text.
    pub places: BTreeSet<String>,
    /// The words of the `// i18n:` comments above its macros.
    pub notes: BTreeSet<String>,
}

/// What a literal of a macro gives the list: the key of its row, and a count's second form, whose note the row takes too.
struct Listed<'a> {
    key: (String, String),
    second: Option<&'a Literal>,
}

/// The rows by (context, English), in the order the list writes them.
pub type Rows = BTreeMap<(String, String), Row>;

/// Whether `path` is one of [`RIBBON_FILES`] and none of [`NOT_RIBBON_FILES`]: a name ending in `/` is a folder.
pub fn is_ribbon_file(path: &str) -> bool {
    let named = |list: &[&str]| list.iter().any(|f| if f.ends_with('/') { path.starts_with(f) } else { path == *f });
    named(RIBBON_FILES) && !named(NOT_RIBBON_FILES)
}

/// The rows of the macros of `files` (path from the root, text). `Err` names a macro the list cannot take yet.
pub fn rows(files: &[(String, String)]) -> Result<Rows, String> {
    let mut found = Rows::new();
    for (path, text) in files {
        let literals = literals(text);
        for literal in &literals {
            let Some(listed) = keyed(literal, &literals, path)? else { continue };
            let row = found.entry(listed.key).or_default();
            row.places.insert(path.clone());
            row.notes.extend(literal.note.clone());
            row.notes.extend(listed.second.and_then(|other| other.note.clone()));
        }
    }
    Ok(found)
}

/// The row `literal` gives the list, if it is the English text of a macro.
fn keyed<'a>(literal: &Literal, all: &'a [Literal], path: &str) -> Result<Option<Listed<'a>>, String> {
    let Some(call) = literal.call() else { return Ok(None) };
    let context = if is_ribbon_file(path) { "ribbon" } else { "" };
    let in_call = |arg: usize| all.iter().find(|l| l.call().is_some_and(|c| c.frame == call.frame && c.arg == arg));
    let one = |context: &str| Listed { key: (context.to_owned(), literal.text.clone()), second: None };
    match (literal.callee(), call.arg) {
        ("tl!" | "n_!", 0) => Ok(Some(one(context))),
        ("tc!" | "nc_!", 1) => {
            let given = in_call(0).ok_or_else(|| format!("{path}:{}: a macro whose context is not a literal", literal.line))?;
            Ok(Some(one(&given.text)))
        }
        ("tn!", 1) => {
            let other = in_call(2).ok_or_else(|| format!("{path}:{}: a count whose forms are not literals", literal.line))?;
            let english = counted(path, literal, other)?;
            Ok(Some(Listed { key: (PLURAL.to_owned(), english), second: Some(other) }))
        }
        ("tn!", 2) if in_call(1).is_none() => Err(format!("{path}:{}: a count whose forms are not literals", literal.line)),
        _ => Ok(None),
    }
}

/// The English of a count's row, `one|other`, as a catalog reads it.
fn counted(path: &str, one: &Literal, other: &Literal) -> Result<String, String> {
    let at = format!("{path}:{}:", one.line);
    if one.text.contains('|') || other.text.contains('|') {
        return Err(format!("{at} a form of a count holds a `|`, which parts the two forms in its row"));
    }
    let english = format!("{}|{}", one.text, other.text);
    match refusal(&english) {
        Some(why) => Err(format!("{at} no catalog can hold the count `{english}`: {why}")),
        None => Ok(english),
    }
}

/// What a catalog's reader says of a count's row when it leaves it out. The row is tried with the English forms as their own translation.
fn refusal(english: &str) -> Option<String> {
    let column = escape(english);
    let problem = diacraft_i18n::Catalogs::from_owned("de", &format!("{PLURAL}\t{column}\t{column}\n")).problems().into_iter().next()?;
    Some(problem.rsplit_once("line 1: ").map_or_else(|| problem.clone(), |(_, why)| why.to_owned()))
}

/// The list as it is committed.
pub fn table(rows: &Rows) -> String {
    let mut out = String::from(
        "# Generated by `cargo xtask i18n extract`; do not edit.\n\
         # A row is: context, the English text, the files that hold it, a note for the translator, separated by tabs.\n\
         # A count is one row, of the context `@plural`: its English is the text for one and the text for other numbers, joined by `|`.\n\
         # A reason, refusal or note is of the context `@msg`, and one with a count of the context `@msgplural`: each `{name}` stands for a value.\n",
    );
    for ((context, english), row) in rows {
        let places = row.places.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
        let notes = row.notes.iter().map(String::as_str).collect::<Vec<_>>().join(" ");
        out.push_str(&format!("{}\t{}\t{places}\t{}\n", escape(context), escape(english), escape(&notes)));
    }
    out
}

/// A column as a catalog writes it: `\\`, `\n` and `\t` are the only escapes.
pub fn escape(text: &str) -> String {
    text.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t")
}

/// A column as a catalog writes it, read back. Any other escape is refused.
pub fn unescape(text: &str) -> Result<String, String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.push(match chars.next() {
                Some('n') => '\n',
                Some('t') => '\t',
                Some('\\') => '\\',
                Some(other) => return Err(format!("unknown escape \\{other}")),
                None => return Err("an escape `\\` at the end".to_owned()),
            }),
            c => out.push(c),
        }
    }
    Ok(out)
}
