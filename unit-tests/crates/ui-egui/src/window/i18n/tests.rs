//! The catalogs cover the ribbon's main labels, and the language a choice names.

use diacraft_i18n::{AUTO, Catalogs, Lang, catalogs};

use super::{RegionalFormat, language_for, names_a_language};
use crate::ribbon::spec;

/// The ribbon's texts that every catalog keeps: the label of a tab that is not among them is held to the list at a release (`cargo xtask i18n release`).
const HELD: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/i18n/it/listed_rows_ribbon.tsv"));

/// The labels of the tab row, which every catalog must hold: the File tab, every tab of any context, and the four controls at the ends of the row.
fn main_labels() -> Vec<&'static str> {
    let tabs = spec::all_tabs().into_iter().map(|tab| tab.label);
    let labels = std::iter::once(spec::FILE_TAB).chain(tabs).chain(["More tabs", "Expand the Ribbon", "Comments", "Share"]);
    let held: Vec<&str> = labels.filter(|label| HELD.lines().any(|line| line == *label)).collect();
    assert!(held.len() >= 14, "the tab row's labels are among the held texts: {held:?}");
    held
}

/// Every offered language has a row for each of the main labels, so that the tab row shows no English word in it. The rows are keyed by the English text with the context
/// `ribbon`; a label the ribbon renames takes its rows with it.
#[test]
fn every_offered_language_covers_the_ribbons_main_labels() {
    let catalogs = Catalogs::embedded();
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    for info in catalogs.offered().iter().filter(|info| info.code != "en") {
        let language = catalogs.lang(info.code).expect("an offered language is found by its code");
        for label in main_labels() {
            assert!(catalogs.get(language, "ribbon", label).is_some_and(|text| !text.trim().is_empty()), "{}: no row for {label}", info.code);
        }
    }
}

#[test]
fn auto_names_the_first_preferred_language_offered_and_english_with_none() {
    let german = catalogs().lang("de").expect("German is offered");
    let system = |tags: &[&str]| tags.iter().map(|t| (*t).to_owned()).collect::<Vec<_>>();
    for auto in [AUTO, "AUTO", " Auto "] {
        assert_eq!(language_for(catalogs(), auto, &system(&["de-AT", "fr-FR"])), german, "{auto}");
    }
    assert_eq!(language_for(catalogs(), AUTO, &system(&["xx"])), Lang::EN);
    assert_eq!(language_for(catalogs(), AUTO, &[]), Lang::EN);
}

/// A code is that language, a tag is the offered language that fits it, and anything else is English; the system's languages are not looked at.
#[test]
fn a_code_or_a_tag_names_its_language_and_anything_else_is_english() {
    let german = catalogs().lang("de").expect("German is offered");
    let system = vec!["fr".to_owned()];
    for code in ["de", "DE", "de-DE", "de_AT.UTF-8", " de-CH "] {
        assert_eq!(language_for(catalogs(), code, &system), german, "{code}");
    }
    let portuguese = catalogs().lang("pt-br").expect("Brazilian Portuguese is offered");
    for code in ["pt-br", "pt-BR", "pt_BR.UTF-8", "pt", "pt-PT"] {
        assert_eq!(language_for(catalogs(), code, &system), portuguese, "{code}");
    }
    for code in ["en", "en-GB", "xx-yy", "C", "POSIX", "", "  "] {
        assert_eq!(language_for(catalogs(), code, &system), Lang::EN, "{code:?}");
    }
}

#[test]
fn a_setting_is_a_language_tag_of_at_most_thirty_five_bytes() {
    for ok in ["auto", "de", " de ", "pt-BR", "fr_CA.UTF-8", "sr_RS@latin", &"a".repeat(35)] {
        assert!(names_a_language(ok), "{ok}");
    }
    for bad in ["", "  ", "de DE", "d\u{e9}", "de\u{0}", "de/AT", &"a".repeat(36)] {
        assert!(!names_a_language(bad), "{bad:?}");
    }
}

#[test]
fn the_format_of_dates_has_two_words() {
    for format in [RegionalFormat::System, RegionalFormat::DisplayLanguage] {
        assert_eq!(RegionalFormat::from_word(format.word()), Some(format));
    }
    assert_eq!(RegionalFormat::System.word(), "system");
    assert_eq!(RegionalFormat::DisplayLanguage.word(), "language");
    assert_eq!(RegionalFormat::from_word("Language"), None);
    assert_eq!(RegionalFormat::default(), RegionalFormat::System);
}
