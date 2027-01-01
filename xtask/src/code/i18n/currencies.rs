//! `cargo xtask i18n currencies --cldr <DIR> [--check]`: the names of currencies of Unicode CLDR, written as the rows of the context `currency`
//! into the catalog of each of the nine languages whose folder is there.

mod cldr;
mod names;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use diacraft_i18n::Catalogs;

use super::LOCALES;
use super::catalog::Catalog;
use super::extract::escape;
use super::form;
use crate::generators::langdata::PINS;
use names::Name;

/// The context of the rows.
const CONTEXT: &str = "currency";

/// What the command says of a mistake in its arguments.
const USAGE: &str = "usage: cargo xtask i18n currencies --cldr <DIR> [--check], where <DIR> is the folder CLDR's JSON archive unpacks to";

/// The languages: DiaCraft's code, CLDR's folder, and whether a name in a list of that language starts with a capital. A list of the window starts
/// every entry with a capital; Japanese and Chinese have none.
const LANGUAGES: [(&str, &str, bool); 9] = [
    ("da", "da", true),
    ("de", "de", true),
    ("es", "es", true),
    ("fr", "fr", true),
    ("it", "it", true),
    ("pt-br", "pt", true),
    ("sv", "sv", true),
    ("ja", "ja", false),
    ("zh-hans", "zh-Hans", false),
];

/// The names CLDR has not, written by hand: the language, the code, the name.
const BY_HAND: [(&str, &str, &str); 2] = [("it", "XEU", "Unità di conto europea"), ("it", "MZM", "Metical mozambicano")];

/// The words the head of a catalog begins with where it says where the currency rows come from.
const HEAD_START: &str = "# The rows of the context `currency`";

struct Options {
    cldr: PathBuf,
    check: bool,
}

/// The rows of one language, by its code: the English name and the translation.
type LanguageRows = (&'static str, BTreeMap<String, String>);

/// Writes the rows, or with `--check` says which catalogs differ from what CLDR gives. Nothing is written when a name is missing or two are alike.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    let options = parse_args(args)?;
    let names = names::read(root)?;
    cldr::check_release(&options.cldr)?;
    let rows = translate(root, &options.cldr, &names)?;
    if options.check {
        return check(root, &rows);
    }
    for (code, translated) in &rows {
        let mut catalog = Catalog::read(root, code)?;
        set_rows(&mut catalog, translated);
        catalog.write(root, code)?;
    }
    println!("i18n currencies: {} names in each of {} catalogs", names.len(), rows.len());
    Ok(())
}

/// The rows of each language whose folder is there, by code: the English name and the translation.
fn translate(root: &Path, dir: &Path, names: &[Name]) -> Result<Vec<LanguageRows>, String> {
    let mut out = Vec::new();
    let mut problems = Vec::new();
    for (code, folder, capital) in LANGUAGES {
        if !root.join(LOCALES).join(code).is_dir() {
            continue;
        }
        match language(code, capital, &cldr::names(dir, folder)?, names) {
            Ok(rows) => out.push((code, rows)),
            Err(why) => problems.push(why),
        }
    }
    if !problems.is_empty() {
        return Err(format!("i18n currencies:\n  {}", problems.join("\n  ")));
    }
    if out.is_empty() {
        return Err(format!("i18n currencies: {LOCALES} holds no folder of a language"));
    }
    Ok(out)
}

