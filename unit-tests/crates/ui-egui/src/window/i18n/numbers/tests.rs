//! The decimal mark of the person's region: what is shown with it, what is read, and that the two are each other's way back.

mod sources;

use diacraft_doc::splitmix64;
use diacraft_engine::lengths::{MEASURE_UNITS, angle_text, length_text, number_text, parse_length};
use diacraft_i18n::Region;
use diacraft_units::Unit;

use super::DecimalMark::{self, Comma, Point};
use super::{data_shown, data_typed, follow, format_of, is_mark, lengths_marked, regional, universal};

/// The texts with what they are in a region with a point and in one with a comma; `None` is a refusal.
const TYPED: [(&str, Option<f64>, Option<f64>); 31] = [
    ("2", Some(2.0), Some(2.0)),
    ("2.5", Some(2.5), Some(2.5)),
    ("2,5", None, Some(2.5)),
    ("2,5 in", None, Some(2.5)),
    ("0,75pt", None, Some(0.75 / 72.0)),
    ("1,234", None, Some(1.234)),
    (".5", Some(0.5), Some(0.5)),
    (",5", None, Some(0.5)),
    ("-,5 in", None, Some(-0.5)),
    ("\u{2212},5", None, Some(-0.5)),
    ("2 * (,5 + 1,5)", None, Some(4.0)),
    ("2.", Some(2.0), Some(2.0)),
    ("2,", None, Some(2.0)),
    ("2, ", None, Some(2.0)),
    ("5,5 ft", None, Some(66.0)),
    ("5,5'", None, Some(66.0)),
    ("1 ft 2,5 in", None, Some(14.5)),
    ("1 ft. 2.5 in.", Some(14.5), Some(14.5)),
    ("1'2,5\"", None, Some(14.5)),
    ("2,5 in + 1.5 in", None, Some(4.0)),
    ("1.234,5", None, None),
    ("1,234.5", None, None),
    ("1,234,5", None, None),
    ("1.234.5", None, None),
    ("5', 6\"", None, None),
    ("5',6\"", None, None),
    ("5 ft ,6 in", None, None),
    ("5, 6", None, None),
    ("5,-6", None, None),
    ("1,5, 6", None, None),
    ("MAX(1,2)", None, None),
];

/// The texts that the boxes and the lines of the window hold, each with the comma.
const SHOWN: [(&str, &str); 14] = [
    ("2.5", "2,5"),
    ("-0.0625 in", "-0,0625 in"),
    ("33.3%", "33,3%"),
    ("3 ft. 6.5 in.", "3 ft. 6,5 in."),
    ("3 ft. 6 in.", "3 ft. 6 in."),
    ("-1 ft. 0.25 in.", "-1 ft. 0,25 in."),
    ("2.25 ew.", "2,25 ew."),
    ("2 ew.", "2 ew."),
    ("1.5e119 in", "1,5e119 in"),
    ("-1.5e-7", "-1,5e-7"),
    ("8.5 in x 11 in", "8,5 in x 11 in"),
    ("Medium rounding, 0.25 in", "Medium rounding, 0,25 in"),
    ("250.00 \u{d7} 140.50 mm", "250,00 \u{d7} 140,50 mm"),
    ("", ""),
];

/// The regions whose marks, blanks and grouping the numbers go through.
const REGIONS: [&str; 8] = ["en-US", "de-DE", "fr-FR", "de-CH", "pt-PT", "pl-PL", "en-IN", "ja-JP"];

/// The characters of a short text of a number field: digits, both marks, an apostrophe, a blank, a sign and an equals sign.
const SHORT_CHARS: &[u8] = b"019.,' -=";

/// What a box in inches makes of `typed` where the person writes `mark`: the length, or the engine's words.
fn read(mark: DecimalMark, typed: &str) -> Result<f64, String> {
    parse_length(&mark.universal(typed), Unit::Inch)
}

#[track_caller]
fn assert_reads(mark: DecimalMark, typed: &str, inches: f64) {
    let got = read(mark, typed);
    assert!(got.as_ref().is_ok_and(|got| (got - inches).abs() < 1.0e-9), "{typed:?} with {mark:?}: {got:?}, not {inches}");
}

#[test]
fn a_box_reads_both_marks_where_the_person_writes_the_comma_and_the_point_alone_elsewhere() {
    for (typed, with_a_point, with_a_comma) in TYPED {
        for (mark, expected) in [(Point, with_a_point), (Comma, with_a_comma)] {
            match expected {
                Some(inches) => assert_reads(mark, typed, inches),
                None => assert!(read(mark, typed).is_err(), "{typed:?} with {mark:?}: {:?}", read(mark, typed)),
            }
        }
    }
}

