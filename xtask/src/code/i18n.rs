//! The list of the window's words that are translated, and the check that the window's words go through the lookup.
//!
//! `cargo xtask i18n extract` writes [`LIST`] from the lookup and marker macros of `crates/ui-egui/src` and of [`extract::CONTENT_SOURCES`] ([`extract`]), from the
//! tables of the commands, the tips and the sections of help, whose English is their key, and from the two help pages of the programs ([`cli`]). The reasons a person
//! can meet come from the calls of the engine and the window that make them ([`reasons`]).
//! `cargo xtask i18n` fails when the list is stale, when a word of the window is written outside a macro in a file that is judged
//! ([`lint`], [`areas`]), when a reason is written so that no row can stand for it, or when a row is in British spelling ([`spelling::list`]). `cargo xtask i18n report` says what each language's catalog lacks of the list ([`report`]), and
//! `cargo xtask i18n release` fails on it ([`release`]). The translation tasks work from the list: [`sheet`] writes the rows a catalog lacks,
//! [`fill`] writes a catalog from the numbered translations, and [`currencies`] writes the names of currencies from Unicode CLDR.
//!
//! The translations of the help and of the website go the same way ([`pages`]): `report` and `release` judge them too, and `sheet` and `fill` take
//! them with `--help` and `--site`.

pub mod areas;
pub mod cli;
pub mod currencies;
pub mod extract;
pub mod fill;
pub mod lint;
pub mod pages;
pub mod reasons;
pub mod release;
pub mod report;
pub mod sheet;
pub mod source;
pub mod width;

mod catalog;
mod form;
mod language;
mod tables;

use std::path::{Path, PathBuf};

use crate::pages::docs_check::style::spelling;

/// The list of the words, a row for each: context, English, places, note.
pub const LIST: &str = "i18n/app/source.tsv";

/// The folder of the catalogs, one folder for each language's code.
pub const LOCALES: &str = "i18n/app/locales";

/// The name of a language's catalog in its folder.
pub const CATALOG: &str = "diacraft.tsv";

/// The folder of the window's sources: the list takes its macros, and the lint judges it.
const SOURCES: &str = "crates/ui-egui/src";

/// The most source files of one walk, so that a strange tree cannot make it run without end.
const MOST_FILES: usize = 10_000;

/// `cargo xtask i18n [extract|check|report|release|sheet|fill|currencies]`, of a tree with no website.
pub fn run(root: &Path, args: &[&str]) -> Result<(), String> {
    run_with(root, args, &|| Ok(Vec::new()))
}

/// [`run`] with the reader of the website's pages, which `report`, `release`, `sheet` and `fill` need for the website.
pub fn run_with(root: &Path, args: &[&str], site: &pages::Site<'_>) -> Result<(), String> {
    match args {
        ["extract"] => write_list(root),
        [] | ["check"] => check(root),
        ["report"] => print_report(root, site),
        ["release"] => release_all(root, site),
        ["sheet", code, out, chosen @ ..] if !chosen.is_empty() => {
            println!("{}", pages::sheet::run(root, code, Path::new(out), &pages::select::Selection::parse(chosen)?, site)?);
            Ok(())
        }
        ["fill", code, file, chosen @ ..] if !chosen.is_empty() => {
            for line in pages::fill::run(root, code, Path::new(file), &pages::select::Selection::parse(chosen)?, site)? {
                println!("{line}");
            }
            Ok(())
        }
        ["sheet", code, out] => sheet::run(root, code, Path::new(out)),
        ["fill", code, file] => fill::run(root, code, Path::new(file)),
        ["currencies", rest @ ..] => currencies::run(root, rest),
        other => Err(format!(
            "unknown arguments `{}`: `extract` writes {LIST}, `check` (the default) verifies it and the source, `report` says what each catalog lacks, `release` fails on it, \
             `sheet <code> <FILE>` writes the rows a catalog lacks, `fill <code> <FILE>` writes a catalog from them (both with `--help [<topic>…]` and `--site [<page>…]` \
             for the help and the website), `currencies --cldr <DIR> [--check]` writes the names of currencies",
            other.join(" ")
        )),
    }
}

/// Writes [`LIST`] from the source as it is.
fn write_list(root: &Path) -> Result<(), String> {
    let rows = listed(root)?;
    let path = root.join(LIST);
    std::fs::write(&path, extract::table(&rows)).map_err(|e| format!("{}: {e}", path.display()))?;
    println!("i18n: {} rows in {LIST}", rows.len());
    Ok(())
}

/// Prints what each offered language's catalog lacks of the list the source makes, and what it holds that the list has not, then what the help and the website
/// lack. It fails only when a file cannot be read.
fn print_report(root: &Path, site: &pages::Site<'_>) -> Result<(), String> {
    let rows = listed(root)?;
    print!("{}", report::text(&report::shares(root, &rows)?, rows.len()));
    print!("{}", pages::report::text(root, site)?);
    Ok(())
}

/// The rows of the list, made from the source as it is: those of the macros ([`extract`]), those of the tables of commands, tips and help sections, those of the
/// two help pages of the programs ([`cli`]) and those of the reasons ([`reasons`]).
pub fn listed(root: &Path) -> Result<extract::Rows, String> {
    with_reasons(root, reasons::Reasons::read(root)?.rows)
}

