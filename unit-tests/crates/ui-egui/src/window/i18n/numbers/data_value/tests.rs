//! An amount with the marks of the person's region: what is shown, what is taken, and that the box takes back what it shows.

use diacraft_doc::splitmix64;
use diacraft_i18n::Region;

use super::super::{follow, format_of};
use super::{ENGINES, Marks, amount_typed, data_shown, data_typed};

/// The regions whose marks, blanks and grouping the amounts go through.
const REGIONS: [&str; 8] = ["en-US", "de-DE", "fr-FR", "de-CH", "pt-PT", "pl-PL", "en-IN", "ja-JP"];

fn marks(tag: &str) -> Marks {
    Marks::of(&format_of(&Region::from_tag(tag)))
}

#[test]
fn the_marks_of_a_region_have_its_mark_of_thousands_a_blank_too() {
    assert_eq!(marks("en-US"), ENGINES);
    assert_eq!(marks("de-DE"), Marks { decimal: ',', thousands: Some('.') });
    assert_eq!(marks("pt-BR"), Marks { decimal: ',', thousands: Some('.') });
    for tag in ["fr-FR", "sv-SE", "pl-PL"] {
        let marks = marks(tag);
        assert!(marks.decimal == ',' && marks.thousands.is_some_and(char::is_whitespace), "{tag}: {marks:?}");
    }
}

/// The table of the rule, for Germany: what is typed, and what the engine is given.
#[test]
fn an_amount_is_read_with_the_marks_of_a_region_with_the_comma() {
    let german = marks("de-DE");
    for (typed, given) in [
        ("12.50", "12.50"),
        ("12,50", "12.50"),
        ("1,234", "1.234"),
        ("1.234", "1234"),
        ("0.234", "0.234"),
        ("1.234,50", "1234.50"),
        ("1.234.567", "1234567"),
        ("1.234.567,8", "1234567.8"),
        ("$1.234,60", "$1234.60"),
        ("$-1.234,50", "$-1234.50"),
        ("12,50 EUR", "12.50 EUR"),
        ("12,50\u{a0}\u{20ac}", "12.50\u{a0}\u{20ac}"),
        ("12345.678", "12345.678"),
        (",5", ".5"),
        ("5,", "5."),
        ("lots", "lots"),
        ("", ""),
    ] {
        assert_eq!(amount_typed(german, typed).as_deref(), Some(given), "{typed}");
    }
    for refused in
        ["1,234.50", "1,234,567", "12,34.50", "12.34,50", "0.123,50", "1.2345,5", "1234.567,5", "1.234.5", "1 234,50", "1,5,0", ",", "3 x 5,0"]
    {
        assert_eq!(amount_typed(german, refused), None, "{refused}");
    }
}

/// France parts thousands by a blank, a common one or a no-break one, so that a point is the decimal mark there beside the comma.
#[test]
fn an_amount_is_read_with_blanks_between_its_thousands_where_the_region_writes_them() {
    let french = marks("fr-FR");
    for (typed, given) in [
        ("1 234,50 \u{20ac}", "1234.50 \u{20ac}"),
        ("1\u{a0}234,50", "1234.50"),
        ("1\u{202f}234\u{202f}567", "1234567"),
        ("1 234.50", "1234.50"),
        ("1.234", "1.234"),
        ("12,50 EUR", "12.50 EUR"),
    ] {
        assert_eq!(amount_typed(french, typed).as_deref(), Some(given), "{typed:?}");
    }
    for refused in ["1.234,50", "12 34,50", "1 2345", "1.234.567", "1,234.50"] {
        assert_eq!(amount_typed(french, refused), None, "{refused}");
    }
}

#[test]
fn a_text_with_numbers_has_the_marks_of_the_region_and_every_other_mark_stays() {
    let german = marks("de-DE");
    for (written, shown) in [
        ("$1,234.50", "$1.234,50"),
        ("$-1,234,567.89", "$-1.234.567,89"),
        ("12.50 EUR", "12,50 EUR"),
        ("999", "999"),
        ("1.5E+10", "1,5E+10"),
        ("(12.5, 3 in, 1/8 in).", "(12,5, 3 in, 1/8 in)."),
        ("12,50", "12,50"),
        ("1.2.3", "1.2.3"),
        ("", ""),
    ] {
        assert_eq!(ENGINES.rewritten(written, german), shown, "{written}");
    }
    let ungrouped = Marks { thousands: None, ..german };
    assert_eq!(ENGINES.rewritten("1,234.50 mm", ungrouped), "1234,50 mm");
    // What a program is told: the engine's marks again, whichever of the two decimal marks was typed.
    for (held, told) in [("$1.234,50", "$1,234.50"), ("12.50", "12.50"), ("1.234", "1,234"), ("12,", "12,"), ("1,234.50", "1,234.50")] {
        assert_eq!(german.rewritten(held, ENGINES), told, "{held}");
    }
}

