//! The marks of the languages of the Language dialog: CLDR's decimal and grouping marks, in the digits 0 to 9, for a language by its tag and by its number.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::{CellAddress, EvalCtx, Evaluator, Value};

/// Each language whose marks are not en-US's beyond the ones of the older lists: the primary language of its tag, the primary language of its LCID numbers, the decimal
/// mark and the grouping mark. The narrow space CLDR writes is the space that does not break a line, as in French.
const FURTHER: [(&str, u32, char, char); 43] = [
    ("af", 0x36, ',', '\u{a0}'),
    ("az", 0x2C, ',', '.'),
    ("ba", 0x6D, '.', '\u{a0}'),
    ("be", 0x23, ',', '\u{a0}'),
    ("br", 0x7E, ',', '\u{a0}'),
    ("ca", 0x03, ',', '.'),
    ("dsb", 0x2E, ',', '.'),
    ("eu", 0x2D, ',', '.'),
    ("ff", 0x67, ',', '\u{a0}'),
    ("fo", 0x38, ',', '.'),
    ("fy", 0x62, ',', '.'),
    ("gl", 0x56, ',', '.'),
    ("gsw", 0x84, '.', '\''),
    ("hsb", 0x2E, ',', '.'),
    ("hy", 0x2B, ',', '\u{a0}'),
    ("is", 0x0F, ',', '.'),
    ("ka", 0x37, ',', '\u{a0}'),
    ("kk", 0x3F, ',', '\u{a0}'),
    ("kl", 0x6F, ',', '.'),
    ("ks", 0x60, '.', '\u{60c}'),
    ("ky", 0x40, ',', '\u{a0}'),
    ("lb", 0x6E, ',', '.'),
    ("lo", 0x54, ',', '.'),
    ("mk", 0x2F, ',', '.'),
    ("oc", 0x82, ',', '\u{a0}'),
    ("ps", 0x63, ',', '.'),
    ("rm", 0x17, ',', '\u{a0}'),
    ("rw", 0x87, ',', '.'),
    ("sah", 0x85, ',', '\u{a0}'),
    ("se", 0x3B, ',', '\u{a0}'),
    ("smn", 0x3B, ',', '\u{a0}'),
    ("sq", 0x1C, ',', '\u{a0}'),
    ("tg", 0x28, ',', '\u{a0}'),
    ("tk", 0x42, ',', '\u{a0}'),
    ("tn", 0x32, '.', '\''),
    ("ts", 0x31, ',', '\u{a0}'),
    ("tt", 0x44, ',', '\u{a0}'),
    ("tzm", 0x5F, ',', '\u{a0}'),
    ("uz", 0x43, ',', '\u{a0}'),
    ("ve", 0x33, ',', '\u{a0}'),
    ("vi", 0x2A, ',', '.'),
    ("wo", 0x88, ',', '.'),
    ("xh", 0x34, '.', '\u{a0}'),
];

/// Works `formula` out on a blank shape of a drawing whose language is `language`.
fn eval_in(language: &str, formula: &str) -> Value {
    let shape = ShapeBuilder::new(1).row_formula("User", None, RowKey::name("Probe"), "Value", formula, "0");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build();
    Arc::make_mut(&mut doc.props).language = Some(Arc::from(language));
    let at = CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), CellAddr::in_row("User", None, RowKey::name("Probe"), "Value"));
    let mut ctx = EvalCtx::default();
    Evaluator::new(&doc, &mut ctx).evaluate(&at)
}

#[test]
fn each_further_language_has_its_marks_by_its_tag_and_by_its_number() {
    let mut wrong = Vec::new();
    for (tag, primary, decimal, group) in FURTHER {
        let want = Locale { decimal, group };
        // The number of the language alone, and a number of the language that the program's table of numbers does not list, which its low ten bits still name.
        for (how, got) in [("tag", Locale::of_tag(tag)), ("number", Locale::of_lcid(primary)), ("unlisted number", Locale::of_lcid(0xFC00 | primary))]
        {
            if got != want {
                wrong.push(format!("{tag} by {how}: {got:?}, expected {want:?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} readings differ:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_number_in_catalan_and_vietnamese_has_the_marks_of_that_language() {
    for (tag, lcid) in [("ca-ES", 1027), ("vi-VN", 1066)] {
        assert_eq!(eval_in(tag, r##"FORMAT(1234.5,"#,##0.0")"##), Value::text("1.234,5"), "{tag} by the drawing's language");
        assert_eq!(eval_in("en-US", &format!(r##"FORMATEX(1234.5,"#,##0.0",,,{lcid})"##)), Value::text("1.234,5"), "{tag} by its number");
        // A number joined to a text takes the decimal mark, without a grouping mark.
        assert_eq!(eval_in(tag, r#""x"&1234.5"#), Value::text("x1234,5"), "{tag} joined to a text");
        assert_eq!(eval_in(tag, "DECIMALSEP()"), Value::text(","), "{tag}");
    }
}

#[test]
fn a_language_in_no_list_takes_the_marks_of_us_english() {
    // A tag no list holds, a language of the dialog that CLDR writes as US English does, and numbers that name no language.
    for tag in ["tlh", "qaa-001", "zu-ZA", ""] {
        assert_eq!(Locale::of_tag(tag), Locale::EN_US, "{tag:?}");
    }
    for lcid in [0, 0x7F, 0x400, 0x435, 0x3FF, u32::MAX] {
        assert_eq!(Locale::of_lcid(lcid), Locale::EN_US, "{lcid:#x}");
    }
    assert_eq!(eval_in("zu-ZA", r##"FORMAT(1234.5,"#,##0.0")"##), Value::text("1,234.5"));
}

#[test]
fn a_sami_language_reads_the_same_by_its_number_as_by_its_tag() {
    // CLDR writes Northern and Inari Sami with a comma and a space, and has no marks for Lule Sami: its numbers share one primary language, and each reads as its tag.
    assert_eq!(Locale::of_lcid(0x103B), Locale::of_tag("smj-NO"));
    assert_eq!(Locale::of_lcid(0x103B), Locale::EN_US);
    for (tag, lcid) in [("se-NO", 0x043B), ("smn-FI", 0x243B)] {
        assert_eq!(Locale::of_lcid(lcid), Locale { decimal: ',', group: '\u{a0}' }, "{tag} by its number");
        assert_eq!(Locale::of_tag(tag), Locale::of_lcid(lcid), "{tag}");
    }
}
