//! The day of the release, written by one command into the pages and into the catalogs of every language: `cargo xtask site --day YYYY-MM-DD`.
//!
//! The day stands in the title block and in the newest entry of the changelog page, and in the state of the release on the home page. A row of a catalog is found by its
//! English words, so the day changes on both sides of a row, on the right as the language writes a day.

use std::fs;
use std::path::{Path, PathBuf};

use jiff::civil::Date;

use super::changelog_day::{RELEASE_DATE, TITLE_DATE, field, time, title_date};
use super::{languages, parts, seo};

/// What stands in the place of the day until it is known.
const OPEN: &str = "@DATE@";

/// The opening of the state of the release on the home page, to the attribute that marks it.
const STATE: &str = "class=\"release-state\"";

const GERMAN: [&str; 12] = ["Januar", "Februar", "März", "April", "Mai", "Juni", "Juli", "August", "September", "Oktober", "November", "Dezember"];
const SPANISH: [&str; 12] =
    ["enero", "febrero", "marzo", "abril", "mayo", "junio", "julio", "agosto", "septiembre", "octubre", "noviembre", "diciembre"];
const FRENCH: [&str; 12] = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
const PORTUGUESE: [&str; 12] =
    ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho", "agosto", "setembro", "outubro", "novembro", "dezembro"];

/// The day the texts have and the one they get.
struct Change {
    /// `None` while the place of the day is open.
    old: Option<Date>,
    new: Date,
}

impl Change {
    /// The words of the old day and of the new one in the language `code`; `None` for a language whose days this file cannot write.
    fn words(&self, code: &str) -> Option<(String, String)> {
        let old = match self.old {
            Some(date) => in_words(code, date)?,
            None => OPEN.to_owned(),
        };
        Some((old, in_words(code, self.new)?))
    }
}

/// Writes `day` into the changelog page and the home page of `dir`, the site's folder, and into the catalogs of those pages of every language of the repository at `root`.
/// Nothing is written when one of them has no place for it. Gives the files that changed.
pub(super) fn set(root: &Path, dir: &Path, day: &str) -> Result<Vec<String>, String> {
    if !seo::valid_date(day) {
        return Err(format!("`{day}` is not a day of the calendar written YYYY-MM-DD"));
    }
    let new = day.parse::<Date>().map_err(|e| format!("`{day}`: {e}"))?;
    let page = read(&dir.join("changelog.html"))?;
    let old = old_day(&page)?;
    let change = Change { old, new };
    let (was, is) = change.words("en").ok_or("the English day cannot be written")?;
    let home = read(&dir.join("index.html"))?;
    let state = state_of(&home)?;
    if !state.contains(&was) {
        return Err(format!("site/index.html: the state of the release says {state:?}, and the changelog's title block says {was:?}"));
    }
    let new_state = state.replacen(&was, &is, 1);
    let mut made = vec![
        (dir.join("changelog.html"), changelog(&page, &marked(old, &was), &marked(Some(new), &is))?),
        (dir.join("index.html"), home.replacen(&format!(">{state}<"), &format!(">{new_state}<"), 1)),
    ];
    for code in languages::codes(root)? {
        let folder = root.join(languages::CATALOGS).join(&code);
        for (name, from, to) in [("changelog.tsv", was.as_str(), is.as_str()), ("index.tsv", state, new_state.as_str())] {
            let path = folder.join(name);
            if path.is_file() {
                let text = read(&path)?;
                made.push((path, catalog(&format!("{code}/{name}"), &code, &text, (from, to), &change)?));
            }
        }
    }
    write_changed(root, made)
}

/// The day that the title block of the changelog page has now: `None` while its place is open.
fn old_day(page: &str) -> Result<Option<Date>, String> {
    let (datetime, shown) = title_date(page).and_then(time).ok_or("site/changelog.html: the title block has no day")?;
    if shown == OPEN {
        return Ok(None);
    }
    datetime.parse().map(Some).map_err(|e| format!("site/changelog.html: the day `{datetime}` of the title block: {e}"))
}

