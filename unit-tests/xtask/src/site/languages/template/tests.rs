//! The words of a piece of a page with its inline markup as numbered placeholders, and the way back.

use super::Template;

const SOURCE: &str = "<p>Run <code>x y</code> and   <em>open <a href=\"/a\">it</a></em><br/>\n  {now} &amp; then</p>";

fn template() -> Template {
    let document = roxmltree::Document::parse(SOURCE).unwrap();
    let run: Vec<_> = document.root_element().children().collect();
    Template::of(&run)
}

fn fill(translation: &str) -> Result<String, String> {
    template().fill(translation, |range| SOURCE[range].to_owned())
}

#[test]
fn inline_markup_becomes_numbered_placeholders_and_spaces_collapse() {
    assert_eq!(template().text(), "Run {code1} and {em1}open {a1}it{/a1}{/em1}{br1} {{now}} & then");
}

#[test]
fn the_translation_gets_the_pages_markup_back_and_its_text_is_escaped() {
    let filled = fill("{em1}{a1}Es{/a1} <auf>{/em1}{br1}: {code1} & {{jetzt}}").unwrap();
    assert_eq!(filled, "<em><a href=\"/a\">Es</a> &lt;auf&gt;</em><br/>: <code>x y</code> &amp; {jetzt}");
}

#[test]
fn a_translation_that_does_not_hold_each_placeholder_once_and_nested_is_refused() {
    for (translation, words) in [
        ("{em1}{a1}x{/a1}{/em1}{br1}", "{code1}"),
        ("{code1}{code1}{em1}{a1}x{/a1}{/em1}{br1}", "{code1}"),
        ("{code1}{em1}{a1}x{/em1}{/a1}{br1}", "{/em1}"),
        ("{code1}{/em1}{em1}{a1}x{/a1}{br1}", "{/em1}"),
        ("{code1}{em1}{a1}x{/a1}{br1}", "{/em1}"),
        ("{code1}{em1}{a1}x{/a1}{/em1}{br1}{b9}", "{b9}"),
        ("{code1}{em1}{a1}x{/a1}{/em1}{br1} {", "{"),
    ] {
        let error = fill(translation).unwrap_err();
        assert!(error.contains(words), "{translation}: {error}");
    }
}
