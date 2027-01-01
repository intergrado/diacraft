use super::*;

/// The full-width forms of U+FF61 to U+FF9F, as code points from the Unicode Character Database, the two marks as the specification names them.
const HALF_FORMS: [u32; 63] = [
    0x3002, 0x300c, 0x300d, 0x3001, 0x30fb, 0x30f2, 0x30a1, 0x30a3, 0x30a5, 0x30a7, 0x30a9, 0x30e3, 0x30e5, 0x30e7, 0x30c3, 0x30fc, 0x30a2, 0x30a4,
    0x30a6, 0x30a8, 0x30aa, 0x30ab, 0x30ad, 0x30af, 0x30b1, 0x30b3, 0x30b5, 0x30b7, 0x30b9, 0x30bb, 0x30bd, 0x30bf, 0x30c1, 0x30c4, 0x30c6, 0x30c8,
    0x30ca, 0x30cb, 0x30cc, 0x30cd, 0x30ce, 0x30cf, 0x30d2, 0x30d5, 0x30d8, 0x30db, 0x30de, 0x30df, 0x30e0, 0x30e1, 0x30e2, 0x30e4, 0x30e6, 0x30e8,
    0x30e9, 0x30ea, 0x30eb, 0x30ec, 0x30ed, 0x30ef, 0x30f3, 0x309b, 0x309c,
];

/// The half-width letters that the voiced mark goes with, and the letter the two make: 23 of them.
const VOICED: [(u32, u32); 23] = [
    (0xff66, 0x30fa),
    (0xff73, 0x30f4),
    (0xff76, 0x30ac),
    (0xff77, 0x30ae),
    (0xff78, 0x30b0),
    (0xff79, 0x30b2),
    (0xff7a, 0x30b4),
    (0xff7b, 0x30b6),
    (0xff7c, 0x30b8),
    (0xff7d, 0x30ba),
    (0xff7e, 0x30bc),
    (0xff7f, 0x30be),
    (0xff80, 0x30c0),
    (0xff81, 0x30c2),
    (0xff82, 0x30c5),
    (0xff83, 0x30c7),
    (0xff84, 0x30c9),
    (0xff8a, 0x30d0),
    (0xff8b, 0x30d3),
    (0xff8c, 0x30d6),
    (0xff8d, 0x30d9),
    (0xff8e, 0x30dc),
    (0xff9c, 0x30f7),
];

/// The half-width letters that the semi-voiced mark goes with: 5 of them.
const SEMI_VOICED: [(u32, u32); 5] = [(0xff8a, 0x30d1), (0xff8b, 0x30d4), (0xff8c, 0x30d7), (0xff8d, 0x30da), (0xff8e, 0x30dd)];

/// What says `code` is another width of, or `code`.
fn listed(code: u32) -> u32 {
    match code {
        0x3000 => 0x20,
        0xff01..=0xff5e => code - 0xff01 + 0x21,
        0xff5f => 0x2985,
        0xff60 => 0x2986,
        0xff61..=0xff9f => HALF_FORMS[usize::try_from(code - 0xff61).unwrap()],
        0xffa0 => 0x3164,
        0xffa1..=0xffbe => code - 0xffa1 + 0x3131,
        0xffc2..=0xffc7 => code - 0xffc2 + 0x314f,
        0xffca..=0xffcf => code - 0xffca + 0x3155,
        0xffd2..=0xffd7 => code - 0xffd2 + 0x315b,
        0xffda..=0xffdc => code - 0xffda + 0x3161,
        0xffe0 => 0xa2,
        0xffe1 => 0xa3,
        0xffe2 => 0xac,
        0xffe3 => 0xaf,
        0xffe4 => 0xa6,
        0xffe5 => 0xa5,
        0xffe6 => 0x20a9,
        0xffe8 => 0x2502,
        0xffe9..=0xffec => code - 0xffe9 + 0x2190,
        0xffed => 0x25a0,
        0xffee => 0x25cb,
        _ => code,
    }
}

/// Every character there is.
fn every_char() -> impl Iterator<Item = char> {
    (0..=u32::from(char::MAX)).filter_map(char::from_u32)
}

#[test]
fn every_character_of_the_halfwidth_and_fullwidth_block_folds_as_the_list_says() {
    for code in 0xff00..=0xffef_u32 {
        let c = char::from_u32(code).unwrap();
        assert_eq!(u32::from(width(c)), listed(code), "U+{code:04X}");
    }
    assert_eq!(HALF_WIDTH_FORMS.chars().count(), 63);
    assert_eq!(width('\u{3000}'), ' ', "the ideographic space is the space");
}

#[test]
fn no_character_outside_the_block_has_a_second_width_but_the_ideographic_space() {
    for c in every_char().filter(|c| !('\u{ff00}'..='\u{ffef}').contains(c) && *c != '\u{3000}') {
        assert_eq!(width(c), c, "U+{:04X}", u32::from(c));
    }
}

#[test]
fn hiragana_is_katakana_and_no_other_character_changes() {
    for c in every_char() {
        let code = u32::from(c);
        let want = if (0x3041..=0x3096).contains(&code) || (0x309d..=0x309e).contains(&code) { code + 0x60 } else { code };
        assert_eq!(u32::from(kana(c)), want, "U+{code:04X}");
    }
}

#[test]
fn the_voiced_mark_goes_with_23_letters_and_the_semi_voiced_mark_with_5() {
    for (mark, want) in [('\u{ff9e}', &VOICED[..]), ('\u{ff9f}', &SEMI_VOICED[..])] {
        let got: Vec<(u32, u32)> = every_char().filter_map(|c| voiced(c, mark).map(|v| (u32::from(c), u32::from(v)))).collect();
        assert_eq!(got, want, "the mark U+{:04X}", u32::from(mark));
    }
    assert_eq!(voiced('\u{30ab}', '\u{ff9e}'), None, "a full-width letter and the half-width mark are two characters");
    assert_eq!(voiced('\u{ff76}', '\u{3099}'), None, "a combining mark typed apart is not the half-width mark");
}

#[test]
fn folding_twice_is_folding_once() {
    for c in every_char() {
        assert_eq!(width(width(c)), width(c), "width of U+{:04X}", u32::from(c));
        assert_eq!(kana(kana(c)), kana(c), "Kana of U+{:04X}", u32::from(c));
        let both = kana(width(c));
        assert_eq!(kana(width(both)), both, "both of U+{:04X}", u32::from(c));
    }
}
