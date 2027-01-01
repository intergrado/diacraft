//! What a reader and a search engine see of the languages: the alternates, the switcher, the lines the tool writes, the links, the sitemap and the older changelog.

use super::fixture::{self, Site, page};

use super::super::super::html;
use super::super::super::links::Origins;

fn alternate(hreflang: &str, href: &str) -> String {
    format!("<link rel=\"alternate\" hreflang=\"{hreflang}\" href=\"{href}\" data-generated=\"i18n\" />")
}

#[test]
fn every_version_of_a_page_names_itself_and_the_others_and_english_as_the_default() {
    let site = Site::translated();
    site.write();
    let domain = fixture::DOMAIN;
    let all = [
        alternate("en", &format!("{domain}/")),
        alternate("xx", &format!("{domain}/xx/")),
        alternate("yz-Latn", &format!("{domain}/yz-latn/")),
        alternate("x-default", &format!("{domain}/")),
    ];
    for name in ["index.html", "xx/index.html", "yz-latn/index.html"] {
        let text = site.page(name);
        for link in &all {
            assert!(text.contains(link.as_str()), "{name}: {link}");
        }
    }
    let features = site.page("features.html");
    assert!(features.contains(&alternate("xx", &format!("{domain}/xx/features"))), "{features}");
    assert!(!features.contains("hreflang=\"yz-Latn\" href=\"https://example.invalid/yz-latn/features\""), "{features}");
    // A page with no translation has no alternate at all.
    assert!(!site.page("privacy.html").contains("rel=\"alternate\""));
    assert!(!site.page("404.html").contains("rel=\"alternate\""));
}

#[test]
fn a_page_of_a_language_is_its_own_canonical_address_and_names_its_locale() {
    let site = Site::translated();
    site.write();
    let home = site.page("xx/index.html");
    assert!(home.contains("<link rel=\"canonical\" href=\"https://example.invalid/xx/\" />"), "{home}");
    assert!(home.contains("<meta property=\"og:url\" content=\"https://example.invalid/xx/\" />"), "{home}");
    assert!(home.contains("<meta property=\"og:locale\" content=\"xx_XX\" data-generated=\"i18n\" />"), "{home}");
    for other in ["en_US", "yz_YZ"] {
        assert!(home.contains(&format!("<meta property=\"og:locale:alternate\" content=\"{other}\" data-generated=\"i18n\" />")), "{home}");
    }
    assert!(site.page("index.html").contains("<meta property=\"og:locale\" content=\"en_US\" data-generated=\"i18n\" />"));
    assert!(!home.contains("noindex"));
    // The cards of the social sites say what the translated page says.
    assert!(home.contains("<meta name=\"twitter:title\" content=\"Xi Draw · DiaCraft\" />"), "{home}");
    // The structured data is of the language: the Features page is a page, and names it.
    let features = site.page("xx/features.html");
    assert!(features.contains("\"inLanguage\": \"xx\"") && !features.contains("\"inLanguage\": \"en\""), "{features}");
    assert!(features.contains("\"url\": \"https://example.invalid/xx/features\""), "{features}");
    // The home page of a language is the site's home in that language, and no plain page.
    assert!(home.contains("\"@type\": \"SoftwareApplication\""), "{home}");
}

#[test]
fn the_footer_of_every_page_has_the_switcher_with_the_pages_own_language_marked() {
    let site = Site::translated();
    site.write();
    let features = site.page("xx/features.html");
    let switcher = "<nav class=\"languages\" aria-label=\"Xi Languages\" data-generated=\"i18n\"><a href=\"/features.html\" hreflang=\"en\" lang=\"en\">English</a> <a href=\"/xx/features.html\" hreflang=\"xx\" lang=\"xx\" aria-current=\"page\">Xish</a> <a href=\"/yz-latn/\" hreflang=\"yz-Latn\" lang=\"yz-Latn\">Yish</a></nav>";
    assert!(features.contains(switcher), "{features}");
    let about = site.page("privacy.html");
    let switcher = "<nav class=\"languages\" aria-label=\"Languages\" data-generated=\"i18n\"><a href=\"/privacy.html\" hreflang=\"en\" lang=\"en\" aria-current=\"page\">English</a> <a href=\"/xx/\" hreflang=\"xx\" lang=\"xx\">Xish</a> <a href=\"/yz-latn/\" hreflang=\"yz-Latn\" lang=\"yz-Latn\">Yish</a></nav>";
    assert!(about.contains(switcher), "{about}");
    // The switcher stands above the trademark line.
    assert!(about.find("class=\"languages\"").unwrap() < about.find("class=\"legal\"").unwrap());
    // Help pages get the switcher too: they are English-only until the help is translated.
    assert!(site.page("guides/index.html").contains("class=\"languages\""));
}

