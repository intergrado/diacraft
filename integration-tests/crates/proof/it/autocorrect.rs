//! AutoCorrect: texts typed one character at a time (`autocorrect.tsv`), each switch alone, what one correction holds, the default list and the laws of the rules.

use diacraft_doc::lang::parse;
use diacraft_proof::autocorrect::{Exceptions, Fix, Quotes, Replacements, Rules, Typed, correct};
use diacraft_testkit_base::tsv;
use proptest::prelude::*;

const TABLE: &str = include_str!("autocorrect.tsv");

/// The texts of a row: what a file writes with an escape, what it refuses, and other letters.
const CELL: &str = "[a-c\\t\\n\\r\\\\ é\u{feff}]{0,6}";

/// The ten switches, in the order of [`Rules`].
const SWITCHES: [Switch; 10] = [
    ("replace_text", |r| &mut r.replace_text, "So teh ", "So the "),
    ("caps_lock", |r| &mut r.caps_lock, "So hELLO ", "So Hello "),
    ("two_initial_capitals", |r| &mut r.two_initial_capitals, "So TWo ", "So Two "),
    ("day_names", |r| &mut r.day_names, "So monday ", "So Monday "),
    ("sentence_capitals", |r| &mut r.sentence_capitals, "Ok. so ", "Ok. So "),
    ("smart_quotes", |r| &mut r.smart_quotes, "So \"x\" ", "So “x” "),
    ("fractions", |r| &mut r.fractions, "So 1/2 ", "So ½ "),
    ("ordinals", |r| &mut r.ordinals, "So 1st ", "So 1st "),
    ("dashes", |r| &mut r.dashes, "So -- b ", "So – b "),
    ("arrows_and_faces", |r| &mut r.arrows_and_faces, "So --> ", "So → "),
];

