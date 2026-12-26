//! The form of a formula that every program reads (`common_form`): a page's name without quotes (`bare_page_names`) and plain blanks between the parts (`plain_blanks`). The third part of it,
//! the own sheet of a page in full, is `page_cells.rs`.

use diacraft_formula::{MAX_SOURCE_BYTES, bare_page_names, common_form, may_need_common_form, parse, plain_blanks};
use proptest::prelude::*;

/// Whether a page of the drawing the tests speak of has `name` as its universal name.
fn universal(name: &str) -> bool {
    ["2024", "Plan"].contains(&name)
}

fn bare(source: &str) -> Option<String> {
    bare_page_names(source, &universal).map(|formula| formula.source.to_string())
}

fn plain(source: &str) -> Option<String> {
    plain_blanks(source).map(|formula| formula.source.to_string())
}

fn common(source: &str) -> Option<String> {
    common_form(source, &universal).map(|formula| formula.source.to_string())
}

#[test]
fn a_pages_name_loses_its_quotes_and_the_blanks_round_it() {
    for (quoted, want) in [
        ("Pages['Plan']!Sheet.5!Width", "Pages[Plan]!Sheet.5!Width"),
        ("Pages['Bob''s plan']!ThePage!PageWidth", "Pages[Bob's plan]!ThePage!PageWidth"),
        ("pages[ 'Site 2' ]!ThePage!X+PAGES['A']!ThePage!Y", "pages[Site 2]!ThePage!X+PAGES[A]!ThePage!Y"),
        ("Pages[ Plan ]!ThePage!X", "Pages[Plan]!ThePage!X"),
        ("Pages[Plan\u{a0}]!ThePage!X", "Pages[Plan]!ThePage!X"),
        ("\"Pages['A']\"&Pages['A']!ThePage!X", "\"Pages['A']\"&Pages[A]!ThePage!X"),
        // A name of digits is a number without its quotes, and finds a page that has it as its universal name.
        ("Pages['2024']!ThePage!X", "Pages[2024]!ThePage!X"),
    ] {
        assert!(parse(quoted).is_parsed(), "{quoted}");
        assert_eq!(bare(quoted).as_deref(), Some(want), "{quoted}");
        assert_eq!(bare(want), None, "{want} is bare already");
    }
}

#[test]
fn a_name_that_says_something_else_without_quotes_keeps_them() {
    for source in [
        "Pages['A]B']!ThePage!X",
        "Pages['''Plan''']!ThePage!X",
        "Pages[' Plan']!ThePage!X",
        "Pages['007']!ThePage!X",
        // No page of the drawing has the universal name 7.
        "Pages['7']!ThePage!X",
        // What is no page's name: a master's, a shape's, a text.
        "Masters['Old Meter']!ThePage!X",
        "'Pages[''A'']'!Width",
        "\"Pages['A']\"",
        "Pages[2]!ThePage!X",
        "Pages[007]!ThePage!X",
        "Pages['A']!X+",
        "Pages['A",
        "",
    ] {
        assert_eq!(bare(source), None, "{source}");
    }
    let long = format!("Pages['{}']!ThePage!X", "a".repeat(257));
    assert!(parse(&long).is_parsed());
    assert_eq!(bare(&long), None);
}

#[test]
fn a_blank_outside_ascii_between_two_parts_is_a_plain_one() {
    for blank in ["\u{a0}", "\u{2003}", "\u{3000}", "\u{202f}", "\u{2028}", "\u{85}"] {
        for form in [
            "1 IN+@Pages[Plan]!ThePage!PageWidth",
            "@Width@*@2@",
            "=@MAX@(@Width@,@,@F(@)@)",
            "8FT@4IN",
            "2@SQ.@IN.",
            "3[@cm@,@D@]",
            "10@°",
            "Sheet.5@!@Width",
            "Width@GT@2",
            "50@%",
            "Scratch.X[@2@]",
        ] {
            let (source, want) = (form.replace('@', blank), form.replace('@', " "));
            assert!(parse(&source).is_parsed(), "{form} with {blank:?}");
            assert_eq!(plain(&source).as_deref(), Some(want.as_str()), "{form} with {blank:?}");
            assert_eq!(parse(&source).ast, parse(&want).ast, "{form}");
        }
    }
    // The blanks of ASCII stay as they are, and so does one in a text, a name and the name of a page.
    for source in [
        "1 +\t2\n",
        "\"a\u{a0}b\"",
        "'Big\u{a0}disc'!Width",
        "Pages[Ground\u{a0}floor]!ThePage!X",
        "Pages['Ground\u{a0}floor']!ThePage!X",
        "Größe*2",
        "10°15'",
        "1+\u{a0}",
        "",
    ] {
        assert_eq!(plain(source), None, "{source}");
    }
    assert_eq!(plain("\"a\u{a0}b\"&\u{a0}'Big\u{a0}disc'!X").as_deref(), Some("\"a\u{a0}b\"& 'Big\u{a0}disc'!X"));
}