/// What is no number of the region reaches the reader as it was typed, so that the words are those of a region with a point.
#[test]
fn a_refused_text_is_refused_in_the_words_it_always_was() {
    for (typed, _, with_a_comma) in TYPED {
        if with_a_comma.is_none() {
            assert_eq!(Comma.universal(typed), typed);
            assert_eq!(read(Comma, typed), read(Point, typed), "{typed:?}");
        }
        assert_eq!(Point.universal(typed), typed, "with the point nothing is touched");
    }
    assert!(read(Comma, "1.234,5").is_err_and(|words| words.contains("A comma between values is not allowed")));
}

/// In a formula of a region with the comma the semicolon parts the arguments. A comma parts them too where it can be no decimal mark.
#[test]
fn a_formula_has_the_semicolon_between_its_arguments_and_the_comma_in_its_numbers() {
    for (typed, given) in [
        ("=MAX(1;2)", "=MAX(1,2)"),
        ("=MAX(1,2)", "=MAX(1.2)"),
        ("=MAX(1,5;2)", "=MAX(1.5,2)"),
        ("=MAX(1.5;2)", "=MAX(1.5,2)"),
        ("=MAX(1, 2)", "=MAX(1, 2)"),
        ("=IF(Width>2, Height, 3)", "=IF(Width>2, Height, 3)"),
        ("=MAX(Scratch.X1,5)", "=MAX(Scratch.X1,5)"),
        ("=MIN(Width,1,5)", "=MIN(Width,1.5)"),
        ("=2,5 in + 1 in", "=2.5 in + 1 in"),
        (" =1,5e-3*2", " =1.5e-3*2"),
        ("=LEN(\"1,5;2\")+1,5", "=LEN(\"1,5;2\")+1.5"),
        // Three numbers with no blank between them are none that can be told apart: the reader refuses 1.2.3.
        ("=MAX(1,2,3)", "=MAX(1.2.3)"),
        ("=", "="),
    ] {
        assert_eq!(Comma.universal(typed), given, "{typed}");
        assert_eq!(Point.universal(typed), typed, "with the point nothing is touched");
    }
    for refused in ["MAX(1,2)", "2*IF(1,2,3)", "RGB(1,2,3)"] {
        assert_eq!(Comma.universal(refused), refused, "with no equals sign it is no formula");
    }
    assert_eq!(Comma.universal("2*(1,5)"), "2*(1.5)", "a bracket after an operator calls nothing");
}

#[test]
fn a_person_reads_the_mark_of_the_region_and_the_stop_of_a_unit_stays() {
    for (universal, with_a_comma) in SHOWN {
        assert_eq!(Point.regional(universal), universal);
        assert_eq!(Comma.regional(universal), with_a_comma);
        assert_eq!(Comma.universal(with_a_comma), universal, "and back");
    }
    // No text of a box is one of these; they stay all the same.
    for other in ["1.2.3", "2.", ".5", "v. 2"] {
        assert_eq!(Comma.regional(other), other);
    }
}

/// A box that nobody typed in holds the number it showed, whatever the number and the unit are: the same text comes back, letter for letter.
#[test]
fn what_is_shown_is_read_back_as_the_same_text_for_random_numbers_in_every_unit() {
    let mut state = 0x0031_dec1_u64;
    for round in 0..4_000_u32 {
        state = splitmix64(state);
        // From a millionth to ten to the fifteenth, of both signs, with all the digits a number can have.
        let size = 10_f64.powi(i32::try_from(state % 22).unwrap() - 6);
        let number = (state >> 11) as f64 / (1_u64 << 53) as f64 * size * if round % 2 == 0 { 1.0 } else { -1.0 };
        let unit = MEASURE_UNITS[usize::try_from(round).unwrap() % MEASURE_UNITS.len()].unit;
        for text in [length_text(number, unit), number_text(number), angle_text(number), format!("{number}"), format!("{number:.2} pt")] {
            let shown = Comma.regional(&text);
            assert_eq!(shown.bytes().filter(|b| is_mark(*b)).count(), text.bytes().filter(|b| is_mark(*b)).count(), "{text}");
            assert_eq!(
                shown.contains(','),
                text.bytes().zip(text.bytes().skip(1)).any(|pair| pair.0.is_ascii_digit() && pair.1 == b'.'),
                "{text} is {shown}"
            );
            assert_eq!(Comma.universal(&shown), text, "{shown}");
        }
    }
}

/// A sentence of the engine or a tip: a number before a unit has the mark. A version, a date, a name and an example between quotation marks stay.
#[test]
fn a_sentence_has_the_mark_on_its_lengths_and_nowhere_else() {
    for (said, read) in [
        ("points 1.5 mm apart, under the minimum of 2.54 mm (Options)", "points 1,5 mm apart, under the minimum of 2,54 mm (Options)"),
        ("a page of 210.5 by 99.25 inches", "a page of 210,5 by 99,25 inches"),
        ("a page of 210.5 by 99 inches", "a page of 210,5 by 99 inches"),
        ("from 0.01 in to 2 in (0.254 mm to 50.8 mm).", "from 0,01 in to 2 in (0,254 mm to 50,8 mm)."),
        ("a margin of 2.5 mm, or 0.0625 in.", "a margin of 2,5 mm, or 0,0625 in."),
        ("Prints at 87.5%.", "Prints at 87,5%."),
        ("Turned by 22.5 deg", "Turned by 22,5 deg"),
    ] {
        assert_eq!(lengths_marked(said), read);
    }
    for stays in [
        "The BPMN 2.0 Rule Set is in the drawing",
        "a model of BPMN 2.0 in this folder",
        "DiaCraft 0.3.1 in Berlin",
        "`Plan 2.5 in.vsdx` cannot be opened",
        "Plan 2.5 in.vsdx cannot be opened",
        "\u{201c}2.5 mm\u{201d} is not a number",
        "saved on 28.12.2026",
        "a number from 0.0001 to 10",
        "Sheet.5 mm",
        "",
    ] {
        assert_eq!(lengths_marked(stays), stays);
    }
}