/// The rows of one language, from CLDR's names of its codes.
fn language(code: &str, capital: bool, cldr: &BTreeMap<String, String>, names: &[Name]) -> Result<BTreeMap<String, String>, String> {
    let mut rows = BTreeMap::new();
    let mut held: BTreeMap<String, &str> = BTreeMap::new();
    let mut missing = Vec::new();
    for name in names {
        let from_cldr = cldr.get(&name.code).filter(|found| !found.trim().is_empty() && **found != name.code);
        let by_hand = BY_HAND.iter().find(|(language, of, _)| *language == code && *of == name.code).map(|(_, _, by_hand)| *by_hand);
        let Some(found) = from_cldr.map(String::as_str).or(by_hand) else {
            missing.push(name.code.as_str());
            continue;
        };
        let translation = if capital { capitalized(found) } else { found.to_owned() };
        if let Some(why) = form::refused(code, &name.english, &translation) {
            return Err(format!("{code}: {}: {why}: `{translation}`", name.code));
        }
        if let Some(other) = held.insert(translation.to_lowercase(), &name.english) {
            return Err(format!("{code}: `{other}` and `{}` have the same name `{translation}`", name.english));
        }
        rows.insert(name.english.clone(), translation);
    }
    if !missing.is_empty() {
        return Err(format!("{code}: no name for {}", missing.join(", ")));
    }
    readable(code, &rows)?;
    Ok(rows)
}

/// Refuses rows that the programs' reader of catalogs would leave out.
fn readable(code: &str, rows: &BTreeMap<String, String>) -> Result<(), String> {
    let text: String = rows.iter().map(|(english, name)| format!("{CONTEXT}\t{}\t{}\n", escape(english), escape(name))).collect();
    match Catalogs::from_owned(code, &text).problems().first() {
        Some(problem) => Err(format!("{code}: {problem}")),
        None => Ok(()),
    }
}

/// Puts `rows` in the place of the catalog's currency rows, and says in its head where they come from.
fn set_rows(catalog: &mut Catalog, rows: &BTreeMap<String, String>) {
    catalog.rows.retain(|(context, _), _| context != CONTEXT);
    catalog.rows.extend(rows.iter().map(|(english, name)| ((CONTEXT.to_owned(), english.clone()), escape(name))));
    catalog.head = head(&catalog.head);
}

/// `head` with the line that says where the currency rows come from, before the line that says what a row is, else at its end.
fn head(head: &str) -> String {
    let line = format!(
        "{HEAD_START} are the names of Unicode CLDR {} (Unicode-3.0), written by `cargo xtask i18n currencies`; see ATTRIBUTION.md.\n",
        PINS.cldr_release
    );
    let mut lines: Vec<String> = head.lines().filter(|held| !held.starts_with(HEAD_START)).map(|held| format!("{held}\n")).collect();
    let at = lines.iter().position(|held| held.starts_with("# A row is:")).unwrap_or(lines.len());
    lines.insert(at, line);
    lines.concat()
}

/// Fails naming each catalog whose currency rows are not `rows`.
fn check(root: &Path, rows: &[LanguageRows]) -> Result<(), String> {
    let mut differ = Vec::new();
    for (code, translated) in rows {
        let held: BTreeMap<String, String> = Catalog::read(root, code)?
            .rows
            .into_iter()
            .filter(|((context, _), _)| context == CONTEXT)
            .map(|((_, english), name)| (english, name))
            .collect();
        if held.len() != translated.len() || translated.iter().any(|(english, name)| held.get(english) != Some(&escape(name))) {
            differ.push(*code);
        }
    }
    if differ.is_empty() {
        println!("i18n currencies: ok ({} catalogs)", rows.len());
        return Ok(());
    }
    Err(format!(
        "i18n currencies: run the command without --check to write them; these catalogs differ from CLDR {}: {}",
        PINS.cldr_release,
        differ.join(", ")
    ))
}

/// `name` with a capital first letter.
fn capitalized(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
}

/// The arguments: `--cldr <DIR>` and `--check`.
fn parse_args(args: &[&str]) -> Result<Options, String> {
    let (mut cldr, mut check) = (None, false);
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        match *arg {
            "--check" => check = true,
            "--cldr" => cldr = Some(PathBuf::from(rest.next().ok_or_else(|| format!("--cldr needs a path\n{USAGE}"))?)),
            other => return Err(format!("unknown option `{other}`\n{USAGE}")),
        }
    }
    Ok(Options { cldr: cldr.ok_or_else(|| format!("--cldr <DIR> is needed\n{USAGE}"))?, check })
}
