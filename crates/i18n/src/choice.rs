//! The language a program writes its help in: what asks for one, in the order it is asked. And the region that a program is asked for with a language.

use craft_i18n::Region;

use crate::active::catalogs;
use crate::catalogs::CATALOG_ASSETS;
use crate::lang::{AUTO, ENGLISH_CODE};
use crate::negotiate::best_match;

/// The codes a program can write its help in: English and the languages of the catalogs.
pub fn offered_codes() -> Vec<&'static str> {
    std::iter::once(ENGLISH_CODE).chain(CATALOG_ASSETS.iter().map(|(code, _)| *code)).collect()
}

/// The language to write in, one of `offered` or English: the option's (`--lang`), else the variable's (`DIACRAFT_LANG`), else the person's setting, else the first of
/// the system's preferred languages that one of `offered` fits, else English. A blank value asks for nothing. `auto` is the system's, and a value that no offered
/// language fits is English. The setting and the system's languages are read only when they are asked.
pub fn chosen_language<'a>(
    flag: Option<&str>,
    variable: Option<&str>,
    setting: impl FnOnce() -> Option<String>,
    system: impl FnOnce() -> Vec<String>,
    offered: &[&'a str],
) -> &'a str {
    let given = [flag, variable].into_iter().flatten().map(str::trim).find(|value| !value.is_empty()).map(str::to_owned);
    let wish = given.or_else(|| setting().map(|value| value.trim().to_owned()).filter(|value| !value.is_empty()));
    let preferred = match wish {
        Some(value) if !value.eq_ignore_ascii_case(AUTO) => vec![value],
        _ => system(),
    };
    let preferred: Vec<&str> = preferred.iter().map(String::as_str).collect();
    best_match(&preferred, offered).and_then(|at| offered.get(at)).copied().unwrap_or(ENGLISH_CODE)
}

/// The offered language and the region that `asked` names together: `en-DE` is English with the numbers of Germany. `None` for a language alone, `auto`, a code that has a
/// region of its own (`pt-br`), and anything else. The case does not count.
pub fn asked_region(asked: &str) -> Option<(&str, Region)> {
    let asked = asked.trim();
    if catalogs().lang(asked).is_some() {
        return None;
    }
    let (language, region) = asked.rsplit_once('-')?;
    let is_region =
        (region.len() == 2 && region.bytes().all(|b| b.is_ascii_alphabetic())) || (region.len() == 3 && region.bytes().all(|b| b.is_ascii_digit()));
    (is_region && catalogs().lang(language).is_some()).then(|| (language, Region::from_tag(asked)))
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/i18n/src/choice/tests.rs"]
mod tests;
