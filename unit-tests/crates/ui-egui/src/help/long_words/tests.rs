//! Tests of the words that are wider than their row: where a hyphen goes, what stays as it is and what starts a row of its own.

use super::{Part, clinging, leading, parts};

/// The parts of `text` in a row of `room` letters, each one wide.
fn cut(text: &str, room: usize) -> Vec<Part> {
    parts(text, 0.0, room as f32, |_| 1.0)
}

fn one(text: &str) -> Vec<Part> {
    broken(text, text)
}

/// One part that draws `text` and says `said`.
fn broken(said: &str, text: &str) -> Vec<Part> {
    vec![Part { text: text.to_owned(), said: said.to_owned(), own_row: false }]
}

#[test]
fn a_text_whose_words_fit_stays_as_it_is() {
    for text in ["", "Ein kurzer Satz, ohne langes Wort.", " mit Rand ", "a  b", "20\u{a0}%"] {
        assert_eq!(cut(text, 8).iter().map(|part| part.text.as_str()).collect::<String>(), text);
    }
}

#[test]
fn a_long_word_gets_a_hyphen_where_a_syllable_begins() {
    for (word, room, drawn) in [
        ("Werkstattmaschinen,", 16, "Werkstattmaschi-\nnen,"),
        ("Datenkomprimierung", 17, "Datenkomprimie-\nrung"),
        ("Durchschnittliche", 15, "Durchschnittli-\nche"),
        ("Bildschirmschoner", 13, "Bildschirm-\nschoner"),
        ("personalizadas", 12, "personaliza-\ndas"),
        ("caractéristiques", 14, "caractéristi-\nques"),
        ("configurações", 12, "configura-\nções"),
    ] {
        assert_eq!(cut(word, room), broken(word, drawn), "{word} in {room}");
    }
}

#[test]
fn each_row_of_a_very_long_word_fits() {
    let found = cut("Donaudampfschifffahrtsgesellschaftskapitän ist da", 10);
    assert_eq!(found.len(), 1);
    assert!(found[0].text.split(['\n', ' ']).all(|row| row.chars().count() <= 10), "{found:?}");
    assert_eq!(found[0].text.replace("-\n", ""), "Donaudampfschifffahrtsgesellschaftskapitän ist da");
}

#[test]
fn a_word_with_hyphens_breaks_after_one_of_its_own() {
    assert_eq!(cut("Open-Source-Programm", 14), broken("Open-Source-Programm", "Open-Source-\nProgramm"));
}

#[test]
fn an_address_and_a_path_stay_as_they_are_and_start_a_row() {
    let found = cut("siehe https://example.org/one/two und mehr", 12);
    let part = |text: &str, own_row| Part { text: text.to_owned(), said: text.to_owned(), own_row };
    assert_eq!(found, [part("siehe ", false), part("https://example.org/one/two und mehr", true)]);
}

#[test]
fn a_word_that_fills_its_row_ends_it_so_that_no_row_begins_with_a_blank() {
    assert_eq!(cut("Vorlage, mit", 8), broken("Vorlage, mit", "Vorlage,\nmit"));
}

#[test]
fn the_last_word_leaves_room_for_what_is_drawn_behind_it() {
    let last = |reserve| parts("ein Startereignis", reserve, 13.0, |_| 1.0);
    assert_eq!(last(0.0), one("ein Startereignis"));
    assert_eq!(last(1.0), broken("ein Startereignis", "ein Startereig-\nnis"));
}

#[test]
fn what_follows_a_word_without_a_blank_stays_with_it() {
    for (text, start) in
        [(", bei einer", ", "), ("-Dateien speichern", "-Dateien "), (" oder dr\u{fc}cken", " "), (".", "."), ("\u{a0}: voir", "\u{a0}: "), ("", "")]
    {
        assert_eq!(clinging(text), start, "{text:?}");
    }
}

#[test]
fn a_room_of_nothing_changes_no_word() {
    for room in [0, 1] {
        assert_eq!(cut("Wort", room), one("Wort"));
    }
    assert_eq!(parts("Wort", 0.0, f32::NAN, |_| 1.0), one("Wort"));
}

#[test]
fn leading_is_the_end_of_a_text_that_goes_with_the_word_after_it() {
    for (text, end) in [
        ("", ""),
        ("word", ""),
        ("word (", "("),
        ("word [", "["),
        ("word {", "{"),
        ("word «", "«"),
        ("word (\u{a0}", "(\u{a0}"),
        ("word [\u{202f}", "[\u{202f}"),
        ("word «\u{a0}", "«\u{a0}"),
        ("word “", "“"),
        ("word ‘", "‘"),
        ("word „", "„"),
        ("word ‚", "‚"),
        ("word ¿", "¿"),
        ("word ¡", "¡"),
        ("word 「", "「"),
        ("word 『", "『"),
        ("word （", "（"),
        ("word 【", "【"),
        ("word 《", "《"),
        ("word (“", "(“"),
        ("word ([\u{a0}{«", "([\u{a0}{«"),
        ("f(x)", ""),
        ("f(x) (", "("),
        ("word (x", ""),
        ("word )", ""),
        ("word ]", ""),
        ("word }", ""),
        ("word »", ""),
        ("word ”", ""),
        ("word ’", ""),
        ("word 」", ""),
        ("word 』", ""),
        ("word ）", ""),
        ("word 】", ""),
        ("word 》", ""),
        ("word ( ", ""),
        ("Chinese這（", "（"),
        ("Japaneseこれ「", "「"),
    ] {
        assert_eq!(leading(text), end, "{text:?}");
    }
}