/// The changelog page with the element `new` for the element `old` of the day, in its title block and in its newest entry.
fn changelog(page: &str, old: &str, new: &str) -> Result<String, String> {
    let newest = field(page, RELEASE_DATE).unwrap_or_default();
    if title_date(page) != Some(old) || newest != old {
        return Err(format!("site/changelog.html: the title block and the newest entry do not both say {old}: the newest entry says {newest:?}"));
    }
    let titled = page.replacen(&format!("{TITLE_DATE}{old}"), &format!("{TITLE_DATE}{new}"), 1);
    Ok(titled.replacen(&format!("{RELEASE_DATE}{old}"), &format!("{RELEASE_DATE}{new}"), 1))
}

/// The words of the state of the release on the home page.
fn state_of(home: &str) -> Result<&str, String> {
    let words = home.split_once(STATE).and_then(|(_, rest)| rest.split_once('>')).and_then(|(_, rest)| rest.split_once('<'));
    words.map(|(words, _)| words).ok_or_else(|| "site/index.html: no state of the release (`release-state`)".to_owned())
}

/// The text of a catalog with the row of the English words `from` made one of the words `to`, its day changed on both sides. A catalog with no such row stays as it is: the
/// page then shows that piece in English, which the check of a release refuses.
fn catalog(name: &str, code: &str, text: &str, (from, to): (&str, &str), change: &Change) -> Result<String, String> {
    let row = format!("\t{from}\t");
    let mut out = String::with_capacity(text.len());
    for (n, line) in text.split_inclusive('\n').enumerate() {
        let Some(translation) = line.strip_prefix(&row) else {
            out.push_str(line);
            continue;
        };
        let (was, is) = change.words(code).ok_or_else(|| {
            format!("i18n/site/{name}: how `{code}` writes a day is not known: add its months and their order to xtask/src/site/release_day.rs")
        })?;
        if !translation.contains(&was) {
            return Err(format!(
                "i18n/site/{name}: line {}: the translation does not say {was:?}, the day of its English words",
                n.saturating_add(1)
            ));
        }
        out.push_str(&format!("\t{to}\t{}", translation.replacen(&was, &is, 1)));
    }
    Ok(out)
}

/// The element of a day in the changelog page.
fn marked(date: Option<Date>, words: &str) -> String {
    format!("<time datetime=\"{}\">{words}</time>", date.map_or_else(|| OPEN.to_owned(), |date| date.to_string()))
}

/// `date` as the language `code` writes a day with the name of its month.
fn in_words(code: &str, date: Date) -> Option<String> {
    let (day, year) = (date.day(), date.year());
    let month = |names: &[&'static str; 12]| usize::try_from(date.month()).ok().and_then(|n| names.get(n.checked_sub(1)?).copied());
    let first = |mark: &str| if day == 1 { format!("1{mark}") } else { day.to_string() };
    Some(match code {
        "en" => jiff::fmt::strtime::format("%-d %B %Y", date).ok()?,
        "de" => format!("{day}. {} {year}", month(&GERMAN)?),
        "es" => format!("{day} de {} de {year}", month(&SPANISH)?),
        "fr" => format!("{} {} {year}", first("er"), month(&FRENCH)?),
        "pt-br" => format!("{} de {} de {year}", first("º"), month(&PORTUGUESE)?),
        _ => return None,
    })
}

fn read(path: &Path) -> Result<String, String> {
    let bytes = parts::read_bounded(path, super::PAGE_BUDGET)?;
    String::from_utf8(bytes).map_err(|_| format!("{}: expected UTF-8", path.display()))
}

/// Writes each text of `made` that its file does not hold already, and gives the names of those files.
fn write_changed(root: &Path, made: Vec<(PathBuf, String)>) -> Result<Vec<String>, String> {
    let mut changed = Vec::new();
    for (path, text) in made {
        if read(&path)? != text {
            fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
            changed.push(path.strip_prefix(root).unwrap_or(&path).display().to_string());
        }
    }
    Ok(changed)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/release_day/tests.rs"]
mod tests;
