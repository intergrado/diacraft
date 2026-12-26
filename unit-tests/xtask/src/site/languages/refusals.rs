//! What the list of languages, a catalog or a translated page may not be: each refusal is said in words that name the file and the fix.

use super::fixture::{self, Site};

use super::super::Languages;

fn load_error(site: &Site) -> String {
    Languages::load(site.root.path()).map(|_| ()).unwrap_err()
}

#[test]
fn a_published_language_needs_its_home_page() {
    let site = Site::new();
    site.catalog("xx", "common", fixture::common_catalog("Xi"));
    let error = load_error(&site);
    assert!(error.contains("xx") && error.contains("index.tsv"), "{error}");
}

#[test]
fn a_published_language_needs_the_words_the_tool_writes() {
    let mut site = Site::translated();
    site.catalog("xx", "common", fixture::rows(&[("Features", "Xi Features")]));
    site.load();
    let error = site.try_write().unwrap_err();
    assert!(error.contains("common.tsv") && error.contains("corrections welcome"), "{error}");
}

#[test]
fn a_catalog_that_names_no_page_is_refused() {
    let site = Site::translated();
    site.catalog("xx", "featurs", fixture::rows(&[("Features", "Xi Features")]));
    let error = load_error(&site);
    assert!(error.contains("featurs.tsv") && error.contains("no page"), "{error}");
}

#[test]
fn a_published_language_needs_a_locale_and_reads_from_the_left() {
    let site = Site::new();
    site.catalog("xx", "index", fixture::home_catalog("Xi"));
    site.root.write("i18n/languages.toml", "[xx]\nname = \"Xish\"\nscripts = [\"Latn\"]\nrtl = false\napp = \"none\"\nsite = \"published\"\n");
    assert!(load_error(&site).contains("og_locale"));
    site.root.write(
        "i18n/languages.toml",
        "[xx]\nname = \"Xish\"\nscripts = [\"Latn\"]\nrtl = true\napp = \"none\"\nsite = \"published\"\nog_locale = \"xx_XX\"\n",
    );
    assert!(load_error(&site).contains("right to left"));
}

#[test]
fn a_site_value_that_is_neither_published_nor_none_is_refused() {
    let site = Site::new();
    site.root.write("i18n/languages.toml", "[xx]\nname = \"Xish\"\nscripts = [\"Latn\"]\nrtl = false\napp = \"none\"\nsite = \"yes\"\n");
    let error = load_error(&site);
    assert!(error.contains("yes") && error.contains("published"), "{error}");
}

#[test]
fn a_row_the_catalog_rules_leave_out_is_refused_with_its_file_and_line() {
    let site = Site::translated();
    let broken = fixture::home_catalog("Xi").replace("Xi Run {code1} to make a copy.", "Xi Run it to make a copy.");
    site.catalog("xx", "index", broken);
    let error = load_error(&site);
    assert!(error.contains("i18n/site/xx/index.tsv") && error.contains("line 4") && error.contains("placeholders differ"), "{error}");
}

#[test]
fn a_translation_whose_markup_does_not_nest_is_refused_and_named() {
    let mut site = Site::translated();
    let crossed =
        fixture::home_catalog("Xi").replace("Xi Open {em1}many{/em1} drawings & {a1}save them{/a1}", "Xi {em1}open {a1}many{/em1} drawings{/a1}");
    site.catalog("xx", "index", crossed);
    site.load();
    let error = site.try_write().unwrap_err();
    assert!(error.contains("xx/index.html") && error.contains("{/em1}") && error.contains("Open {em1}many{/em1}"), "{error}");
}

#[test]
fn a_translated_title_or_description_of_a_length_no_result_shows_whole_is_refused() {
    let mut site = Site::translated();
    let long = fixture::home_catalog("Xi").replace("Xi Draw · DiaCraft", &format!("Xi {}", "t".repeat(60)));
    site.catalog("xx", "index", long);
    site.load();
    let error = site.try_write().unwrap_err();
    assert!(error.contains("title") && error.contains("63"), "{error}");
    let short = fixture::home_catalog("Xi").replace(&fixture::description("Xi"), "Xi too short");
    site.catalog("xx", "index", short);
    site.load();
    let error = site.try_write().unwrap_err();
    assert!(error.contains("description") && error.contains("12"), "{error}");
}
