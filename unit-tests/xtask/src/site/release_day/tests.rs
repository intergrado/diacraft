//! Tests of the command that writes the day of a release: the two English pages, the catalogs of the languages, a day that changes and what is refused.

use std::fs;
use std::path::Path;

use super::super::app::tests::Dir;
use super::super::{Mode, parse};
use super::set;

const LANGUAGES: &str =
    "[da]\nsite = \"none\"\n[de]\nsite = \"published\"\n[es]\nsite = \"none\"\n[fr]\nsite = \"published\"\n[pt-br]\nsite = \"published\"\n";

/// A repository whose pages and catalogs say `state` on the home page and hold the element `time` of the day in the changelog.
fn repository(time: &str, words: &str, catalogs: &[(&str, &str, &str)]) -> Dir {
    let root = Dir::new("release-day");
    root.write("i18n/languages.toml", LANGUAGES);
    root.write(
        "site/changelog.html",
        format!(
            "<dl><div><dt>Date</dt><dd>{time}</dd></div></dl>\n<section id=\"release-0-3-1\"><h2>New in 0.3.1</h2>\n<p class=\"release-date\">{time}</p></section>\n\
             <section id=\"release-0-3-0\"><h2>New in 0.3.0</h2>\n<p class=\"release-date\"><time datetime=\"2026-12-26\">26 December 2026</time></p></section>\n"
        ),
    );
    root.write(
        "site/index.html",
        format!("<p>9 December 2026</p>\n<p class=\"release-state\" data-release-version=\"\">0.3.1, released {words}</p>\n"),
    );
    for (code, state, day) in catalogs {
        root.write(
            &format!("i18n/site/{code}/index.tsv"),
            format!("# The home page.\n\tSee it\tX\n\t0.3.1, released {words}\t{state}\n\t9 December 2026\tY\n"),
        );
        root.write(&format!("i18n/site/{code}/changelog.tsv"), format!("\t{words}\t{day}\n\tNotes.\tZ\n"));
    }
    root
}

/// A repository whose day is still open, with its four languages.
fn open() -> Dir {
    let catalogs = [
        ("de", "0.3.1, veröffentlicht am @DATE@", "@DATE@"),
        ("es", "0.3.1, publicada el @DATE@", "@DATE@"),
        ("fr", "0.3.1, publiée le @DATE@", "@DATE@"),
        ("pt-br", "0.3.1, lançada em @DATE@", "@DATE@"),
    ];
    repository("<time datetime=\"@DATE@\">@DATE@</time>", "@DATE@", &catalogs)
}

fn text(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(name)).unwrap()
}

fn put(root: &Dir, day: &str) -> Result<Vec<String>, String> {
    set(root.path(), &root.path().join("site"), day)
}

#[test]
fn one_command_writes_the_day_in_english_and_in_each_language() {
    let root = open();
    let changed = put(&root, "2026-12-27").unwrap();
    assert_eq!(changed.len(), 10, "two pages and two catalogs of each of the four languages: {changed:?}");
    let page = text(root.path(), "site/changelog.html");
    assert_eq!(page.matches("<time datetime=\"2026-12-27\">27 December 2026</time>").count(), 2, "{page}");
    assert!(page.contains("26 December 2026"), "the entry of the release before keeps its day");
    assert!(text(root.path(), "site/index.html").contains(">0.3.1, released 27 December 2026<"));
    for (code, state, day) in [
        ("de", "0.3.1, veröffentlicht am 27. Dezember 2026", "27. Dezember 2026"),
        ("es", "0.3.1, publicada el 27 de diciembre de 2026", "27 de diciembre de 2026"),
        ("fr", "0.3.1, publiée le 27 décembre 2026", "27 décembre 2026"),
        ("pt-br", "0.3.1, lançada em 27 de dezembro de 2026", "27 de dezembro de 2026"),
    ] {
        let home = text(root.path(), &format!("i18n/site/{code}/index.tsv"));
        assert_eq!(home, format!("# The home page.\n\tSee it\tX\n\t0.3.1, released 27 December 2026\t{state}\n\t9 December 2026\tY\n"));
        assert_eq!(text(root.path(), &format!("i18n/site/{code}/changelog.tsv")), format!("\t27 December 2026\t{day}\n\tNotes.\tZ\n"));
    }
    assert_eq!(put(&root, "2026-12-27").unwrap(), Vec::<String>::new(), "the same day again changes nothing");
}