#[test]
fn only_a_translated_page_says_it_was_translated_with_ai_and_links_the_guide() {
    let site = Site::translated();
    site.write();
    let line = "<p class=\"translated-by\" data-generated=\"i18n\"><a href=\"https://github.com/owner/drawing/blob/HEAD/docs/translating.md\">Xi Translated with AI; corrections welcome</a></p>";
    assert!(site.page("xx/index.html").contains(line), "{}", site.page("xx/index.html"));
    assert!(!site.page("index.html").contains("translated-by"));
    assert!(!site.page("privacy.html").contains("translated-by"));
}

#[test]
fn a_link_goes_to_the_languages_page_where_there_is_one_and_says_english_where_there_is_none() {
    let site = Site::translated();
    site.write();
    let home = site.page("xx/index.html");
    assert!(home.contains("<a href=\"/xx/features.html#save\">"), "{home}");
    assert!(home.contains("<a href=\"/privacy.html\" hreflang=\"en\">Xi About this</a>"), "{home}");
    assert!(home.contains("<a href=\"/guides/\" hreflang=\"en\">Xi The guides</a>"), "{home}");
    assert!(home.contains("<a href=\"#main\">Xi Top</a>"), "{home}");
    assert!(home.contains("<a href=\"https://github.com/owner/drawing\">Xi Source</a>"), "{home}");
    // The same page in the other language has only its home.
    let other = site.page("yz-latn/index.html");
    assert!(other.contains("<a href=\"/features.html#save\" hreflang=\"en\">"), "{other}");
    // The link to the app names the language.
    assert!(home.contains("<a data-app=\"\" href=\"https://app.example.invalid/?lang=xx\">"), "{home}");
    assert!(site.page("index.html").contains("<a data-app=\"\" href=\"https://app.example.invalid/\">"));
}

#[test]
fn the_sitemap_lists_each_page_of_a_language_with_its_alternates() {
    let site = Site::translated();
    site.write();
    let sitemap = site.page("sitemap.xml");
    assert!(sitemap.contains("xmlns:xhtml=\"http://www.w3.org/1999/xhtml\""), "{sitemap}");
    for address in ["https://example.invalid/xx/", "https://example.invalid/xx/features", "https://example.invalid/yz-latn/"] {
        assert!(sitemap.contains(&format!("<loc>{address}</loc>")), "{address}: {sitemap}");
    }
    assert!(sitemap.contains("<xhtml:link rel=\"alternate\" hreflang=\"x-default\" href=\"https://example.invalid/features\"/>"), "{sitemap}");
    assert!(sitemap.contains("<xhtml:link rel=\"alternate\" hreflang=\"yz-Latn\" href=\"https://example.invalid/yz-latn/\"/>"), "{sitemap}");
    // A page with no translation is listed as before.
    assert!(sitemap.contains("  <url><loc>https://example.invalid/privacy</loc></url>\n"), "{sitemap}");
    assert!(!sitemap.contains("404"), "{sitemap}");
}

#[test]
fn an_alternate_is_a_link_and_no_part_of_the_pages_weight() {
    let site = Site::translated();
    site.write();
    let mut file = super::super::super::File::default();
    let origins = Origins::new(fixture::DOMAIN, "https://app.example.invalid");
    html::parse("index.html", &site.page("index.html"), &origins, &mut file).unwrap();
    assert!(file.links.iter().any(|link| link.ends_with("/xx/")), "{:?}", file.links);
    assert!(!file.assets.iter().any(|asset| asset.contains("/xx/") || asset.ends_with(".invalid/")), "{:?}", file.assets);
}

#[test]
fn an_older_changelog_section_with_no_translation_stays_english_and_says_so() {
    let site = Site::translated();
    let report = site.write();
    let changelog = site.page("xx/changelog.html");
    assert!(changelog.contains("<section id=\"release-2\">"), "{changelog}");
    assert!(changelog.contains("<section lang=\"en\" id=\"release-1\">"), "{changelog}");
    assert!(
        changelog.contains("<p class=\"kept-english\" data-generated=\"i18n\" lang=\"xx\">Xi Older versions are listed in English.</p>"),
        "{changelog}"
    );
    assert!(changelog.find("kept-english").unwrap() < changelog.find("release-1").unwrap());
    assert!(changelog.contains("<p>The first release.</p>"), "{changelog}");
    // The older section is not named as missing, and the page is not behind.
    assert!(!report.lines().iter().any(|line| line.contains("changelog")), "{:?}", report.lines());
    assert!(!changelog.contains("translation-behind"), "{changelog}");
}

