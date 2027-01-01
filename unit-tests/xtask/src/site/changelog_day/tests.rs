//! Tests of the changelog page's release check: the newest entry's version and day.

use super::super::app::tests::{Dir, PAGE, repo};
use super::super::settings::DOWNLOADS;
use super::check;

const VERSION: &str = "0.3.0";
const DAY: &str = r#"<time datetime="2026-12-24">24 December 2026</time>"#;

/// A page with a title block and a newest entry for `version`, with the dates given, and an older entry after it.
fn page(version: &str, title_date: &str, entry_date: &str) -> String {
    format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head><title>Changelog · DiaCraft</title></head>
<body>
<dl class="spec">
  <div><dt>Release</dt><dd><b>{version}</b></dd></div>
  <div><dt>Date</dt><dd>{title_date}</dd></div>
</dl>
<article class="prose">
  <section id="release-{anchor}">
    <h2>New in {version}</h2>
    <p class="release-date">{entry_date}</p>
    <p>Notes.</p>
  </section>
  <section id="release-0-2-8">
    <h2>New in 0.2.8</h2>
    <p class="release-date"><time datetime="2026-12-18">18 December 2026</time></p>
  </section>
</article>
</body>
</html>
"#,
        anchor = version.replace('.', "-"),
    )
}

/// The error of the check on a page with `contents`.
fn refused(contents: &str) -> String {
    let site = Dir::new("changelog-day");
    site.write("changelog.html", contents);
    check(site.path(), VERSION).unwrap_err()
}

/// A `site.json` that the release check accepts.
fn release_site_json() -> String {
    let assets: Vec<String> = DOWNLOADS.iter().map(|id| format!(r#""{id}":"diacraft-{{version}}-a.zip""#)).collect();
    format!(r#"{{"domain":"https://pages.example","app_url":"https://app.example","repository":"owner/drawing","assets":{{{}}}}}"#, assets.join(","))
}

/// The repository's own test page, with a changelog entry dated `entry`.
fn fixture_page(entry: &str) -> String {
    PAGE.replace(
        "</main>",
        &format!(
            r#"<article class="prose">
  <section id="release-0-2-0">
    <h2>New in 0.2.0</h2>
    <p class="release-date">{entry}</p>
    <p>Notes.</p>
  </section>
</article></main>"#
        ),
    )
}

#[test]
fn an_entry_that_says_unreleased_is_refused() {
    for contents in [page(VERSION, "Unreleased", DAY), page(VERSION, DAY, "Unreleased")] {
        let error = refused(&contents);
        assert!(error.contains("site/changelog.html"), "{error}");
        assert!(error.contains(VERSION), "{error}");
        assert!(error.contains("\"Unreleased\""), "{error}");
        assert!(error.contains("not a day"), "{error}");
    }
}

#[test]
fn an_entry_that_says_in_preparation_is_refused() {
    let preparation = r#"<time datetime="2026-12-22">In preparation</time>"#;
    let error = refused(&page(VERSION, DAY, preparation));
    assert!(error.contains("site/changelog.html"), "{error}");
    assert!(error.contains(VERSION), "{error}");
    assert!(error.contains("\"In preparation\""), "{error}");
    assert!(error.contains("not a day"), "{error}");
}

#[test]
fn an_entry_of_another_version_is_refused() {
    let error = refused(&page("0.2.8", DAY, DAY));
    assert!(error.contains("site/changelog.html"), "{error}");
    assert!(error.contains(VERSION), "{error}");
    assert!(error.contains("\"0.2.8\""), "{error}");
    assert!(error.contains("not 0.3.0"), "{error}");
}

#[test]
fn a_page_with_no_entry_is_refused() {
    let page = "<!DOCTYPE html><html lang=\"en\"><head><title>Changelog</title></head><body><h1>Changelog</h1></body></html>";
    let error = refused(page);
    assert!(error.contains("site/changelog.html"), "{error}");
    assert!(error.contains(VERSION), "{error}");
    assert!(error.contains("no release entry"), "{error}");
}

#[test]
fn an_entry_with_no_day_is_refused() {
    let error = refused(&page(VERSION, DAY, ""));
    assert!(error.contains("site/changelog.html"), "{error}");
    assert!(error.contains(VERSION), "{error}");
    assert!(error.contains("has no day"), "{error}");
}

#[test]
fn a_page_with_the_version_and_a_day_passes() {
    let site = Dir::new("changelog-day-ok");
    site.write("changelog.html", page(VERSION, DAY, DAY));
    check(site.path(), VERSION).unwrap();
}

#[test]
fn the_repositorys_own_page_passes_without_release() {
    let site = xtask::root().join("site");
    super::super::run_with(&site, &[], None).unwrap();
}

#[test]
fn the_release_command_refuses_a_changelog_with_no_day_while_the_plain_check_accepts_it() {
    let root = repo();
    root.write("site/site.json", release_site_json());
    root.write("site/changelog.html", fixture_page("Unreleased"));
    let site = root.path().join("site");
    super::super::run_with(&site, &["--write"], None).unwrap();
    super::super::run_with(&site, &[], None).unwrap();
    let error = super::super::run_with(&site, &["--release"], None).unwrap_err();
    assert!(error.contains("site/changelog.html"), "{error}");
    assert!(error.contains("0.2.0"), "{error}");
    assert!(error.contains("\"Unreleased\""), "{error}");
}
