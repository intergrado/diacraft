//! A page of the help in a language: its header and footer take the shared catalog's words and its links go to the language's pages.

use std::collections::BTreeMap;

use super::super::Languages;
use super::fixture::{Site, page};

#[test]
fn a_help_page_of_a_language_takes_the_shared_words_and_its_own_links() {
    let site = Site::translated();
    let languages = Languages::load(site.root.path()).unwrap();
    let english: BTreeMap<String, String> =
        ["index.html", "features.html", "privacy.html", "guides/index.html"].into_iter().map(|name| (name.to_owned(), String::new())).collect();
    let made = page("help/start.html", "Start", "    <p>Features</p>")
        .replace("<html lang=\"en\">", "<html lang=\"de\" dir=\"ltr\" data-generated=\"help\">");
    let said = languages.translate_help_page(&site.settings, &english, &made, "xx/help/start.html").unwrap();
    // The header's words are the shared catalog's, and its links go to the language's page where there is one.
    assert!(said.contains("<a href=\"/xx/features.html\">Xi Features</a>"), "{said}");
    assert!(said.contains("<a href=\"/privacy.html\" hreflang=\"en\">Xi About</a>"), "{said}");
    // The main part is the topic's, which the help's own catalog translated.
    assert!(said.contains("<p>Features</p>"), "{said}");
    // An English page is left as it is.
    assert_eq!(languages.translate_help_page(&site.settings, &english, &made, "help/start.html").unwrap(), made);
}

#[test]
fn a_help_page_of_a_language_links_the_app_in_its_language() {
    let site = Site::translated();
    let languages = Languages::load(site.root.path()).unwrap();
    let english: BTreeMap<String, String> =
        ["index.html", "features.html", "privacy.html", "guides/index.html"].into_iter().map(|name| (name.to_owned(), String::new())).collect();
    let made =
        page("help/start.html", "Start", r#"    <p><a data-app="" href="" class="btn" aria-label="Open">Open DiaCraft in your browser</a></p>"#)
            .replace("<html lang=\"en\">", "<html lang=\"de\" dir=\"ltr\" data-generated=\"help\">");
    let translated = languages.translate_help_page(&site.settings, &english, &made, "xx/help/start.html").unwrap();
    let finished = crate::site::settings::finish_page(&translated, &site.settings, "xx/help/start.html").unwrap();
    assert!(
        finished.contains(
            r#"<a data-app="" href="https://app.example.invalid/?lang=xx" class="btn" aria-label="Open">Open DiaCraft in your browser</a>"#
        ),
        "{finished}"
    );
    let english = crate::site::settings::finish_page(&made, &site.settings, "help/start.html").unwrap();
    assert!(
        english.contains(r#"<a data-app="" href="https://app.example.invalid/" class="btn" aria-label="Open">Open DiaCraft in your browser</a>"#),
        "{english}"
    );
}
