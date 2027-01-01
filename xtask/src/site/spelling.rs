//! American spelling on the pages of the website that people write by hand (`xtask::pages::docs_check::style::spelling` holds the words).

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use xtask::pages::docs_check::style::spelling;

/// Refuses the British words of the `pages` of the folder `dir`, each with its file, its line and the word to write. `root` is the repository's, whose stencil index
/// has the names that stay as they are: it is read where a page has a British word at all.
pub(super) fn check<'a>(dir: &Path, root: &Path, pages: impl Iterator<Item = &'a String>) -> Result<(), String> {
    let mut held = Vec::new();
    for page in pages.filter(|name| name.ends_with(".html")) {
        let source = fs::read_to_string(dir.join(page)).map_err(|e| format!("{page}: {e}"))?;
        if !british(page, &source, &BTreeSet::new())?.is_empty() {
            held.push((page, source));
        }
    }
    if held.is_empty() {
        return Ok(());
    }
    let names = spelling::names(root)?;
    let mut found = Vec::new();
    for (page, source) in &held {
        found.extend(british(page, source, &names)?);
    }
    if found.is_empty() {
        return Ok(());
    }
    Err(format!("{} word(s) of the website in British spelling:\n  {}", found.len(), found.join("\n  ")))
}

/// The findings of the page `page`, whose text is `source`, as lines.
fn british(page: &str, source: &str, names: &BTreeSet<String>) -> Result<Vec<String>, String> {
    let found = spelling::page::british(source, names).map_err(|e| format!("{page}: {e}"))?;
    Ok(found.iter().map(|word| spelling::describe(page, word)).collect())
}
