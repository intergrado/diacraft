//! The newest entry of the changelog page, which `cargo xtask site --release` holds to the workspace's version and a day in the form the older entries have.

use std::path::Path;

use super::parts;
use super::seo;

/// The changelog page in the site's folder.
const PAGE: &str = "changelog.html";

/// The file the errors name.
const SHOWN: &str = "site/changelog.html";

/// The most bytes of the changelog page that are read.
const MAX_PAGE: u64 = super::PAGE_BUDGET;

/// The start of a release's section, the newest first.
const SECTION: &str = "<section id=\"release-";

/// The opening of the day under a release's heading.
pub(super) const RELEASE_DATE: &str = "<p class=\"release-date\">";

/// The start of the day in the page's title block.
pub(super) const TITLE_DATE: &str = "<dt>Date</dt><dd>";

/// Refuses a changelog page whose newest entry is not `version` with a day, as `cargo xtask site --release` requires.
pub(super) fn check(dir: &Path, version: &str) -> Result<(), String> {
    let path = dir.join(PAGE);
    let bytes = parts::read_bounded(&path, MAX_PAGE)?;
    let text = String::from_utf8(bytes).map_err(|_| format!("{SHOWN}: expected UTF-8"))?;
    check_text(&text, version)
}

/// The check of the page's text: the title block's day when it has one, and the newest entry's version and day.
fn check_text(page: &str, version: &str) -> Result<(), String> {
    if let Some(inner) = title_date(page) {
        day(inner, version, "the title block")?;
    }
    let Some((_, rest)) = page.split_once(SECTION) else {
        return Err(format!("{SHOWN}: no release entry for {version} stands in the page"));
    };
    let body = rest.split_once('>').map_or(rest, |(_, body)| body);
    let body = body.split_once("</section>").map_or(body, |(body, _)| body);
    heading(body, version)?;
    let Some(inner) = field(body, RELEASE_DATE) else {
        return Err(format!("{SHOWN}: the newest entry for {version} has no day in the form the older entries have"));
    };
    day(inner, version, "the newest entry")
}

/// Refuses a newest entry whose heading does not name `version`.
fn heading(body: &str, version: &str) -> Result<(), String> {
    let Some((_, rest)) = body.split_once("<h2>") else {
        return Err(format!("{SHOWN}: the newest entry for {version} has no heading"));
    };
    let Some((heading, _)) = rest.split_once("</h2>") else {
        return Err(format!("{SHOWN}: the newest entry for {version} has no closed heading"));
    };
    let heading = heading.trim();
    let shown = heading.strip_prefix("New in ").map(str::trim).unwrap_or(heading);
    if shown == version { Ok(()) } else { Err(format!("{SHOWN}: the newest entry names {shown:?}, not {version}")) }
}

/// The inner markup of the page's title-block date, when the page holds one.
pub(super) fn title_date(page: &str) -> Option<&str> {
    let (_, rest) = page.split_once(TITLE_DATE)?;
    rest.split_once("</dd>").map(|(inner, _)| inner)
}

/// The inner markup of the paragraph that opens with `open` in `body`, when it has one.
pub(super) fn field<'a>(body: &'a str, open: &str) -> Option<&'a str> {
    let (_, rest) = body.split_once(open)?;
    rest.split_once("</p>").map(|(inner, _)| inner)
}

/// Refuses a date that is not a `<time datetime="YYYY-MM-DD">` with the day written out as the older entries write it; `place` names where it stands.
fn day(inner: &str, version: &str, place: &str) -> Result<(), String> {
    let Some((datetime, shown)) = time(inner) else {
        let said = inner.trim();
        return Err(if said.is_empty() {
            format!("{SHOWN}: {place} for {version} has no day in the form the older entries have")
        } else {
            format!("{SHOWN}: {place} for {version} says {said:?}, not a day in the form the older entries have")
        });
    };
    let shown = shown.trim();
    let written = seo::valid_date(datetime)
        && datetime.parse::<jiff::civil::Date>().ok().and_then(|date| jiff::fmt::strtime::format("%-d %B %Y", date).ok()).as_deref() == Some(shown);
    if written { Ok(()) } else { Err(format!("{SHOWN}: {place} for {version} says {shown:?}, not a day in the form the older entries have")) }
}

/// The `datetime` and the words of the page's `<time>`, when `inner` holds one.
pub(super) fn time(inner: &str) -> Option<(&str, &str)> {
    let (_, rest) = inner.split_once("<time datetime=\"")?;
    let (datetime, rest) = rest.split_once('"')?;
    let (_, rest) = rest.split_once('>')?;
    let (shown, _) = rest.split_once("</time>")?;
    Some((datetime, shown))
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/changelog_day/tests.rs"]
mod tests;