#[test]
fn the_mark_is_the_regions_and_the_systems_own_setting_goes_first() {
    let mark = |region: &Region| DecimalMark::of(&format_of(region));
    for comma in ["de-DE", "de_AT.UTF-8", "pt-BR", "fr-FR", "fr-CA", "es-ES", "it-IT", "sv-SE", "da-DK", "nl-NL", "pl-PL", "ru-RU"] {
        assert_eq!(mark(&Region::from_tag(comma)), Comma, "{comma}");
    }
    for point in ["en-US", "en-GB", "ja-JP", "zh-Hans-CN", "de-CH", "es-MX", "C", "POSIX", "", "xx"] {
        assert_eq!(mark(&Region::from_tag(point)), Point, "{point}");
    }
    let set = |tag: &str, decimal: char| mark(&Region { decimal: Some(decimal), ..Region::from_tag(tag) });
    assert_eq!(set("en-US", ','), Comma);
    assert_eq!(set("de-DE", '.'), Point);
    assert_eq!(set("de-DE", '\''), Point, "a mark of a person's own is none that the boxes read");
}

/// Calls `visit` with every text of at most six characters of [`SHORT_CHARS`], the empty text first.
fn each_short_text(mut visit: impl FnMut(&str)) {
    let mut buf = [0_u8; 6];
    for len in 0..=6_usize {
        let count = SHORT_CHARS.len().pow(u32::try_from(len).unwrap_or(6));
        for mut code in 0..count {
            let mut at = len;
            while at > 0 {
                at -= 1;
                buf[at] = SHORT_CHARS[code % SHORT_CHARS.len()];
                code /= SHORT_CHARS.len();
            }
            visit(std::str::from_utf8(&buf[..len]).unwrap());
        }
    }
}

/// That every short text of `tag` is read, shown and typed with neither a panic nor a fault.
fn safe_in(tag: &str) {
    follow(Some(format_of(&Region::from_tag(tag))));
    let mut count = 0_usize;
    each_short_text(|text| {
        count += 1;
        let _ = regional(text);
        let _ = universal(text);
        let shown = data_shown("currency", text);
        let _ = data_typed("currency", &shown);
    });
    assert_eq!(count, 597_871, "{tag}");
    follow(None);
}

#[test]
fn short_texts_are_safe_in_the_united_states() {
    safe_in("en-US");
}

#[test]
fn short_texts_are_safe_in_germany() {
    safe_in("de-DE");
}

#[test]
fn short_texts_are_safe_in_france() {
    safe_in("fr-FR");
}

#[test]
fn short_texts_are_safe_in_switzerland() {
    safe_in("de-CH");
}

#[test]
fn short_texts_are_safe_in_portugal() {
    safe_in("pt-PT");
}

#[test]
fn short_texts_are_safe_in_poland() {
    safe_in("pl-PL");
}

#[test]
fn short_texts_are_safe_in_india() {
    safe_in("en-IN");
}

#[test]
fn short_texts_are_safe_in_japan() {
    safe_in("ja-JP");
}

#[test]
fn a_number_that_is_shown_is_read_back_as_the_same_text_in_every_region() {
    let mut checked = 0_usize;
    for tag in REGIONS {
        follow(Some(format_of(&Region::from_tag(tag))));
        each_short_text(|text| {
            if text.parse::<f64>().is_err() && parse_length(text, Unit::Inch).is_err() {
                return;
            }
            checked += 1;
            let shown = regional(text);
            assert_eq!(universal(&shown), text, "{tag}: {text:?} shown as {shown:?}");
        });
    }
    assert!(checked > 0, "some text of the set is a number");
    follow(None);
}

#[test]
fn a_number_with_two_readings_is_read_as_the_document_says() {
    for tag in REGIONS {
        follow(Some(format_of(&Region::from_tag(tag))));
        let text = "1.234";
        let read = universal(text);
        assert_eq!(read, text, "{tag}: the box keeps the point where it is not the mark of thousands");
        let inches = parse_length(&read, Unit::Inch).unwrap_or_else(|e| panic!("{tag}: {e}"));
        assert!((inches - 1.234).abs() < 1.0e-12, "{tag}: {inches}");
    }
    follow(None);
}
