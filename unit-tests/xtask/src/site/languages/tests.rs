//! The website in its published languages: which pages are made, what they say to a reader and to a search engine, and what the check refuses.

mod fixture;
mod help_pages;
mod refusals;
mod seen;

use std::fs;

use fixture::{Site, page};

use super::super::settings::{self, DateSource};

/// Every file of a folder, as `name -> bytes`.
fn files(root: &std::path::Path) -> std::collections::BTreeMap<String, Vec<u8>> {
    let mut out = std::collections::BTreeMap::new();
    let mut folders = vec![root.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(&folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
            } else {
                out.insert(path.strip_prefix(root).unwrap().to_string_lossy().into_owned(), fs::read(&path).unwrap());
            }
        }
    }
    out
}

fn copy(from: &std::path::Path, to: &std::path::Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            copy(&entry.path(), &to.join(entry.file_name()));
        } else {
            fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

#[test]
fn the_repositorys_site_is_written_byte_for_byte_as_it_is() {
    let real = xtask::root();
    let temp = super::super::app::tests::Dir::new("as-is");
    let root = temp.path();
    for folder in ["site", "i18n", "docs", "help"] {
        copy(&real.join(folder), &root.join(folder));
    }
    for file in ["Cargo.toml", "LICENSE-MIT", "LICENSE-APACHE"] {
        fs::copy(real.join(file), root.join(file)).unwrap();
    }
    let mut configured = settings::load(&root.join("site"), &super::super::workspace_version(root).unwrap()).unwrap();
    configured.licences = super::super::workspace_licences(root).unwrap();
    configured.comparison = Some(std::sync::Arc::new(super::super::compare::load(root).unwrap()));
    let languages = super::Languages::load(root).unwrap();
    assert!(!languages.is_empty(), "the pages of the published languages are written too");
    configured.languages = Some(std::sync::Arc::new(languages));
    let before = files(&root.join("site"));
    settings::apply_with(&root.join("site"), &configured, true, &DateSource::Keep).unwrap();
    let after = files(&root.join("site"));
    assert_eq!(before.keys().collect::<Vec<_>>(), after.keys().collect::<Vec<_>>());
    for (name, bytes) in &before {
        assert_eq!(after.get(name), Some(bytes), "{name}");
    }
}

#[test]
fn a_page_with_a_catalog_is_made_in_the_language_folder_and_no_other_page_is() {
    let site = Site::translated();
    site.write();
    for name in ["xx/index.html", "xx/features.html", "xx/changelog.html", "yz-latn/index.html"] {
        assert!(site.has(name), "{name}");
    }
    for name in ["xx/privacy.html", "xx/404.html", "yz-latn/features.html", "xx/guides/index.html", "qq/index.html"] {
        assert!(!site.has(name), "{name}");
    }
}

#[test]
fn the_words_of_a_page_are_the_catalogs_and_its_markup_stays() {
    let site = Site::translated();
    site.write();
    let home = site.page("xx/index.html");
    assert!(home.contains("<html lang=\"xx\" dir=\"ltr\" data-translated=\"\">"), "{home}");
    assert!(home.contains("<title>Xi Draw · DiaCraft</title>"), "{home}");
    let text = fixture::description("Xi");
    assert!(home.contains(&format!("<meta name=\"description\" content=\"{text}\" />")), "{home}");
    assert!(home.contains(&format!("<meta property=\"og:description\" content=\"{text}\" />")), "{home}");
    assert!(home.contains("<meta property=\"og:title\" content=\"Xi Draw · DiaCraft\" />"), "{home}");
    assert!(home.contains("alt=\"Xi A drawing of a box\""), "{home}");
    assert!(home.contains("Xi Run <code>tool convert</code> to make a copy."), "{home}");
    assert!(home.contains("<p translate=\"no\">Never translated text.</p>"), "{home}");
    assert!(home.contains("<a href=\"/xx/features.html\">Xi Features</a>"), "{home}");
    assert!(home.contains("aria-label=\"Xi Main navigation\""), "{home}");
    // The trademark line is a legal text: it stays English, and says so.
    assert!(home.contains(&format!("<p class=\"legal\" lang=\"en\">{}</p>", xtask::release::brands::TRADEMARK)), "{home}");
    // The English pages are left in English.
    assert!(site.page("index.html").contains("<title>Draw · DiaCraft</title>"));
    assert!(site.page("index.html").contains("<html lang=\"en\">"));
}

#[test]
fn a_translation_may_put_the_inline_markup_in_another_order() {
    let mut site = Site::translated();
    let reordered =
        fixture::home_catalog("Xi").replace("Xi Open {em1}many{/em1} drawings & {a1}save them{/a1}", "{a1}Xi save{/a1}: Xi open {em1}many{/em1}");
    site.catalog("xx", "index", reordered);
    site.load();
    site.write();
    let home = site.page("xx/index.html");
    assert!(home.contains("<h1><a href=\"/xx/features.html#save\">Xi save</a>: Xi open <em>many</em></h1>"), "{home}");
}

#[test]
fn a_piece_with_no_row_shows_english_and_the_page_says_it_is_behind_and_the_tool_names_it() {
    let mut site = Site::translated();
    let less =
        fixture::home_catalog("Xi").lines().filter(|line| !line.starts_with("\tAbout this\t")).map(|line| format!("{line}\n")).collect::<String>();
    site.catalog("xx", "index", less);
    site.load();
    let report = site.write();
    let home = site.page("xx/index.html");
    assert!(home.contains(">About this</a>"), "{home}");
    assert!(
        home.contains("<p class=\"translation-behind\" data-generated=\"i18n\">Xi The English page has changed since this translation.</p>"),
        "{home}"
    );
    let lines = report.lines();
    assert!(lines.iter().any(|line| line.contains("xx/index.html") && line.contains("1") && line.contains("About this")), "{lines:?}");
    // Only the page that is behind says so.
    assert!(!site.page("xx/features.html").contains("translation-behind"));
    assert!(!site.page("yz-latn/index.html").contains("translation-behind"));
    // It is no error: the check of the folder passes.
    site.current().unwrap();
}

#[test]
fn a_changed_english_sentence_is_named_after_the_pages_are_written_again() {
    let mut site = Site::translated();
    site.write();
    let changed = page("features.html", "Features", "    <h1 id=\"save\">Features</h1>\n    <p>The features of the tool, anew.</p>");
    site.root.write("site/features.html", &changed);
    site.load();
    let report = site.write();
    let lines = report.lines();
    assert!(lines.iter().any(|line| line.contains("xx/features.html") && line.contains("anew")), "{lines:?}");
    assert!(site.page("xx/features.html").contains("<p>The features of the tool, anew.</p>"));
}

#[test]
fn a_second_write_changes_nothing_and_the_pages_pass_the_check() {
    let site = Site::translated();
    site.write();
    let first = files(&site.root.path().join("site"));
    site.write();
    assert_eq!(first, files(&site.root.path().join("site")));
    site.current().unwrap();
    site.inspect().unwrap();
}

#[test]
fn a_page_that_is_not_made_any_more_is_named() {
    let mut site = Site::translated();
    site.write();
    fs::remove_file(site.root.path().join("i18n/site/xx/features.tsv")).unwrap();
    site.load();
    let error = site.current().unwrap_err();
    assert!(error.contains("xx/features.html") && error.contains("delete"), "{error}");
}