#[test]
fn a_day_that_is_written_changes_to_another_in_every_language() {
    let root = open();
    put(&root, "2026-12-27").unwrap();
    assert_eq!(put(&root, "2027-01-01").unwrap().len(), 10);
    let page = text(root.path(), "site/changelog.html");
    assert_eq!(page.matches("<time datetime=\"2027-01-01\">1 January 2027</time>").count(), 2, "{page}");
    assert!(text(root.path(), "site/index.html").contains(">0.3.1, released 1 January 2027<"));
    for (code, day) in [("de", "1. Januar 2027"), ("es", "1 de enero de 2027"), ("fr", "1er janvier 2027"), ("pt-br", "1º de janeiro de 2027")] {
        assert_eq!(text(root.path(), &format!("i18n/site/{code}/changelog.tsv")), format!("\t1 January 2027\t{day}\n\tNotes.\tZ\n"));
        assert!(text(root.path(), &format!("i18n/site/{code}/index.tsv")).contains(&format!(" {day}\n\t9 December 2026\tY\n")), "{code}");
    }
}

#[test]
fn a_translation_that_does_not_say_the_day_is_refused_and_nothing_is_written() {
    let root = repository(
        "<time datetime=\"2026-12-27\">27 December 2026</time>",
        "27 December 2026",
        &[("de", "0.3.1, veröffentlicht am 27. Dezember 2026", "27. Dezember 2026"), ("fr", "0.3.1, publiée hier", "27 décembre 2026")],
    );
    let before = text(root.path(), "site/changelog.html");
    let why = put(&root, "2026-12-28").unwrap_err();
    assert_eq!(why, "i18n/site/fr/index.tsv: line 3: the translation does not say \"27 décembre 2026\", the day of its English words");
    assert_eq!(text(root.path(), "site/changelog.html"), before);
    assert!(text(root.path(), "i18n/site/de/changelog.tsv").contains("27. Dezember 2026"));
}

#[test]
fn a_language_whose_days_are_not_known_is_refused_and_a_catalog_with_no_day_is_left_alone() {
    let root = repository("<time datetime=\"@DATE@\">@DATE@</time>", "@DATE@", &[("da", "0.3.1, udgivet @DATE@", "@DATE@")]);
    let why = put(&root, "2026-12-27").unwrap_err();
    assert!(why.starts_with("i18n/site/da/changelog.tsv: how `da` writes a day is not known"), "{why}");
    let root = open();
    root.write("i18n/site/da/changelog.tsv", "\tNotes.\tNoter.\n");
    assert_eq!(put(&root, "2026-12-27").unwrap().len(), 10, "the catalog of a language that is not finished has no row of the day");
}

#[test]
fn what_is_no_day_and_pages_that_say_two_days_are_refused() {
    for day in ["27.12.2026", "2026-02-30", "2026-12-7", "", "tomorrow"] {
        assert_eq!(put(&open(), day).unwrap_err(), format!("`{day}` is not a day of the calendar written YYYY-MM-DD"));
    }
    let root = open();
    root.write("site/index.html", "<p class=\"release-state\">0.3.1, released 27 December 2026</p>");
    let why = put(&root, "2026-12-28").unwrap_err();
    assert!(why.contains("0.3.1, released 27 December 2026") && why.contains("@DATE@"), "{why}");
}

#[test]
fn the_option_takes_one_day() {
    assert_eq!(parse(&["--day", "2026-12-27"]), Ok(Mode::Day("2026-12-27".to_owned())));
    assert!(parse(&["--day"]).is_err() && parse(&["--day", "2026-12-27", "--release"]).is_err());
}

#[test]
fn the_pages_and_the_catalogs_of_this_repository_take_a_day() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let root = Dir::new("release-day-here");
    let mut catalogs = 0;
    for name in ["i18n/languages.toml", "site/changelog.html", "site/index.html"] {
        root.write(name, text(here, name));
    }
    for code in ["de", "es", "fr", "pt-br"] {
        for name in ["changelog.tsv", "index.tsv"] {
            let name = format!("i18n/site/{code}/{name}");
            root.write(&name, text(here, &name));
            catalogs += 1;
        }
    }
    let changed = put(&root, "2031-03-09").unwrap();
    assert_eq!(changed.len(), catalogs + 2, "{changed:?}");
    for name in &changed {
        assert!(!text(root.path(), name).contains("@DATE@"), "{name}");
    }
    assert!(text(root.path(), "i18n/site/de/index.tsv").contains("9. März 2031"));
}
