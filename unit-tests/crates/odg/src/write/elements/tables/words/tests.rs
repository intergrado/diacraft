//! The search in the bytes of a paragraph or a list against the one in the reader's tree of the same bytes.

use proptest::prelude::*;

use super::holds_words;
use crate::read::elements::table::content;

/// What can stand in a paragraph, with and without a character that shows.
const PIECES: [&str; 18] = [
    "",
    " ",
    "\n",
    "x",
    "&#32;",
    "&#xA0;",
    "&#120;",
    "&lt;",
    "\u{a0}",
    "<text:s/>",
    "<text:tab></text:tab>",
    "<text:line-break />",
    "<text:soft-page-break/>",
    "<!-- a > b -->",
    "<![CDATA[ ]]>",
    "<![CDATA[x>]]>",
    "<?note a > b?>",
    "<text:bookmark text:name=\"a > b\"/>",
];

/// What can stand round a piece.
const ROUND: [(&str, &str); 4] = [
    ("<text:span text:style-name='a\">'>", "</text:span>"),
    ("<text:span>", "</text:span>"),
    ("<!---->", ""),
    ("<text:list-item ><text:p>", "</text:p ></text:list-item>"),
];

fn inside() -> impl Strategy<Value = String> {
    let piece = proptest::sample::select(&PIECES[..]).prop_map(str::to_owned);
    let some = proptest::collection::vec(piece, 0..3).prop_map(|pieces| pieces.concat());
    some.prop_recursive(20, 40, 2, |inner| {
        (proptest::sample::select(&ROUND[..]), inner.clone(), inner)
            .prop_map(|((open, close), inside, beside)| format!("{open}{inside}{close}{beside}"))
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_save_finds_words_where_the_read_does(name in proptest::sample::select(&["text:p", "text:h", "text:list"][..]), inside in inside(), is_short in any::<bool>()) {
        let unit = if inside.is_empty() && is_short { format!(" <{name}/>") } else { format!("\n<{name} text:style-name=\"P>1\">{inside}</{name}>") };
        let whole = format!("<r xmlns:text=\"t\">{unit}</r>");
        let tree = diacraft_container::xml::parse(whole.as_bytes()).unwrap();
        let read = tree.elements().next().is_some_and(|el| content::holds_words(el, 0));
        prop_assert_eq!(holds_words(unit.as_bytes()), read, "{}", unit);
    }
}

#[test]
fn a_mark_as_deep_as_the_read_looks_is_found_and_one_deeper_is_not() {
    for (deep, is_found) in [(content::MOST_DEPTH, true), (content::MOST_DEPTH + 1, false)] {
        let unit = format!("<text:p>{}x{}</text:p>", "<text:span>".repeat(deep), "</text:span>".repeat(deep));
        assert_eq!(holds_words(unit.as_bytes()), is_found, "{deep}");
    }
}
