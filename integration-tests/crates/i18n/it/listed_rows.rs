//! Every offered language's catalog against the list of the window's translated words, `i18n/app/source.tsv`: each row written in the form the English text has, and no language
//! without a row of the ribbon that every catalog has to keep. A catalog is held to the whole list at a release and not at every merge: `cargo xtask i18n release` does that, and
//! `cargo xtask i18n report` lists what each catalog lacks.

use std::collections::HashSet;

use craft_i18n::catalog::unescape;
use diacraft_i18n::{Catalogs, ENGLISH_CODE};

/// The list of the words to translate, as `cargo xtask i18n extract` writes it.
const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"));

/// The context of the ribbon, the mini toolbar and the Language page of Options.
const RIBBON: &str = "ribbon";

/// The English texts of the ribbon's rows that every catalog keeps, as the list writes them: a text that leaves the list is skipped, and none is added.
const HELD: &str = include_str!("listed_rows_ribbon.tsv");

/// The languages with a catalog: every offered language but English, whose texts are the keys.
fn translated() -> Vec<&'static str> {
    Catalogs::embedded().offered().iter().map(|info| info.code).filter(|code| *code != ENGLISH_CODE).collect()
}

/// The rows of the list: the context of each, empty for a text that has none, and its English text.
fn listed() -> Vec<(String, String)> {
    let lines = LIST.lines().filter(|line| !line.is_empty() && !line.starts_with('#'));
    let rows: Vec<(String, String)> = lines
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let context = columns.next().map(unescape)?.expect("a context the list wrote");
            let english = columns.next().map(unescape)?.expect("an English text the list wrote");
            Some((context, english))
        })
        .collect();
    assert!(rows.len() >= 700, "the list holds the ribbon's words: {}", rows.len());
    rows
}

/// The lines of [`HELD`] that name a text.
pub(crate) fn held_ribbon_texts() -> Vec<&'static str> {
    HELD.lines().filter(|line| !line.is_empty() && !line.starts_with('#')).collect()
}

/// No language loses a row of the ribbon on the way: every text of [`HELD`] that the list has, all nine catalogs hold.
#[test]
fn no_language_loses_a_row_of_the_ribbon() {
    let catalogs = Catalogs::embedded();
    let ribbon: HashSet<String> = listed().into_iter().filter(|(context, _)| context.as_str() == RIBBON).map(|(_, english)| english).collect();
    let kept: Vec<String> = held_ribbon_texts()
        .into_iter()
        .map(|text| unescape(text).expect("a text the list wrote"))
        .filter(|english| ribbon.contains(english))
        .collect();
    assert!(kept.len() >= 700, "the list still has the ribbon's words: {}", kept.len());
    let codes = translated();
    assert_eq!(codes, ["da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"]);
    let mut lacking = Vec::new();
    for code in codes {
        let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
        lacking.extend(kept.iter().filter(|english| catalogs.get(language, RIBBON, english).is_none()).map(|english| format!("{code}: {english}")));
    }
    assert!(lacking.is_empty(), "{} rows of the ribbon are gone from a catalog:\n{}", lacking.len(), lacking.join("\n"));
}

/// Whether a row ends a sentence, by the full stop of its script: `.`, and `。` in Japanese and Chinese.
fn ends_a_sentence(row: &str) -> bool {
    row.ends_with(['.', '\u{3002}'])
}

/// Japanese and Chinese end a sentence with a full stop of their own, so a row of theirs keeps the form of an English sentence with it.
#[test]
fn a_japanese_or_chinese_full_stop_ends_a_sentence_as_a_period_does() {
    assert!(ends_a_sentence("Saved.") && ends_a_sentence("\u{4FDD}\u{5B58}\u{3057}\u{305F}\u{3002}"));
    assert!(!ends_a_sentence("Saved") && !ends_a_sentence("\u{4FDD}\u{5B58}\u{3001}"));
}

/// A command that opens a window ends in three dots in every language, a sentence ends in a period where the English one does, and no row has blanks at its ends, or
/// blanks together that the English text does not have.
#[test]
fn a_translated_row_keeps_the_form_of_the_english_text() {
    let catalogs = Catalogs::embedded();
    for code in translated() {
        let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
        for (context, english) in listed() {
            let Some(row) = catalogs.get(language, &context, &english) else { continue };
            assert_eq!(row.ends_with("..."), english.ends_with("..."), "{code}: the three dots of `{english}`: `{row}`");
            assert_eq!(ends_a_sentence(row), english.ends_with('.'), "{code}: the period of `{english}`: `{row}`");
            assert!(row == row.trim() && (!row.contains("  ") || english.contains("  ")), "{code}: the blanks of `{english}`: `{row}`");
        }
    }
}

/// A length is written as the boxes of the window read it, in every language: a row for one repeats the English text.
#[test]
fn a_length_is_written_as_the_window_reads_it() {
    let catalogs = Catalogs::embedded();
    let is_length = |text: &str| text.starts_with(|c: char| c.is_ascii_digit()) && [" in", " mm", " pt"].iter().any(|unit| text.ends_with(unit));
    let lengths: Vec<String> =
        listed().into_iter().filter(|(context, english)| context.as_str() == RIBBON && is_length(english)).map(|(_, english)| english).collect();
    assert!(
        lengths.iter().any(|l| l == "0.25 in") && lengths.iter().any(|l| l == "2.5 mm") && lengths.iter().any(|l| l == "1 1/2 pt"),
        "{lengths:?}"
    );
    for code in translated() {
        let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
        for english in &lengths {
            assert_eq!(catalogs.tc(language, RIBBON, english), english, "{code}");
        }
    }
}

/// A text with no context has a plain row: it answers a lookup that names no context, and one whose context has no row of its own.
#[test]
fn a_text_with_no_context_has_a_plain_row() {
    let catalogs = Catalogs::embedded();
    let portuguese = catalogs.lang("pt-br").unwrap();
    assert_eq!(catalogs.t(portuguese, "Ignore All"), "Ignorar todas");
    assert_eq!(catalogs.get(portuguese, "", "No suggestions"), Some("Sem sugestões"));
    assert_eq!(catalogs.tc(portuguese, RIBBON, "Add to Dictionary"), "Adicionar ao dicionário");
    assert_eq!(catalogs.t(portuguese, "Cancel"), "Cancelar");
}
