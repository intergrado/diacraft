use super::*;
use std::cell::Cell;

const OFFERED: &[&str] = &["en", "da", "de", "fr", "pt-br"];

/// The language for an option, a variable, a setting and a system's list of languages.
fn chosen(flag: Option<&str>, variable: Option<&str>, setting: Option<&str>, system: &[&str]) -> &'static str {
    chosen_language(flag, variable, || setting.map(str::to_owned), || system.iter().map(|tag| (*tag).to_owned()).collect(), OFFERED)
}

#[test]
fn the_order_of_the_language() {
    let german: &[&str] = &["de_DE.UTF-8"];
    for (flag, variable, setting, system, expected) in [
        (Some("fr"), Some("da"), Some("pt-br"), german, "fr"),
        (None, Some("da"), Some("pt-br"), german, "da"),
        (None, None, Some("pt-br"), german, "pt-br"),
        (None, None, None, german, "de"),
        (None, None, None, &["zz", "fr-CA"], "fr"),
        (None, None, None, &["zz"], "en"),
        (None, None, None, &[], "en"),
        (Some(""), Some("  "), Some(""), german, "de"),
        (Some("auto"), Some("da"), Some("fr"), german, "de"),
        (None, Some("AUTO"), Some("fr"), german, "de"),
        (None, None, Some("auto"), german, "de"),
        (Some("de-AT"), None, None, &[], "de"),
        (None, Some("xx"), Some("fr"), german, "en"),
        (Some("en"), Some("de"), Some("de"), german, "en"),
    ] {
        assert_eq!(chosen(flag, variable, setting, system), expected, "{flag:?} {variable:?} {setting:?} {system:?}");
    }
}

#[test]
fn the_setting_and_the_system_are_read_only_when_they_are_asked() {
    let asked = Cell::new((0, 0));
    let choose = |flag| {
        let setting = || {
            asked.set((asked.get().0 + 1, asked.get().1));
            Some("fr".to_owned())
        };
        let system = || {
            asked.set((asked.get().0, asked.get().1 + 1));
            Vec::new()
        };
        chosen_language(flag, None, setting, system, OFFERED)
    };
    assert_eq!((choose(Some("de")), asked.get()), ("de", (0, 0)), "the option decides");
    assert_eq!((choose(None), asked.get()), ("fr", (1, 0)), "the setting decides");
}

#[test]
fn the_offered_codes_begin_with_english_and_are_the_catalogs() {
    let codes = offered_codes();
    assert_eq!(codes.first(), Some(&"en"));
    assert_eq!(codes.len(), CATALOG_ASSETS.len() + 1);
}
