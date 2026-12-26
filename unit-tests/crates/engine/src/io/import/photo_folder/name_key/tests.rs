//! Which names are one name, whatever their letter case.

use super::{key, spelling};

/// Whether `a` and `b` match.
fn same(a: &str, b: &str) -> bool {
    key(a) == key(b)
}

#[test]
fn the_letter_case_of_a_name_does_not_count() {
    for (a, b) in [("BOB", "Bob"), ("Ann Lee", "ann lee"), ("ÉLODIE ŻÓŁĆ", "élodie żółć"), ("ΟΔΌΣ", "Οδός"), ("ПЁТР", "пётр")]
    {
        assert!(same(a, b), "{a} {b}");
    }
}

#[test]
fn a_letter_that_folds_to_one_letter_matches_it() {
    // Final sigma, long s, the micro sign, the Kelvin sign, the capital sharp s, a Cherokee letter and the two ligatures of st.
    for (a, b) in [
        ("ς", "σ"),
        ("ς", "Σ"),
        ("ſ", "S"),
        ("\u{b5}", "\u{39c}"),
        ("\u{212a}", "k"),
        ("\u{1e9e}", "ß"),
        ("\u{13a0}", "\u{ab70}"),
        ("\u{fb05}", "\u{fb06}"),
    ] {
        assert!(same(a, b), "{a} {b}");
    }
}

#[test]
fn a_letter_that_full_folding_makes_longer_is_left_as_it_is() {
    for (a, b) in [("ß", "ss"), ("Straße", "STRASSE"), ("\u{fb01}", "fi")] {
        assert!(!same(a, b), "{a} {b}");
    }
}

#[test]
fn the_dotted_capital_and_the_dotless_small_i_match_themselves_alone() {
    assert!(same("i", "I"));
    assert!(same("\u{130}", "\u{130}") && same("\u{131}", "\u{131}"));
    for other in ["i", "I", "\u{131}"] {
        assert!(!same("\u{130}", other), "İ {other}");
    }
    for other in ["i", "I"] {
        assert!(!same("\u{131}", other), "ı {other}");
    }
}

#[test]
fn an_accented_letter_is_one_letter_however_it_is_stored_and_in_any_case() {
    assert!(same("José", "JOSE\u{301}"));
    assert!(same("JOSÉ", "jose\u{301}"));
    // The small j with a caron is one character, the capital with it is two.
    assert!(same("J\u{30c}an", "\u{1f0}an"));
}

#[test]
fn a_spelling_keeps_the_letter_case_and_drops_the_blanks_at_both_ends() {
    assert_eq!(spelling("  Ann Lee \t"), "Ann Lee");
    assert_eq!(spelling("Jose\u{301}"), "José");
}
