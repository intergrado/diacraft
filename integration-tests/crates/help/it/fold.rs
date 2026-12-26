//! Folding text for matching, and cutting a query.

use diacraft_help::fold::{Casing, cut_query, fold, query_words};
use diacraft_help::{MAX_QUERY_CHARS, MAX_QUERY_WORDS};

#[test]
fn text_is_lowercased_decomposed_and_stripped_of_its_marks() {
    assert_eq!(fold("Ünï Çöde Écran", Casing::Standard), "uni code ecran");
    assert_eq!(fold("e\u{301}", Casing::Standard), "e", "a combining mark alone is dropped");
    assert_eq!(fold("Fett", Casing::Standard), "fett");
    assert_eq!(fold("ＡＢＣ １２", Casing::Standard), "abc 12", "full-width letters and digits fold to plain ones");
    assert_eq!(fold("ﬁle", Casing::Standard), "file");
    assert_eq!(fold("\u{915}\u{93E} a\u{20DD}", Casing::Standard), "\u{915} a", "spacing and enclosing marks are marks too");
    assert_eq!(fold("\u{D55C}", Casing::Standard), "\u{1112}\u{1161}\u{11AB}", "a syllable is its jamo");
}

#[test]
fn white_space_is_collapsed_and_invisible_marks_are_dropped() {
    assert_eq!(fold("  a \t b\n\nc  ", Casing::Standard), "a b c");
    assert_eq!(fold("a\u{200B}b", Casing::Standard), "ab");
    assert_eq!(fold("a\u{00AD}b\u{FEFF}c", Casing::Standard), "abc");
    assert_eq!(fold("   ", Casing::Standard), "");
    assert_eq!(fold("", Casing::Standard), "");
}

#[test]
fn turkish_has_two_pairs_of_i() {
    assert_eq!(fold("İtalik", Casing::Turkic), "italik");
    assert_eq!(fold("I\u{307}talik", Casing::Turkic), "italik");
    assert_eq!(fold("ＩＳＩ", Casing::Turkic), "ısı");
    assert_eq!(fold("ISI", Casing::Turkic), "ısı");
    assert_eq!(fold("İtalik", Casing::Standard), "italik", "the standard rule gives i and a dot, and the dot is a mark");
    assert_eq!(fold("ISI", Casing::Standard), "isi");
}

/// The capital of `î` is `Î`, whose own `I` is no dotless one, as one character and as an `I` with a combining circumflex.
#[test]
fn a_turkish_i_with_a_circumflex_is_an_i_in_both_spellings() {
    for spelling in ["\u{CE}", "I\u{302}", "\u{EE}", "i\u{302}"] {
        assert_eq!(fold(spelling, Casing::Turkic), "i", "{spelling:?}");
    }
    assert_eq!(fold("I", Casing::Turkic), "ı", "the letter without the mark");
}

#[test]
fn a_turkish_letter_folds_the_same_as_one_character_and_as_a_letter_with_its_mark() {
    for spelling in ["M\u{130}LL\u{CE}", "MI\u{307}LLI\u{302}", "mill\u{EE}", "milli\u{302}", "Milli"] {
        assert_eq!(fold(spelling, Casing::Turkic), "milli", "{spelling:?}");
    }
    assert_eq!(fold("QIRMIZI I\u{307}ŞARƏ", Casing::Turkic), "qırmızı isarə", "Azerbaijani");
    assert_eq!(fold("ＱＩ", Casing::Turkic), fold("QI", Casing::Turkic));
}

/// Lithuanian keeps the dot of an `i` under an accent when it writes it small. The dot is a mark, so its own rule changes no folded text.
#[test]
fn a_lithuanian_i_with_a_dot_and_an_accent_is_a_plain_i() {
    let lithuanian = Casing::for_language("lt");
    for spelling in ["\u{CC}", "i\u{307}\u{300}", "I\u{300}", "\u{12E}\u{301}", "\u{12F}\u{307}\u{301}"] {
        assert_eq!(fold(spelling, lithuanian), "i", "{spelling:?}");
    }
}

#[test]
fn the_casing_follows_the_language_tag() {
    for tr in ["tr", "tr-TR", "TR", "tr_TR", "az", "az-Latn", "az-Latn-AZ"] {
        assert_eq!(Casing::for_language(tr), Casing::Turkic, "{tr}");
    }
    for other in ["en", "en-US", "de", "ja", "pt-BR", "", "tre", "trx-TR", "a"] {
        assert_eq!(Casing::for_language(other), Casing::Standard, "{other}");
    }
}

#[test]
fn a_query_is_cut_at_a_character() {
    assert_eq!(cut_query("héllo", 3), "hél");
    assert_eq!(cut_query("abc", 10), "abc");
    assert_eq!(cut_query("abc", 0), "");
    assert_eq!(cut_query("", 5), "");
    assert_eq!(cut_query("a🙂b", 2), "a🙂");
    let long = "é".repeat(300);
    assert_eq!(cut_query(&long, MAX_QUERY_CHARS).chars().count(), 255);
}

#[test]
fn a_query_is_words_of_letters_and_digits_cut_folded_and_capped() {
    assert_eq!(query_words("Add  Image", Casing::Standard), ["add", "image"]);
    assert_eq!(query_words("add-in", Casing::Standard), ["add", "in"]);
    assert_eq!(query_words("c++", Casing::Standard), ["c"]);
    assert_eq!(query_words("F5 Éa", Casing::Standard), ["f5", "ea"]);
    assert!(query_words("", Casing::Standard).is_empty());
    assert!(query_words("   \t ", Casing::Standard).is_empty(), "spaces only is empty");
    assert!(query_words("--- &&", Casing::Standard).is_empty(), "no letter or digit is empty");
    let many = (0..40).map(|n| format!("w{n}")).collect::<Vec<_>>().join(" ");
    let words = query_words(&many, Casing::Standard);
    assert_eq!(words.len(), MAX_QUERY_WORDS);
    assert_eq!(words[15], "w15");
}

#[test]
fn a_query_pasted_at_a_huge_length_keeps_255_characters() {
    let pasted = "a".repeat(100_000);
    let words = query_words(&pasted, Casing::Standard);
    assert_eq!(words.len(), 1);
    assert_eq!(words[0].len(), MAX_QUERY_CHARS);
    // Words past the 255th character are not read at all.
    let late = format!("{} zzz", "a ".repeat(130));
    assert!(!query_words(&late, Casing::Standard).iter().any(|w| w == "zzz"));
}

#[test]
fn a_run_of_cjk_characters_is_one_query_word() {
    assert_eq!(query_words("結合 図形", Casing::Standard), ["結合", "図形"]);
}
