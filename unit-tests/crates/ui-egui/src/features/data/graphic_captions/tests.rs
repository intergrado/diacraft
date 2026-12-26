use diacraft_engine::draw::data_graphic::bar_styles;
use diacraft_engine::draw::data_graphic::definition::{Horizontal, ItemType, Operator, Vertical, default_details, detail_choices};

use super::*;

/// The designs that DiaCraft gives a name of its own. A name stays as it is in every language.
const OWN_NAMES: [&str; 5] = ["Sail Tag", "Estuary Gauge", "Ink Reservoir", "Tidal Orbit", "Harbor Dial"];

/// A caption the engine gives a dialog of the data graphics and the table lacks would stay English in every language.
#[test]
fn every_caption_of_the_engine_is_in_the_table() {
    let captions = ItemType::ALL
        .iter()
        .map(|k| k.caption())
        .chain(Horizontal::ALL.iter().map(|h| h.caption()))
        .chain(Vertical::ALL.iter().map(|v| v.caption()))
        .chain(Operator::ALL.iter().map(|o| o.caption()));
    for caption in captions {
        assert!(CAPTIONS.contains(&caption), "{caption:?}");
    }
}

/// In English a caption is as the engine gives it, and one the table does not know is left as it is.
#[test]
fn a_caption_reads_as_the_engine_gives_it_in_english() {
    assert_eq!(shown_caption("Far Left"), "Far Left");
    assert_eq!(shown_caption("Some new one"), "Some new one");
}

/// A style, a setting or a choice of the engine that the table lacks would stay English in the Edit Item dialog and in the gallery.
#[test]
fn every_word_of_an_item_of_the_engine_is_in_the_table() {
    let mut missing = Vec::new();
    for kind in ItemType::ALL {
        for style in kind.styles() {
            let settings = default_details(kind, style);
            let names = settings.iter().map(|(name, _)| *name);
            let choices = settings.iter().flat_map(|(name, _)| detail_choices(kind, name)).copied();
            missing
                .extend(std::iter::once(*style).chain(names).chain(choices).filter(|word| !ITEM_WORDS.contains(word) && !OWN_NAMES.contains(word)));
        }
    }
    missing.sort_unstable();
    missing.dedup();
    assert!(missing.is_empty(), "{missing:?}");
}

/// A value that a person types reads as it was typed, also where the table has the same word.
#[test]
fn a_typed_value_is_no_word_of_the_table() {
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("de").expect("German is offered"));
    assert_eq!(item_word("Left"), "Links");
    assert_eq!(shown_value("Left"), "Left");
    assert_eq!(shown_value("[Default]"), "[Standard]");
    assert_ne!(shown_value(bar_styles::NOT_USED), bar_styles::NOT_USED);
}