#[test]
fn a_heading_that_an_older_section_shares_leaves_it_english_until_all_of_it_has_words() {
    let mut site = Site::translated();
    let shared = fixture::changelog()
        .replace("<h2>New in 2</h2>", "<h2>New in 2</h2>\n        <h3>The window</h3>")
        .replace("<h2>New in 1</h2>", "<h2>New in 1</h2>\n        <h3>The window</h3>");
    site.root.write("site/changelog.html", &shared);
    site.catalog("xx", "common", format!("{}\tThe window\tXi The window\n", fixture::common_catalog("Xi")));
    site.load();
    let report = site.write();
    let changelog = site.page("xx/changelog.html");
    assert!(changelog.contains("<h3>Xi The window</h3>"), "the current section is translated: {changelog}");
    let older = "<section lang=\"en\" id=\"release-1\">\n        <h2>New in 1</h2>\n        <h3>The window</h3>\n        <p>The first release.</p>";
    assert!(changelog.contains(older), "the older section keeps its English heading too: {changelog}");
    assert!(changelog.find("kept-english").is_some_and(|at| at < changelog.find("release-1").unwrap()), "{changelog}");
    assert!(!changelog.contains("translation-behind"), "{changelog}");
    assert!(!report.lines().iter().any(|line| line.contains("changelog")), "{:?}", report.lines());
    // A section of which every piece has a word is translated, and says nothing of English.
    let whole = ["New in 2", "The second release.", "New in 1", "The first release."];
    site.catalog("xx", "changelog", fixture::page_catalog("Xi", "Changelog", &whole));
    site.load();
    site.write();
    let changelog = site.page("xx/changelog.html");
    assert!(changelog.contains("<section id=\"release-1\">\n        <h2>Xi New in 1</h2>\n        <h3>Xi The window</h3>"), "{changelog}");
    assert!(!changelog.contains("kept-english"), "{changelog}");
}

#[test]
fn a_release_needs_the_features_page_and_the_current_changelog_section() {
    let mut site = Site::translated();
    // `yz-latn` has neither, so a release is refused and names both.
    let error = site.write().release().unwrap_err();
    assert!(error.contains("yz-latn") && error.contains("features.html") && error.contains("changelog.html"), "{error}");
    assert!(!error.contains("xx:"), "{error}");
    // Give it both, then remove one segment of the current section.
    site.catalog("yz-latn", "features", fixture::page_catalog("Yi", "Features", &["The features of the tool."]));
    site.catalog("yz-latn", "changelog", fixture::page_catalog("Yi", "Changelog", &["New in 2", "The second release."]));
    site.load();
    site.write().release().unwrap();
    site.catalog("yz-latn", "changelog", fixture::page_catalog("Yi", "Changelog", &["New in 2"]));
    site.load();
    let error = site.write().release().unwrap_err();
    assert!(error.contains("yz-latn") && error.contains("changelog.html") && error.contains("second release"), "{error}");
}

#[test]
fn a_page_of_a_language_is_checked_as_every_page_is() {
    let site = Site::translated();
    site.write();
    site.inspect().unwrap();
    // A link of a translated page that goes nowhere is found by the site's own check.
    let broken = site.page("xx/index.html").replace("/xx/features.html#save", "/xx/features.html#gone");
    site.root.write("site/xx/index.html", broken);
    assert!(site.inspect().unwrap_err().contains("gone"));
}

#[test]
fn a_page_made_from_a_help_topic_is_not_split_and_counts_as_the_languages_page() {
    let mut site = Site::translated();
    // The help generator's page of a language: it is linked to, and it is neither made nor reported by the site tool.
    let made =
        page("xx/guides/index.html", "Guides", "    <h1>Xi Guides</h1>").replace("<html lang=\"en\">", "<html lang=\"xx\" data-generated=\"help\">");
    site.root.write("site/xx/guides/index.html", made);
    site.load();
    let report = site.write();
    let home = site.page("xx/index.html");
    assert!(home.contains("<a href=\"/xx/guides/\">Xi The guides</a>"), "{home}");
    assert!(!report.lines().iter().any(|line| line.contains("guides")), "{:?}", report.lines());
    // A catalog for a help page is no page's catalog.
    site.catalog("xx", "guides/index", fixture::rows(&[("Guides · DiaCraft", "Xi Guides · DiaCraft")]));
    assert!(super::super::Languages::load(site.root.path()).unwrap_err().contains("guides/index"));
}
