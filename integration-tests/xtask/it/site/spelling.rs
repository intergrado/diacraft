//! American spelling on the website's pages: which words of a page are held to it, and the pages of the repository.

use std::collections::BTreeSet;

use xtask::pages::docs_check::style::spelling::page::british;
use xtask::pages::docs_check::style::spelling::{describe, names};

/// A page with this head and body, whose body starts in line 4.
fn page(head: &str, body: &str) -> String {
    format!("<!DOCTYPE html>\n<html lang=\"en\">\n<head><title>A page</title>{head}</head>\n<body>{body}</body></html>")
}

/// The British words of the page, each as `line: word`.
fn found(source: &str) -> Vec<String> {
    let names = BTreeSet::from(["Field and Fibre Crops".to_owned()]);
    british(source, &names).unwrap().iter().map(|b| format!("{}: {}", b.line, b.word)).collect()
}

#[test]
fn a_page_with_a_british_word_is_refused_with_its_line_and_the_word_to_write() {
    let source = page("", "<p>Text.</p>\n<p>Choose a <strong>colour</strong>\nin the centre.</p>");
    assert_eq!(found(&source), ["5: colour", "6: centre"]);
    let first = british(&source, &BTreeSet::new()).unwrap().remove(0);
    assert_eq!(describe("features.html", &first), "features.html:5: \"colour\" is British spelling: write \"color\"");
}

#[test]
fn what_a_reader_hears_and_what_a_search_result_shows_is_held_to_it() {
    let head = "<meta name=\"description\" content=\"Labelled shapes.\" /><meta property=\"og:title\" content=\"Colours\" />";
    let body = "<img src=\"/a.png\" alt=\"A grey box\" /><a href=\"/\" aria-label=\"Favourites\" title=\"Centred\">x</a>";
    assert_eq!(found(&page(head, body)), ["3: Labelled", "3: Colours", "4: grey", "4: Favourites", "4: Centred"]);
}

#[test]
fn code_other_attributes_ids_addresses_names_and_quoted_words_pass() {
    for body in [
        "<p><code>colour</code> <kbd>grey</kbd></p><pre>colour</pre>",
        "<section class=\"grey\" id=\"fill-colour\" aria-labelledby=\"t\"><p id=\"t\">Row id fill-colour</p></section>",
        "<a href=\"/colour.html\">example.com/points-customise/</a>",
        "<li>Flowers, Field and Fibre Crops, Vegetables</li>",
        "<blockquote>The colour is wrong.</blockquote><q>grey</q>",
        "<p translate=\"no\">Colour</p>",
        "<!-- a colour -->",
        "<p>Otherwise, exercise care: raise a precise promise. The analyses are metric.</p>",
    ] {
        assert_eq!(found(&page("", body)), Vec::<String>::new(), "{body}");
    }
    assert_eq!(found(&page("", "<p id=\"colour\">The colour</p>")), ["4: colour"], "an id of one word is a word too");
}

#[test]
fn a_page_that_help_makes_and_a_page_of_another_language_are_not_read() {
    let british_words = page("", "<p>Colour</p>");
    let made = british_words.replace("<head>", "<head data-generated=\"help\">");
    assert!(found(&made).is_empty() && !found(&british_words).is_empty());
    assert!(found(&british_words.replace("lang=\"en\"", "lang=\"pt-BR\"")).is_empty());
}

/// The pages of the repository that people write by hand.
#[test]
fn the_pages_of_the_website_are_in_american_spelling() {
    let folder = xtask::root().join("site");
    let names = names(&xtask::root()).unwrap();
    let mut pages = 0;
    let mut refused = Vec::new();
    for entry in std::fs::read_dir(&folder).unwrap() {
        let name = entry.unwrap().file_name().into_string().unwrap();
        if name.ends_with(".html") {
            pages += 1;
            let source = std::fs::read_to_string(folder.join(&name)).unwrap();
            refused.extend(british(&source, &names).unwrap().iter().map(|b| describe(&name, b)));
        }
    }
    assert!(pages > 8, "{pages}");
    assert!(refused.is_empty(), "{}", refused.join("\n"));
}