/// The rows of the list, with those of the `reasons` read already.
fn with_reasons(root: &Path, reasons: extract::Rows) -> Result<extract::Rows, String> {
    let files = read_listed(root)?;
    let mut rows = extract::rows(&files)?;
    tables::add(root, &files, &mut rows)?;
    rows.extend(reasons);
    cli::add(&mut rows, &cli::read(root)?);
    Ok(rows)
}

/// What stands in the way of a release: of the window's words, then of the help and of the website.
fn release_all(root: &Path, site: &pages::Site<'_>) -> Result<(), String> {
    let window = release::run(root);
    let found = pages::gate::problems(root, site)?;
    if found.is_empty() {
        return window;
    }
    let mut said = window.err().map(|why| format!("{why}\n")).unwrap_or_default();
    said.push_str(&format!("i18n release, help and website:\n{}", found.join("\n")));
    Err(said)
}

/// Fails when [`LIST`] is not what the source makes, when the lint finds a word outside the lookups, when a reason can be no row, or when a row's English is in British spelling.
pub fn check(root: &Path) -> Result<(), String> {
    let mut problems = Vec::new();
    let files = read_sources(root)?;
    let reasons = reasons::Reasons::read(root)?;
    let rows = with_reasons(root, reasons.rows)?;
    let held = std::fs::read_to_string(root.join(LIST)).map_err(|e| format!("{LIST}: {e}"))?;
    let made = extract::table(&rows);
    if held != made {
        problems.push(format!("{LIST} is not what the source makes: run `cargo xtask i18n extract` and commit it"));
    }
    problems.extend(lint::problems(&files, &areas::Lists::read(root)?));
    problems.extend(cli::problems(&cli::read(root)?));
    problems.extend(reasons.problems);
    problems.extend(spelling::list::problems(LIST, &made, &spelling::names(root)?));
    if problems.is_empty() {
        println!("i18n: ok ({} rows)", rows.len());
        return Ok(());
    }
    Err(format!("i18n:\n  {}", problems.join("\n  ")))
}

/// Every Rust source of [`SOURCES`] that is not test code: its path from the root, and its text. Sorted by path.
pub fn read_sources(root: &Path) -> Result<Vec<(String, String)>, String> {
    read_under(root, &[SOURCES])
}

/// Every source the list is made from: those of [`read_sources`] and those of [`extract::CONTENT_SOURCES`]. A tree that holds only a window has no content of the latter.
pub fn read_listed(root: &Path) -> Result<Vec<(String, String)>, String> {
    let mut sources = read_sources(root)?;
    let held: Vec<&str> = extract::CONTENT_SOURCES.iter().copied().filter(|place| root.join(place).exists()).collect();
    sources.extend(read_under(root, &held)?);
    Ok(sources)
}

/// Every Rust source in `places`, a folder or a file from the root each, that is not test code. Sorted by path.
fn read_under(root: &Path, places: &[&str]) -> Result<Vec<(String, String)>, String> {
    let mut found: Vec<PathBuf> = Vec::new();
    for place in places {
        let start = root.join(place);
        if start.is_file() {
            found.push(start);
        } else {
            walk(start, place, &mut found)?;
        }
    }
    let mut sources = Vec::with_capacity(found.len());
    for path in found {
        let relative = path.strip_prefix(root).map_err(|_| format!("{} is outside the repository", path.display()))?;
        let relative = relative.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/");
        if crate::release::brands::is_test_path(&relative) {
            continue;
        }
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{relative}: {e}"))?;
        sources.push((relative, text));
    }
    sources.sort();
    Ok(without_test_modules(sources))
}

/// Adds the Rust files under `start`, the folder of `place`, to `found`.
fn walk(start: PathBuf, place: &str, found: &mut Vec<PathBuf>) -> Result<(), String> {
    let mut folders = vec![start];
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("{}: {e}", folder.display()))?;
        for entry in entries {
            let path = entry.map_err(|e| format!("{}: {e}", folder.display()))?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|x| x == "rs") {
                found.push(path);
            }
            if found.len() + folders.len() > MOST_FILES {
                return Err(format!("{place} holds more than {MOST_FILES} files and folders"));
            }
        }
    }
    Ok(())
}

/// `sources` without the files of the modules they declare behind `#[cfg(test)]` or `#[cfg(kani)]`.
fn without_test_modules(sources: Vec<(String, String)>) -> Vec<(String, String)> {
    let held: Vec<String> =
        sources.iter().flat_map(|(path, text)| source::test_modules(path, text).into_iter().map(|module| module_stem(&module.file))).collect();
    sources
        .into_iter()
        .filter(|(path, _)| !held.iter().any(|at| path.strip_prefix(at.as_str()).is_some_and(|rest| rest == ".rs" || rest.starts_with('/'))))
        .collect()
}

/// The place of the module in the file at `file`: the file without its extension, or the folder of a `mod.rs`.
fn module_stem(file: &str) -> String {
    file.strip_suffix("/mod.rs").or_else(|| file.strip_suffix(".rs")).unwrap_or(file).to_owned()
}