/// A switch: its name in the table, where it is, and a text that no other switch changes with what it becomes.
type Switch = (&'static str, fn(&mut Rules) -> &mut bool, &'static str, &'static str);

/// Every rule but the one named, and every rule for no name.
fn without(name: &str) -> Rules {
    let mut rules = Rules::ALL;
    if !name.is_empty() {
        let (_, switch, ..) = SWITCHES.iter().find(|(known, ..)| *known == name).expect("the name of a switch");
        *switch(&mut rules) = false;
    }
    rules
}

/// The marks of a language, and those of English for a text that is no tag.
fn quotes(language: &str) -> Quotes {
    Quotes::of(&parse(language).or_else(|_| parse("en")).expect("a tag"))
}

/// What `text` becomes when it is typed one character at a time, and the letters raised in it.
fn type_in(text: &str, language: &str, rules: &Rules) -> (String, String) {
    let (list, exceptions, quotes) = (Replacements::default_for(language), Exceptions::default(), quotes(language));
    let (mut out, mut raised) = (String::new(), Vec::new());
    for c in text.chars() {
        // A line end is typed in the paragraph that it ends.
        let start = out.rfind('\n').map_or(0, |at| at + 1);
        out.push(c);
        let before = &out[start..];
        let typed = Typed { before, after: "", paragraph_start: true, language, quotes };
        let Some(fix) = correct(&typed, rules, &list, &exceptions) else { continue };
        let paragraph = fix.applied_to(before);
        if let Some((from, to)) = fix.superscript {
            raised.push(paragraph.chars().take(to).skip(from).collect::<String>());
        }
        out.truncate(start);
        out.push_str(&paragraph);
    }
    (out, raised.join(" "))
}

/// The correction of an `en-US` text with every rule on and the lists DiaCraft carries.
fn fix_of(before: &str, after: &str, paragraph_start: bool) -> Option<Fix> {
    let typed = Typed { before, after, paragraph_start, language: "en-US", quotes: quotes("en-US") };
    correct(&typed, &Rules::ALL, &Replacements::default_for("en"), &Exceptions::default())
}

#[test]
fn each_text_of_the_table_becomes_what_is_wanted() {
    for row in tsv::rows(TABLE) {
        let (typed, language) = (row.get("typed"), row.get("language"));
        let (text, raised) = type_in(&format!("{typed} "), language, &without(row.get("off")));
        assert_eq!((text, raised.as_str()), (format!("{} ", row.get("wanted")), row.get("raised")), "{} {typed:?} in {language}", row.id());
    }
}

#[test]
fn a_switch_turns_its_own_rule_off_and_no_other() {
    for (own, _, typed, wanted) in SWITCHES {
        let with_all = type_in(typed, "en-US", &Rules::ALL);
        assert_eq!(with_all.0, wanted, "{own}");
        for (off, ..) in SWITCHES {
            let got = type_in(typed, "en-US", &without(off));
            if off == own {
                assert_eq!(got, (typed.to_owned(), String::new()), "{own} is off");
                assert_ne!(got, with_all, "{own} does something");
            } else {
                assert_eq!(got, with_all, "{own} acts with {off} off");
            }
        }
    }
}

#[test]
fn with_every_rule_off_a_text_stays_as_it_is_typed() {
    assert!(!Rules::NONE.any() && Rules::default() == Rules::ALL);
    for row in tsv::rows(TABLE) {
        let typed = format!("{} ", row.get("typed"));
        assert_eq!(type_in(&typed, row.get("language"), &Rules::NONE), (typed.clone(), String::new()));
    }
}

#[test]
fn several_rules_give_one_fix_of_the_characters_that_change() {
    assert_eq!(fix_of("teh ", "", true), Some(Fix { from: 0, to: 3, text: "The".into(), superscript: None }));
    assert_eq!(fix_of("Say teh ", "", true), Some(Fix { from: 5, to: 7, text: "he".into(), superscript: None }));
    assert_eq!(fix_of("A -- 1st ", "", true), Some(Fix { from: 2, to: 4, text: "–".into(), superscript: Some((5, 7)) }));
    assert_eq!(fix_of("The 1st ", "", true), Some(Fix { from: 5, to: 7, text: "st".into(), superscript: Some((5, 7)) }));
    assert_eq!(fix_of("The ", "", true), None);
    assert_eq!(fix_of("", "teh ", true), None);
}

#[test]
fn a_word_cut_at_the_start_of_a_text_is_left_alone() {
    assert_eq!(fix_of("teh ", "", false), None);
    assert_eq!(fix_of("x teh ", "", false).map(|fix| fix.applied_to("x teh ")).as_deref(), Some("x the "));
}

#[test]
fn what_follows_the_caret_says_what_a_single_quotation_mark_means() {
    let mark = |after| fix_of("Of '", after, true).map(|fix| fix.text);
    assert_eq!(mark("99 and on").as_deref(), Some("’"), "a year");
    assert_eq!(mark("x").as_deref(), Some("‘"));
    let german = Typed { before: "‚geht'", after: "s", paragraph_start: true, language: "de-DE", quotes: quotes("de-DE") };
    let fix = correct(&german, &Rules::ALL, &Replacements::default(), &Exceptions::default()).expect("a fix");
    assert_eq!(fix.text, "’", "a contraction inside a quotation");
}

#[test]
fn the_lists_of_the_person_are_the_ones_that_act() {
    let mut list = Replacements::default();
    list.set("a\tb", "x\ny").expect("a row");
    list.set("ms", "milliseconds").expect("a row");
    let exceptions = Exceptions::with(&["XYz".into()], &["bzw".into()]);
    let fixed = |before: &str| {
        let typed = Typed { before, after: "", paragraph_start: true, language: "de-DE", quotes: quotes("de-DE") };
        correct(&typed, &Rules::ALL, &list, &exceptions).map_or_else(|| before.to_owned(), |fix| fix.applied_to(before))
    };
    for (before, wanted) in [
        ("So a\tb ", "So x\ny "),
        ("In ms ", "In milliseconds "),
        ("In MS ", "In MILLISECONDS "),
        ("Ein XYz ", "Ein XYz "),
        ("Ein ABc ", "Ein Abc "),
        ("Das bzw. dies ", "Das bzw. dies "),
        ("Das usw. dies ", "Das usw. Dies "),
        ("So teh ", "So teh "),
    ] {
        assert_eq!(fixed(before), wanted);
    }
}

#[test]
fn the_default_list_leaves_arrows_and_faces_alone() {
    let list = Replacements::default_for("en");
    for typed in ["->", "<-", "=>", "-->", "==>", "<=>", "<--", "<==", ":-)", ":)", ":-(", ":(", ":-|", ":|"] {
        assert_eq!(list.get(typed), None, "{typed}");
    }
    assert_eq!((list.get("teh"), list.get("(c)")), (Some("the"), Some("©")));
}

/// Pieces that the rules look for, printable ASCII and any characters.
fn a_text() -> impl Strategy<Value = String> {
    let piece = prop_oneof![
        prop::sample::select(vec![
            "teh", "TWo", "hELLO", "monday", "it's", "\"", "'", "6", "1/2", "1st", "'99", "1'000", " -- ", "-->", ":-)", "(c)", "...", ". ", "; ",
            " ", "\n", "\u{a0}", "ij", "İ", "Σ", "日本", "שלום", "\u{fffc}", "\u{301}",
        ])
        .prop_map(str::to_owned),
        "[ -~]{0,4}",
        "\\PC{0,3}",
    ];
    prop::collection::vec(piece, 0..8).prop_map(|pieces| pieces.concat())
}

fn a_language() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["en-US", "en-GB", "de-DE", "fr-FR", "it-IT", "tr-TR", "nl-NL", "sv-SE", "ja-JP", "he-IL", "x-none", "", "no tag"])
}

