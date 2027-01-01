use std::collections::BTreeSet;

use super::*;

const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/shape-menu.txt"));

fn menu(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| (*item).to_owned()).collect()
}

fn german() {
    diacraft_i18n::set_language(diacraft_i18n::catalogs().lang("de").expect("German is offered"));
}

/// The same English word is a type of position in the submenu of an organization chart's shape and a place in the menu of a milestone.
#[test]
fn a_word_of_two_meanings_is_told_apart_by_the_items_around_it() {
    german();
    let types = menu(&["Executive", "Manager", "Position", "Consultant"]);
    assert_eq!(item_words("Position", "Change Position Type", &types), "Stelle");
    let milestone = menu(&["Configure Milestone...", "Position", "Show Elements"]);
    assert_eq!(item_words("Position", "", &milestone), "Position");
    assert_eq!(item_words("Square", "", &menu(&["Square", "Round"])), "Eckig");
    assert_eq!(item_words("Square", "Set Milestone Type", &menu(&["Square", "Circle"])), "Quadrat");
    assert_eq!(item_words("Both", "Arrowhead", &menu(&["None", "Start", "End", "Both"])), "An beiden Enden");
}

/// A word of two meanings and what stands beside it are items of the built-in shapes, or no menu would ever show the row.
#[test]
fn the_items_told_apart_are_items_of_the_built_in_shapes() {
    let listed: BTreeSet<&str> = LIST.lines().collect();
    for apart in &APART {
        assert!(listed.contains(apart.item), "{}", apart.item);
        assert!(apart.beside.iter().all(|item| listed.contains(item)), "{:?}", apart.beside);
    }
}

/// Every language that has a word for the first meaning has one for the second, and a language that lacked it would show the first.
#[test]
fn an_item_told_apart_has_a_row_in_every_language() {
    let catalogs = catalogs();
    for apart in &APART {
        for code in ["da", "de", "es", "fr", "it", "ja", "pt-br", "sv", "zh-hans"] {
            let language = catalogs.lang(code).unwrap_or_else(|| panic!("{code} is offered"));
            assert!(catalogs.get(language, apart.context, apart.item).is_some(), "{} {} in {code}", apart.context, apart.item);
        }
    }
}
