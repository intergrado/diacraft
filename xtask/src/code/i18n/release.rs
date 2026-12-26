//! The check a release runs: every offered language's catalog holds the rows of the list and no other, and no place of the window or of the reasons is left to do.
//!
//! The catalogs are held to the list here and not at every merge, so that a change that adds a word needs no translation of its own.

use std::path::Path;

use super::areas::{Line, Lists, NOT_YET_FOLDER};
use super::reasons;
use super::report::{self, Share};

/// `cargo xtask i18n release`: fails, with the words of the report, on what stands in the way of a release.
pub fn run(root: &Path) -> Result<(), String> {
    let rows = super::listed(root)?;
    let shares = report::shares(root, &rows)?;
    let mut not_yet = Lists::read(root)?.not_yet;
    not_yet.extend(reasons::Lists::read(root)?.not_yet);
    let found = problems(&shares, rows.len(), &not_yet);
    if found.is_empty() {
        println!("i18n release: ok ({} rows in each of {} languages)", rows.len(), shares.len());
        return Ok(());
    }
    Err(format!("i18n release:\n{}", found.join("\n")))
}

/// The report of each language that lacks a row, holds one the list has not or has one the reader leaves out, then the places not judged yet.
fn problems(shares: &[Share], listed: usize, not_yet: &[Line]) -> Vec<String> {
    let whole = |share: &&Share| share.missing.is_empty() && share.stale.is_empty() && share.refused.is_empty();
    let short: Vec<Share> = shares.iter().filter(|share| !whole(share)).cloned().collect();
    let mut found = Vec::new();
    if !short.is_empty() {
        found.push(report::text(&short, listed).trim_end().to_owned());
    }
    if !not_yet.is_empty() {
        found.push(format!("{NOT_YET_FOLDER}/ still names {} places that are not judged:", not_yet.len()));
        found.extend(not_yet.iter().map(|line| format!("  {}:{}: {}", line.list, line.number, line.text)));
    }
    found
}
