//! What the command reads of CLDR's JSON archive: the release, and each language's names of currencies (`cldr-numbers-full`).

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::Value;

use crate::code::i18n::catalog::read_bounded;
use crate::generators::langdata::PINS;

/// The package of the archive that holds the names.
const PACKAGE: &str = "cldr-numbers-full";

/// Refuses a folder of another CLDR release than the one `cargo xtask langdata` pins.
pub fn check_release(dir: &Path) -> Result<(), String> {
    let path = dir.join(PACKAGE).join("package.json");
    let package = json(&path)?;
    let found = package.get("version").and_then(Value::as_str).unwrap_or("unnamed");
    if found != PINS.cldr_release {
        return Err(format!("{}: CLDR {found}, where this command takes {}", path.display(), PINS.cldr_release));
    }
    Ok(())
}

/// The display name of each currency code in `language`, a folder of CLDR's `main`.
pub fn names(dir: &Path, language: &str) -> Result<BTreeMap<String, String>, String> {
    let path = dir.join(PACKAGE).join("main").join(language).join("currencies.json");
    let file = json(&path)?;
    let currencies = file
        .get("main")
        .and_then(|main| main.get(language))
        .and_then(|of| of.get("numbers"))
        .and_then(|numbers| numbers.get("currencies"))
        .and_then(Value::as_object)
        .ok_or_else(|| format!("{}: no main.{language}.numbers.currencies", path.display()))?;
    let names =
        currencies.iter().filter_map(|(code, entry)| Some((code.clone(), entry.get("displayName").and_then(Value::as_str)?.to_owned()))).collect();
    Ok(names)
}

/// The JSON of `path`.
fn json(path: &Path) -> Result<Value, String> {
    let text = read_bounded(path)?;
    serde_json::from_str(&text).map_err(|why| format!("{}: {why}", path.display()))
}
