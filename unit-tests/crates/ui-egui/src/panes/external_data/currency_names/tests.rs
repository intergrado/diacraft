use std::collections::BTreeSet;

use diacraft_i18n::{Catalogs, install, set_language};

use super::*;

/// The window's language is `code`, with a catalog of the rows `rows`.
fn shown_in(code: &str, rows: &str) {
    let lang = install(Catalogs::from_owned(code, rows)).lang(code).unwrap();
    set_language(lang);
}

#[test]
fn every_offered_currency_has_a_name_of_its_own_row() {
    let offered: BTreeSet<&str> = offered_currency_codes().into_iter().collect();
    let named: BTreeSet<&str> = NAMES.iter().map(|(code, _)| *code).collect();
    assert_eq!(named, offered);
    assert_eq!(NAMES.iter().map(|(_, name)| *name).collect::<BTreeSet<_>>().len(), 186, "four names belong to two codes each");
}

#[test]
fn the_list_is_sorted_by_name_without_regard_to_case() {
    let list = currencies();
    assert_eq!(list.len(), 190);
    assert!(list.windows(2).all(|pair| pair[0].1.to_lowercase() <= pair[1].1.to_lowercase()));
    assert_eq!(list.first(), Some(&("AFA", "Afghani")));
    // Letter case aside: `East Caribbean Dollar` stands before `ECU (pre-1998)`, which capitals first would put the other way.
    let at = |code: &str| list.iter().position(|(c, _)| *c == code).unwrap();
    assert!(at("XCD") < at("XEU"));
}

#[test]
fn of_two_currencies_of_one_name_the_one_in_use_comes_first() {
    let list = currencies();
    let at = |code: &str| list.iter().position(|(c, _)| *c == code).unwrap();
    for (now, replaced) in [("PLN", "PLZ"), ("RUB", "RUR"), ("YUM", "YUN"), ("RSD", "CSD")] {
        assert_eq!(at(now) + 1, at(replaced), "{now} then {replaced}");
    }
}

#[test]
fn in_japanese_and_chinese_the_list_is_in_the_order_of_the_codes() {
    for code in ["ja", "zh-hans"] {
        shown_in(code, "currency\tEuro\tZeta-Euro\n");
        let list = currencies();
        assert!(list.windows(2).all(|pair| pair[0].0 < pair[1].0), "{code}: {:?}", &list[..3]);
    }
}

#[test]
fn the_first_currency_is_the_first_of_the_english_list_in_every_language() {
    assert_eq!(first_currency(), "AFA");
    shown_in("de", "currency\tAfghani\tZeta-Afghani\n");
    assert_eq!(first_currency(), "AFA");
    assert_ne!(currencies().first().map(|(code, _)| *code), Some("AFA"), "the list itself follows the name shown");
}

#[test]
fn the_find_box_takes_a_part_of_either_name_or_the_start_of_the_code() {
    assert!(finds("königreich", "GBP", "Königreich-Pfund"));
    assert!(finds("KONIG", "GBP", "Königreich-Pfund"), "letter case and accents do not count");
    assert!(finds("sterling", "GBP", "Königreich-Pfund"), "by the English name");
    assert!(finds("gb", "GBP", "Königreich-Pfund"), "by the start of the code");
    assert!(!finds("bp", "GBP", "Königreich-Pfund"), "not by a part of the code");
    assert!(finds("  ", "GBP", "Königreich-Pfund"), "no words keep every entry");
}