#[test]
fn a_name_with_spaces_that_a_plain_blank_would_join_to_the_word_before_it_is_quoted() {
    let source = "Width GT\u{a0}Big disc!Width";
    let formula = plain_blanks(source).unwrap();
    assert_eq!((&*formula.source, &formula.ast), ("Width _GT_ 'Big disc'!Width", &parse(source).ast));
    // After an operator that is no word nothing is joined.
    assert_eq!(plain("Width+\u{a0}Big disc!Width").as_deref(), Some("Width+ Big disc!Width"));
}

#[test]
fn the_three_forms_are_given_together() {
    assert_eq!(
        common("1 IN+\u{a0}Pages['Bob''s plan']!PageWidth*Masters[Door]!PageWidth").as_deref(),
        Some("1 IN+ Pages[Bob's plan]!ThePage!PageWidth*Masters[Door]!ThePage!PageWidth")
    );
    // A formula written anew for its blanks has a name of digits in quotes, which go after that.
    assert_eq!(common("Pages['2024']!X GT\u{a0}Big disc!Width").as_deref(), Some("Pages[2024]!ThePage!X _GT_ 'Big disc'!Width"));
    for source in ["Width*2", "Pages[Bob's plan]!ThePage!PAGENAME()", "Größe+1", "Pages['A']!X+"] {
        assert_eq!(common(source), None, "{source}");
    }
    for (source, may) in [("Width*2", false), ("Größe", true), ("Pages[A]!X", true), ("Masters[A]!X", true), ("ThePage!X", false), ("", false)] {
        assert_eq!(may_need_common_form(source), may, "{source}");
    }
}

#[test]
fn a_long_text_of_blanks_and_of_names_is_given_its_form() {
    let count = (MAX_SOURCE_BYTES - 3) / 3;
    assert_eq!(plain(&format!("1{}+1", "\u{3000}".repeat(count))), Some(format!("1{}+1", " ".repeat(count))));
    let nested = format!("{}1{}", "(\u{a0}".repeat(90), "\u{a0})".repeat(90));
    assert_eq!(plain(&nested), Some(nested.replace('\u{a0}', " ")));
    let list = |one: &str| format!("SUM({})", vec![one; 20_000].join(","));
    assert_eq!(common(&list("Pages['A']!X")), Some(list("Pages[A]!ThePage!X")));
}

fn blank() -> impl Strategy<Value = &'static str> {
    prop::sample::select(vec!["", "", " ", "\t", "\u{a0}", "\u{2003}", "\u{3000}"])
}

/// A cell, a call, a number or a text, the first two with some sheet before them or none. A `@` is where a blank may stand.
fn piece() -> impl Strategy<Value = String> {
    let pages = ["", "Pages['A']@!@", "pages[@'It''s'@]!", "Pages[@Plan@]@!", "Pages['2024']!", "Pages['7']!", "Masters['M']!", "ThePage!"];
    let shapes = ["", "", "Sheet.5@!@", "'Left\u{a0}door'!", "Big disc!"];
    let targets = ["Width", "User.Row", "Prop.X[@2@]", "PAGENAME(@)", "MAX(@1 IN@,@Pages['B']!X)", "5@IN", "\"a\u{a0}b\""];
    let one_of = |list: &[&'static str]| prop::sample::select(list.to_vec());
    (one_of(&pages), one_of(&shapes), one_of(&targets))
        .prop_map(|(page, shape, target)| if target.starts_with(['5', '"']) { target.to_owned() } else { format!("{page}{shape}{target}") })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2_048, ..ProptestConfig::default() })]

    /// The common form parses, holds no blank outside ASCII between two parts, and is its own common form. Plain blanks alone leave the tree as it was.
    #[test]
    fn the_common_form_is_a_formula_that_needs_no_other(
        pieces in prop::collection::vec((piece(), blank(), blank()), 1..6),
        joined in prop::sample::select(vec!["+", " GT ", "_LE_", "&"]),
    ) {
        let source = pieces.iter().map(|(piece, before, after)| format!("{before}{}{after}", piece.replace('@', before))).collect::<Vec<_>>().join(joined);
        let was = parse(&source);
        let Some(formula) = common_form(&source, &universal) else {
            prop_assert!(!was.is_parsed() || plain_blanks(&source).is_none(), "{:?}", source);
            return Ok(());
        };
        prop_assert!(was.is_parsed() && formula.is_parsed(), "{:?}", source);
        prop_assert!(plain_blanks(&formula.source).is_none(), "{:?}", formula.source);
        prop_assert!(common_form(&formula.source, &universal).is_none(), "once is enough: {:?}", formula.source);
        if let Some(plain) = plain_blanks(&source) {
            prop_assert_eq!(plain.ast, was.ast);
        }
    }
}
