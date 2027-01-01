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

/// The language asked for, and the decimal mark that numbers have in the region asked for with it.
fn language_and_mark(asked: &str) -> Option<(&str, char)> {
    asked_region(asked).map(|(language, region)| (language, craft_i18n::Format::new(&region, craft_i18n::Digits::Latin).separators().0))
}

#[test]
fn a_region_after_a_language_is_asked_for_too() {
    for (asked, language, decimal) in [
        ("de-DE", "de", ','),
        ("en-DE", "en", ','),
        (" EN-de ", "EN", ','),
        ("pt-br-BR", "pt-br", ','),
        ("fr-CA", "fr", ','),
        ("en-US", "en", '.'),
        ("de-CH", "de", '.'),
        ("es-419", "es", '.'),
    ] {
        assert_eq!(language_and_mark(asked), Some((language, decimal)), "{asked:?}");
    }
}

#[test]
fn a_language_alone_asks_for_no_region() {
    for asked in ["de", "en", "pt-br", "PT-BR", "zh-hans", "auto", "", "-", "-DE", "de-", "xx-DE", "de-DEU", "de-1", "de_DE", "de-D\u{e9}"] {
        assert_eq!(asked_region(asked), None, "{asked:?}");
    }
}