fn some_rules() -> impl Strategy<Value = Rules> {
    any::<[bool; 10]>().prop_map(|on| {
        let mut rules = Rules::NONE;
        for ((_, switch, ..), on) in SWITCHES.iter().zip(on) {
            *switch(&mut rules) = on;
        }
        rules
    })
}

proptest! {
    #[test]
    fn a_corrected_text_gives_no_second_correction(
        before in a_text(),
        after in a_text(),
        paragraph_start in any::<bool>(),
        language in a_language(),
        rules in some_rules(),
    ) {
        let (list, exceptions) = (Replacements::default_for("en"), Exceptions::default());
        let typed = Typed { before: &before, after: &after, paragraph_start, language, quotes: quotes(language) };
        if let Some(fix) = correct(&typed, &rules, &list, &exceptions) {
            prop_assert!(fix.from <= fix.to && fix.to <= before.chars().count(), "{fix:?}");
            let once = fix.applied_to(&before);
            if let Some((from, to)) = fix.superscript {
                prop_assert!(from + 2 == to && to <= once.chars().count(), "{fix:?}");
            }
            let again = correct(&Typed { before: &once, ..typed }, &rules, &list, &exceptions);
            // An ordinal is raised again, since a text does not show its raised letters.
            let twice = again.map_or_else(|| once.clone(), |fix| fix.applied_to(&once));
            prop_assert_eq!(twice, once);
        }
    }

    #[test]
    fn a_list_is_read_back_as_it_was_written(rows in prop::collection::vec((CELL, CELL), 0..12)) {
        let mut list = Replacements::default();
        let taken = rows.iter().filter(|(typed, replacement)| list.set(typed, replacement).is_ok()).count();
        prop_assert!(list.len() <= taken);
        prop_assert_eq!(Replacements::parse(&list.write()), Ok(list));
    }

    #[test]
    fn any_text_is_a_list_or_is_refused(text in "[a-c\\t\\n\\r\\\\ ]{0,40}") {
        if let Ok(list) = Replacements::parse(text.as_bytes()) {
            prop_assert_eq!(Replacements::parse(&list.write()), Ok(list));
        }
    }
}
