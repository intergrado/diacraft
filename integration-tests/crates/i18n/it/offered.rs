//! The languages the program is offered in, as `i18n/languages.toml` lists them.

use diacraft_i18n::limits::OFFERED_BELOW_THE_SHARE;
use diacraft_i18n::{Catalogs, DEFAULT_SETTING, ENGLISH, Lang};

/// English first, then the nine that have the whole window, by code, each by its own name.
#[test]
fn the_list_is_english_and_the_nine_languages_of_the_window() {
    let offered = Catalogs::embedded().offered();
    let codes: Vec<&str> = offered.iter().map(|info| info.code).collect();
    assert_eq!(codes, ["en", "da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"]);
    let names: Vec<&str> = offered.iter().map(|info| info.name).collect();
    assert_eq!(names, ["English", "Dansk", "Deutsch", "Español", "Français", "Italiano", "日本語", "Português (Brasil)", "Svenska", "简体中文"]);
    assert!(offered.iter().all(|info| !info.rtl));
    for info in offered.iter().filter(|info| !["ja", "zh-hans"].contains(&info.code)) {
        assert_eq!(info.scripts, ["Latn"], "{}", info.code);
    }
    assert_eq!(offered.first(), Some(&ENGLISH));
}

#[test]
fn every_translated_language_says_an_ai_wrote_it_and_english_does_not() {
    for info in Catalogs::embedded().offered() {
        assert_eq!(info.ai, info.code != "en", "{}", info.code);
    }
}

#[test]
fn every_built_in_catalog_reads_with_no_row_left_out() {
    let problems = Catalogs::embedded().problems();
    assert!(problems.is_empty(), "{problems:?}");
}

/// Every offered language has the whole window, so none is an exception to the share a language is offered at, and none says that a part of it is English.
#[test]
fn no_language_is_offered_below_the_share() {
    assert!(OFFERED_BELOW_THE_SHARE.is_empty(), "{OFFERED_BELOW_THE_SHARE:?}");
    let part: Vec<&str> = Catalogs::embedded().offered().iter().filter(|info| info.translated_in_part()).map(|info| info.code).collect();
    assert_eq!(part, Vec::<&str>::new());
    assert!(!ENGLISH.translated_in_part());
}

/// Which script a language is written in is said once, in the list: the window takes its faces by it.
#[test]
fn the_scripts_of_japanese_and_simplified_chinese_are_those_of_the_list() {
    for (code, script) in [("ja", "Jpan"), ("zh-hans", "Hans"), ("de", "Latn"), ("xx", "Latn")] {
        let catalogs = Catalogs::from_owned(code, "");
        let lang = catalogs.lang(code).unwrap_or(Lang::EN);
        assert_eq!(catalogs.info(lang).scripts, [script], "{code}");
    }
}

/// A computer in Japanese or in Simplified Chinese starts in its language. One in Traditional Chinese starts in English: its letters are others.
#[test]
fn a_japanese_or_a_simplified_chinese_system_is_met_in_its_language() {
    let catalogs = Catalogs::embedded();
    let met = |tag: &str| catalogs.info(catalogs.negotiate(&[tag])).code;
    for (tag, code) in
        [("ja_JP.UTF-8", "ja"), ("ja_JP", "ja"), ("ja", "ja"), ("zh_CN", "zh-hans"), ("zh_CN.UTF-8", "zh-hans"), ("zh-Hans-SG", "zh-hans")]
    {
        assert_eq!(met(tag), code, "{tag}");
    }
    for tag in ["zh_TW", "zh_TW.UTF-8", "zh-HK", "zh-Hant"] {
        assert_eq!(met(tag), "en", "{tag}");
    }
}

/// Before a person chooses, DiaCraft follows the system's preferred languages: the one constant says so.
#[test]
fn the_setting_before_a_choice_follows_the_system() {
    assert_eq!(DEFAULT_SETTING, "auto");
}

#[test]
fn a_language_is_found_by_its_code_in_any_case_and_an_unknown_code_is_none() {
    let catalogs = Catalogs::embedded();
    assert!(catalogs.lang("de").is_some_and(|lang| lang != Lang::EN));
    assert_eq!(catalogs.lang("DE"), catalogs.lang("de"));
    assert_eq!(catalogs.lang(" de "), catalogs.lang("de"));
    assert_eq!(catalogs.lang("en"), Some(Lang::EN));
    assert_eq!(catalogs.lang("xx"), None);
    assert!(catalogs.lang("pt-br").is_some_and(|lang| lang != Lang::EN));
    assert_eq!(catalogs.lang("PT-BR"), catalogs.lang("pt-br"));
    assert_eq!(catalogs.lang("pt-pt"), None, "a language with no catalog is not offered");
    assert_eq!(catalogs.lang(""), None);
}

#[test]
fn a_language_fitted_to_the_system_names_itself() {
    let catalogs = Catalogs::embedded();
    let german = catalogs.negotiate(&["de-AT", "fr"]);
    assert_eq!(catalogs.info(german).name, "Deutsch");
    assert_eq!(catalogs.negotiate(&["xx"]), Lang::EN);
    assert_eq!(catalogs.negotiate(&[]), Lang::EN);
    assert_eq!(catalogs.info(Lang::EN).code, "en");
    // Brazilian Portuguese serves every Portuguese while European Portuguese is not offered.
    for tag in ["pt-BR", "pt_BR.UTF-8", "pt", "pt-PT"] {
        assert_eq!(catalogs.info(catalogs.negotiate(&[tag])).name, "Português (Brasil)", "{tag}");
    }
}

/// The pseudo language marks every text it looks up, so that a window in it shows what no row covers. Only a debug build has it, and it is no entry of the list.
#[cfg(debug_assertions)]
#[test]
fn the_pseudo_language_marks_every_lookup_in_a_debug_build() {
    let catalogs = Catalogs::embedded();
    let pseudo = catalogs.lang("pseudo").expect("a debug build has the pseudo language");
    assert!(catalogs.t(pseudo, "File").starts_with('\u{27e6}'));
    assert!(catalogs.offered().iter().all(|info| info.code != "pseudo"));
}

#[test]
fn a_translated_row_is_found_by_its_context_and_a_text_with_no_row_is_english() {
    let catalogs = Catalogs::embedded();
    let german = catalogs.lang("de").unwrap();
    assert_eq!(catalogs.tc(german, "ribbon", "File"), "Datei");
    assert_eq!(catalogs.get(german, "ribbon", "Insert"), Some("Einfügen"));
    assert_eq!(catalogs.t(german, "File"), "File", "a context row is not a plain row");
    assert_eq!(catalogs.tc(german, "ribbon", "Not in the ribbon"), "Not in the ribbon");
    assert_eq!(catalogs.get(german, "ribbon", "Not in the ribbon"), None);
    assert_eq!(catalogs.tc(Lang::EN, "ribbon", "File"), "File");
}

/// Japanese and Chinese write a count one way, so a catalog of theirs gives one form for a count.
#[test]
fn japanese_and_simplified_chinese_have_one_form_for_a_count() {
    assert_eq!([craft_i18n::plural_forms("ja"), craft_i18n::plural_forms("zh-hans")], [1, 1]);
}
