//! The language a command of `cargo xtask i18n` takes: the code of a table of `i18n/languages.toml`, which English has not.

use std::path::Path;

use super::catalog::read_bounded;

/// The table of languages, from the root of the repository.
const LANGUAGES: &str = "i18n/languages.toml";

/// Refuses a `code` that names no table: only a listed code becomes a part of a path.
pub fn known(root: &Path, code: &str) -> Result<(), String> {
    let text = read_bounded(&root.join(LANGUAGES))?;
    let table = toml::from_str::<toml::Table>(&text).map_err(|why| format!("{LANGUAGES}: {why}"))?;
    if table.contains_key(code) {
        return Ok(());
    }
    let codes = table.keys().map(String::as_str).collect::<Vec<_>>().join(", ");
    Err(format!("`{code}` is not a language of {LANGUAGES}: it lists {codes}"))
}