/// What a box shows it takes back as the same amount, in each region.
#[test]
fn an_amount_that_is_shown_is_taken_back_as_the_same_for_random_amounts() {
    let regions = ["de-DE", "pt-BR", "fr-FR", "es-ES", "it-IT", "sv-SE", "pl-PL", "da-DK", "nl-NL", "ru-RU"].map(marks);
    let mut state = 0x0031_c0de_u64;
    for round in 0..4_000_usize {
        state = splitmix64(state);
        // From nothing to some ten thousand millions, in hundredths, with and without a sign, a code and decimals.
        let hundredths = state >> (22 + state % 40);
        let (whole, cents) = (hundredths / 100, hundredths % 100);
        let mut grouped = whole.to_string();
        let mut at = grouped.len();
        while at > 3 {
            at -= 3;
            grouped.insert(at, ',');
        }
        let (before, after) = [("$", ""), ("$-", ""), ("", " EUR"), ("", " \u{20ac}")][round % 4];
        let decimals = if round % 3 == 0 { String::new() } else { format!(".{cents:02}") };
        let written = format!("{before}{grouped}{decimals}{after}");
        let given = format!("{before}{whole}{decimals}{after}");
        for region in regions {
            let shown = ENGINES.rewritten(&written, region);
            assert_eq!(amount_typed(region, &shown).as_deref(), Some(given.as_str()), "{written} is shown {shown} with {region:?}");
            assert_eq!(region.rewritten(&shown, ENGINES), written, "{shown}");
        }
    }
}

/// A random amount of `kind` as the engine writes it, without a mark of thousands and with the point.
fn random_amount(state: &mut u64, kind: &str) -> String {
    *state = splitmix64(*state);
    let whole_len = 1 + usize::try_from(*state % 9).unwrap();
    let mut whole = String::new();
    for at in 0..whole_len {
        *state = splitmix64(*state);
        let digit = if at == 0 { 1 + (*state % 9) as u8 } else { (*state % 10) as u8 };
        whole.push(char::from(b'0' + digit));
    }
    *state = splitmix64(*state);
    let decimal_len = usize::try_from(*state % 5).unwrap();
    let mut decimals = String::new();
    for _ in 0..decimal_len {
        *state = splitmix64(*state);
        decimals.push(char::from(b'0' + (*state % 10) as u8));
    }
    let number = if decimal_len == 0 { whole } else { format!("{whole}.{decimals}") };
    if kind != "currency" {
        return number;
    }
    *state = splitmix64(*state);
    let (before, after) = [("", ""), ("$", ""), ("$-", ""), ("-", ""), ("\u{20ac}", ""), ("USD ", ""), ("", " EUR"), ("", " \u{20ac}")]
        [usize::try_from(*state % 8).unwrap()];
    format!("{before}{number}{after}")
}

#[test]
fn an_amount_with_the_point_is_shown_and_taken_back_as_the_same_in_every_region() {
    let mut checked = 0_usize;
    for tag in REGIONS {
        follow(Some(format_of(&Region::from_tag(tag))));
        let mut state = 0x05e1_a031_u64;
        for kind in ["currency", "number", "duration"] {
            for _ in 0..300 {
                let amount = random_amount(&mut state, kind);
                let shown = data_shown(kind, &amount);
                assert_eq!(data_typed(kind, &shown).as_deref(), Some(amount.as_str()), "{tag} {kind}: {amount:?} shown as {shown:?}");
                checked += 1;
            }
        }
    }
    assert_eq!(checked, 7_200);
    follow(None);
}

#[test]
fn an_amount_with_marks_of_thousands_is_shown_and_taken_back_as_the_same_number_without_them() {
    for tag in REGIONS {
        follow(Some(format_of(&Region::from_tag(tag))));
        let region = marks(tag);
        for (amount, number) in
            [("1,000", "1000"), ("$1,234.50", "$1234.50"), ("$-1,234,567.89", "$-1234567.89"), ("12,345.678 EUR", "12345.678 EUR")]
        {
            let shown = data_shown("currency", amount);
            let taken = data_typed("currency", &shown).unwrap_or_else(|| panic!("{tag}: {amount} is shown as {shown} and refused"));
            if region.decimal == ',' {
                assert_eq!(taken.as_str(), number, "{tag}: {amount} is shown as {shown}");
                assert!(!taken.chars().any(|c| ENGINES.is_thousands(c)), "{tag}: {taken} has a mark of thousands");
            }
            let held = amount_typed(ENGINES, &taken).unwrap_or_else(|| panic!("{tag}: {taken} is no amount"));
            assert_eq!(held.as_str(), number, "{tag}: {amount} is shown as {shown} and taken as {taken}");
            assert!(!held.chars().any(|c| ENGINES.is_thousands(c)), "{tag}: {held} has a mark of thousands");
        }
    }
    follow(None);
}

#[test]
fn an_amount_with_two_readings_is_read_as_the_document_says() {
    for tag in REGIONS {
        follow(Some(format_of(&Region::from_tag(tag))));
        let region_marks = marks(tag);
        let for_a_point = if region_marks.decimal == ',' && region_marks.thousands == Some('.') { "1234" } else { "1.234" };
        assert_eq!(data_typed("currency", "1.234").as_deref(), Some(for_a_point), "{tag}: {region_marks:?}");
    }
    follow(None);
}
