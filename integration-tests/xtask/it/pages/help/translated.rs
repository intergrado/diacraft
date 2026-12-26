//! The translations of the help: what is refused, what a changed English paragraph and a new topic are told, the work sheets and the catalogs written from
//! them, and the pages of a published language.

use std::fs;

use xtask::code::i18n::pages::select::Selection;
use xtask::code::i18n::pages::{SitePage, fill, gate, report, sheet};
use xtask::pages::help::site::build;
use xtask::pages::help::translated;
use xtask::pages::help::whatsnew;

use super::help_site::{description, fixture, keys, plain, topic};
use super::whatsnew::changelog;
use crate::TempDir;

/// A published language with the help translated, another, and one with neither.
const LANGUAGES: &str = r#"
[de]
name = "Deutsch"
rtl = false
site = "published"
help = "translated"

[fr]
name = "Francais"
rtl = false
site = "published"
help = "translated"

[es]
name = "Espanol"
rtl = false
site = "none"
"#;

/// Two languages that have the help translated and no page of the website.
const HELP_ONLY: &str = r#"
[de]
name = "Deutsch"
site = "none"
help = "translated"

[fr]
name = "Francais"
site = "none"
help = "translated"
"#;

/// A tree of one topic, and the list of languages.
fn small() -> TempDir {
    let dir = TempDir::new("help-translated");
    dir.write("i18n/languages.toml", HELP_ONLY);
    dir.write(
        "help/topics/shapes/page-setup.md",
        &topic("page-setup", "Set up the page", "", "A lead.\n\n## Size {#size}\n\nSee [one](topic:one).\n"),
    );
    dir
}

fn no_site() -> Result<Vec<SitePage>, String> {
    Ok(Vec::new())
}

fn read(dir: &TempDir, path: &str) -> String {
    fs::read_to_string(dir.path().join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
}

/// The sheet of `code` for the topics named, and the lines of its pieces.
fn sheet_of(dir: &TempDir, code: &str, topics: &[&str]) -> (String, Vec<(String, String)>) {
    let mut args = vec!["--help"];
    args.extend(topics);
    let out = dir.path().join("sheet.tsv");
    sheet::run(dir.path(), code, &out, &Selection::parse(&args).unwrap(), &no_site).unwrap();
    let text = fs::read_to_string(&out).unwrap();
    let pieces = text
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let columns: Vec<&str> = line.split('\t').collect();
            (columns[0].to_owned(), columns[2].to_owned())
        })
        .collect();
    (text, pieces)
}

/// Gives `fill` a translation of each piece that `say` makes from its English.
fn filled(dir: &TempDir, code: &str, pieces: &[(String, String)], say: &dyn Fn(&str) -> String) -> Vec<String> {
    filled_in(dir, code, &[], pieces, say).unwrap()
}

/// As [`filled`], with the topics named after `--help`.
fn filled_in(dir: &TempDir, code: &str, topics: &[&str], pieces: &[(String, String)], say: &dyn Fn(&str) -> String) -> Result<Vec<String>, String> {
    let answers: String = pieces.iter().map(|(number, english)| format!("{number}\t{}\n", say(english))).collect();
    dir.write("answers.tsv", &answers);
    let mut args = vec!["--help"];
    args.extend(topics);
    fill::run(dir.path(), code, &dir.path().join("answers.tsv"), &Selection::parse(&args).unwrap(), &no_site)
}

#[test]
fn a_catalog_of_an_unknown_topic_is_refused() {
    let dir = small();
    dir.write("i18n/help/de/nothing.tsv", "para\tA lead.\tEin Anfang.\n");
    let found = translated::problems(dir.path()).unwrap();
    assert!(found.iter().any(|line| line.starts_with("i18n/help/de/nothing.tsv:1:")), "{found:?}");
}

#[test]
fn a_translation_that_loses_a_link_is_refused_with_its_line() {
    let dir = small();
    dir.write("i18n/help/de/page-setup.tsv", "# words\npara\tSee [one](topic:one).\tSiehe eins.\n");
    let found = translated::problems(dir.path()).unwrap();
    assert!(found.len() == 1 && found[0].starts_with("i18n/help/de/page-setup.tsv:2:"), "{found:?}");
}

#[test]
fn a_changed_english_paragraph_is_reported_with_its_old_translation_and_is_no_error() {
    let dir = small();
    dir.write("i18n/help/de/page-setup.tsv", "para\tOld words.\tAlte Worte.\n");
    assert_eq!(translated::problems(dir.path()).unwrap(), Vec::<String>::new());
    let said = report::text(dir.path(), &no_site).unwrap();
    assert!(said.contains("page-setup: changed: \"Old words.\", now \"A lead.\"; old translation: \"Alte Worte.\""), "{said}");
}

#[test]
fn the_release_check_refuses_it() {
    let dir = small();
    dir.write("i18n/help/de/page-setup.tsv", "para\tOld words.\tAlte Worte.\n");
    let found = gate::problems(dir.path(), &no_site).unwrap();
    for wanted in ["i18n/help/de/page-setup.tsv: lacks \"A lead.\"", "i18n/help/de/page-setup.tsv:1: a row of no piece: \"Old words.\""] {
        assert!(found.iter().any(|line| line == wanted), "{wanted}: {found:?}");
    }
}

#[test]
fn a_new_topic_is_named_for_each_language() {
    let dir = small();
    let said = report::text(dir.path(), &no_site).unwrap();
    assert_eq!(said.matches("new topic page-setup:").count(), 2, "{said}");
    assert!(said.contains("de: ") && said.contains("fr: "), "{said}");
}

#[test]
fn sheets_and_fill_give_the_catalog_back() {
    let dir = small();
    let (_, pieces) = sheet_of(&dir, "de", &["page-setup"]);
    assert!(pieces.len() >= 6, "{pieces:?}");
    filled(&dir, "de", &pieces, &|english| format!("Ä {english}"));
    let topic = diacraft_help::parse(&read(&dir, "help/topics/shapes/page-setup.md")).unwrap().topic;
    let (catalog, problems) = diacraft_help::catalog::Catalog::parse(&read(&dir, "i18n/help/de/page-setup.tsv"), false);
    assert!(problems.is_empty(), "{problems:?}");
    let done = diacraft_help::catalog::translate(&topic, &catalog);
    assert_eq!((done.missing, done.skipped.len()), (0, 0));
    assert_eq!(done.topic.header.title, "Ä Set up the page");
    // Nothing is left to ask for.
    assert_eq!(sheet_of(&dir, "de", &["page-setup"]).1, Vec::new());
}

/// A topic that says a name of the window, and the window's word for it in German.
fn with_a_word_of_the_window() -> TempDir {
    let dir = small();
    dir.write("help/topics/start/words.md", &topic("words", "Words", "site: no\n", "Press **Copy** now.\n"));
    dir.write("i18n/app/source.tsv", "\tCopy\tcrates/ui.rs\t\n");
    dir.write("i18n/app/locales/de/diacraft.tsv", "\tCopy\tKopieren\n");
    dir
}

/// A topic that says three names: one that the window says in two ways, a folder of More Shapes (the heading of the generated topic of all stencils) and a stencil.
fn with_two_words_of_the_window() -> TempDir {
    let dir = small();
    let body = "Press **None**, then **Network** or **Arrows**.\n";
    dir.write("help/topics/start/words.md", &topic("words", "Words", "site: no\n", body));
    dir.write("help/topics/generated/stencils-all.md", &topic("stencils-all", "All", "site: no\n", "## Network {#network}\n\nOne.\n"));
    let arrows = "stencil\tarrows\ttitle=Arrows\tfolder=general\tshown=1\n";
    dir.write("crates/engine/stencil-index/arrows.tsv", arrows);
    dir.write(
        "i18n/app/source.tsv",
        "\tArrows\tcrates/ui.rs\t\n\tNetwork\tcrates/ui.rs\t\n\
         \tNone\tcrates/ui-egui/src/files/groups.rs crates/ui-egui/src/x.rs\t\n\
         dialog.layers\tNone\tcrates/ui-egui/src/dialogs/layers/assign_view.rs\t\n",
    );
    dir.write("i18n/app/locales/de/diacraft.tsv", "\tArrows\tPfeile\n\tNetwork\tNetzwerk\n\tNone\tOhne\ndialog.layers\tNone\tKeine\n");
    dir
}

#[test]
fn a_word_of_the_window_stands_on_the_sheet() {
    let dir = with_a_word_of_the_window();
    let (text, _) = sheet_of(&dir, "de", &["words"]);
    assert!(text.contains("\tPress **Copy** now.\t\n# window: Copy = Kopieren [no context: crates/ui.rs]\n"), "{text}");
}

#[test]
fn another_word_than_the_windows_is_named() {
    let dir = with_a_word_of_the_window();
    let (_, pieces) = sheet_of(&dir, "de", &["words"]);
    let said = filled(&dir, "de", &pieces, &|english| english.replace("**Copy**", "**Kopie**"));
    assert!(said.iter().any(|line| line.ends_with("the window says \"Kopieren\" for \"Copy\"")), "{said:?}");
}

#[test]
fn the_sheet_names_the_context_and_the_file_of_each_word_the_window_has_for_a_name() {
    let dir = with_two_words_of_the_window();
    let (text, _) = sheet_of(&dir, "de", &["words"]);
    let places = "# window: None = Ohne [no context: crates/ui-egui/src/files/groups.rs (+1)]\n\
                  # window: None = Keine [dialog.layers: crates/ui-egui/src/dialogs/layers/assign_view.rs]\n";
    assert!(text.contains(places), "{text}");
    // A stencil's name has a word in the window's list and is shown in English. A folder of More Shapes is shown in the window's word, as any other name is.
    let note = "# window: Arrows is also the name of a stencil, which the window shows in English\n";
    assert!(text.contains(note), "{text}");
    assert!(text.contains("# window: Network = Netzwerk [no context: crates/ui.rs]\n") && !text.contains("Network is also"), "{text}");
}

#[test]
fn any_of_the_windows_words_and_the_english_of_a_stencils_name_are_accepted() {
    let dir = with_two_words_of_the_window();
    let (_, pieces) = sheet_of(&dir, "de", &["words"]);
    let second = filled(&dir, "de", &pieces, &|english| english.replace("**None**", "**Keine**"));
    assert!(!second.iter().any(|line| line.contains("None")), "{second:?}");
    assert!(!second.iter().any(|line| line.contains("Arrows")), "the English of a stencil's name stays: {second:?}");
    let folder = "the window says \"Netzwerk\" for \"Network\"";
    assert!(second.iter().any(|line| line.ends_with(folder)), "a folder's name takes the window's word: {second:?}");
    let other = filled(&dir, "de", &pieces, &|english| english.replace("**None**", "**Nichts**"));
    let said = "the window says \"Ohne\" or \"Keine\" for \"None\"";
    assert!(other.iter().any(|line| line.ends_with(said)), "{other:?}");
}

#[test]
fn a_piece_in_two_topics_is_asked_for_once() {
    let dir = small();
    for id in ["first", "second"] {
        dir.write(&format!("help/topics/start/{id}.md"), &topic(id, id, "site: no\n", "Shared words.\n"));
    }
    let (_, pieces) = sheet_of(&dir, "de", &["first", "second"]);
    let shared: Vec<(String, String)> = pieces.into_iter().filter(|(_, english)| english == "Shared words.").collect();
    assert_eq!(shared.len(), 1, "{shared:?}");
    filled(&dir, "de", &shared, &|_| "Gemeinsame Worte.".to_owned());
    for id in ["first", "second"] {
        let catalog = read(&dir, &format!("i18n/help/de/{id}.tsv"));
        assert!(catalog.contains("para\tShared words.\tGemeinsame Worte.\n"), "{id}: {catalog}");
    }
}

/// Two topics that hold the same words, `first` and `second`.
fn with_shared_words() -> TempDir {
    let dir = small();
    for id in ["first", "second"] {
        dir.write(&format!("help/topics/start/{id}.md"), &topic(id, id, "site: no\n", "Shared words.\n"));
    }
    dir
}

#[test]
fn fill_writes_only_the_topics_that_were_named() {
    let dir = with_shared_words();
    let (_, pieces) = sheet_of(&dir, "de", &["first"]);
    filled_in(&dir, "de", &["first"], &pieces, &|english| format!("Ä {english}")).unwrap();
    assert!(read(&dir, "i18n/help/de/first.tsv").contains("para\tShared words.\tÄ Shared words.\n"));
    assert!(!dir.path().join("i18n/help/de/second.tsv").exists(), "the topic that was not named has no catalog");
    // The words that another topic holds already are named on the next sheet, so that both say the same.
    assert!(sheet_of(&dir, "de", &["second"]).0.contains("translated in first: Ä Shared words."));
}

#[test]
fn fill_refuses_a_piece_of_a_topic_that_was_not_named_and_a_topic_that_is_not_there() {
    let dir = with_shared_words();
    let (_, pieces) = sheet_of(&dir, "de", &["page-setup"]);
    let lead: Vec<(String, String)> = pieces.into_iter().filter(|(_, english)| english == "A lead.").collect();
    let why = filled_in(&dir, "de", &["first"], &lead, &|_| "Ein Anfang.".to_owned()).unwrap_err();
    assert!(why.contains("nothing is written") && why.contains("line 1: the piece stands in no topic and no page that was named"), "{why}");
    assert!(!dir.path().join("i18n/help/de").exists(), "nothing is written");
    let why = filled_in(&dir, "de", &["frist"], &lead, &|_| "Ein Anfang.".to_owned()).unwrap_err();
    assert!(why.contains("`frist`"), "{why}");
}

/// A stencil called Cursors, a topic that shows its shapes under its name, and one that speaks of cursors under the same word.
fn with_a_stencil_called_cursors() -> TempDir {
    let dir = small();
    dir.write("crates/engine/stencil-index/cursors.tsv", "stencil\tcursors\ttitle=Cursors\tfolder=icons\tshown=2\n");
    let shapes = "## Cursors {#cursors}\n\n2 shapes. [Open this stencil](stencil:cursors)\n\n![Shapes of Cursors](stencil:cursors)\n";
    dir.write("help/topics/generated/stencils-icons.md", &topic("stencils-icons", "Icons stencils", "site: no\n", shapes));
    let words = "Take **Cursors** and no other.\n\n| Stencil |\n|---|\n| Cursors |\n\n## Cursors {#cursors}\n\nRight-click a cursor.\n";
    dir.write("help/topics/shapes/icons.md", &topic("icons", "Add icons", "site: no\n", words));
    dir
}

#[test]
fn a_heading_that_is_also_a_stencils_name_stands_on_the_sheet() {
    let dir = with_a_stencil_called_cursors();
    let (_, pieces) = sheet_of(&dir, "de", &["icons"]);
    let cursors: Vec<&str> = pieces.iter().map(|(_, english)| english.as_str()).filter(|english| english.contains("Cursors")).collect();
    assert_eq!(cursors, ["Take **Cursors** and no other.", "Cursors"], "the heading and the sentence, and not the cell that holds the name alone");
    let said = report::text(dir.path(), &no_site).unwrap();
    assert!(said.contains(&format!("new topic icons: {} pieces lack", pieces.len())), "{said}");

    filled(&dir, "de", &sheet_of(&dir, "de", &[]).1, &|english| if english == "Cursors" { "Mauszeiger".to_owned() } else { format!("Ä {english}") });
    let icons = read(&dir, "i18n/help/de/icons.tsv");
    assert!(icons.contains("heading\tCursors\tMauszeiger\n") && icons.contains("cell\tCursors\tCursors\n"), "{icons}");
    let stencils = read(&dir, "i18n/help/de/stencils-icons.tsv");
    assert!(stencils.contains("heading\tCursors\tCursors\n"), "over the shapes of the stencil it is the stencil's name: {stencils}");
    assert_eq!(sheet_of(&dir, "de", &[]).1, Vec::new(), "nothing is left to ask for");
}

/// The catalog of the topic `page-setup` of the site's fixture: its own words, and no summary and no keywords.
fn page_setup_in_german(dir: &TempDir) {
    let text = format!(
        "title\tSet up the page\tSeite einrichten\ndescription\t{}\t{}\npara\tA lead.\tEin Anfang.\nheading\tSize\tGröße\npara\tSee [one](topic:one).\tSiehe [eins](topic:one).\n",
        description("Set up the page"),
        description("Seite einrichten")
    );
    dir.write("i18n/help/de/page-setup.tsv", &text);
}

fn built(dir: &TempDir, name: &str) -> String {
    let built = build(dir.path(), &keys(), &plain).unwrap();
    let names: Vec<&str> = built.pages.iter().map(|page| page.name.as_str()).collect();
    built.pages.iter().find(|page| page.name == name).unwrap_or_else(|| panic!("no page {name}: {names:?}")).html.clone()
}

#[test]
fn a_help_page_of_a_language_has_its_own_head_and_its_own_words() {
    let dir = fixture();
    dir.write("i18n/languages.toml", LANGUAGES);
    page_setup_in_german(&dir);
    dir.write(
        "i18n/site/de/common.tsv",
        "help\tOn this page\tAuf dieser Seite\nhelp\tHelp\tHilfe\nsite\tThe English page has changed since this translation.\tDie englische Seite ist neuer.\n",
    );
    let page = built(&dir, "de/help/page-setup.html");
    for wanted in [
        "<html lang=\"de\" dir=\"ltr\" data-generated=\"help\">",
        "<title>Seite einrichten · DiaCraft</title>",
        "Auf dieser Seite",
        ">Hilfe</a>",
        "Ein Anfang.",
        "Größe",
        // The summary and the keywords have no row, so the page says that it shows some older words.
        "<p class=\"translation-behind\">Die englische Seite ist neuer.</p>",
    ] {
        assert!(page.contains(wanted), "{wanted}: {page}");
    }
    assert!(!page.contains("On this page") && !page.contains("A lead."), "{page}");
    assert!(built(&dir, "help/page-setup.html").contains("On this page"), "the English page is what it was");
}

#[test]
fn the_text_of_a_stencils_picture_is_in_the_pages_language() {
    let dir = fixture();
    dir.write("i18n/languages.toml", LANGUAGES);
    let two = "stencil\tvalves-1\ttitle=Valves 1\tfolder=process-engineering\tshown=2\n\
               master\tvalves-1.gate\tGate valve\tid=1:1\nmaster\tvalves-1.globe\tGlobe valve\tid=1:2\n";
    let one = "stencil\tlone\ttitle=Lone\tfolder=general\tshown=1\nmaster\tlone.one\tOne\tid=1:1\n";
    dir.write("crates/engine/stencil-index/valves-1.tsv", two);
    dir.write("crates/engine/stencil-index/lone.tsv", one);
    let body = "A lead.\n\n## Valves {#valves-1}\n\n![Shapes of Valves 1](stencil:valves-1)\n\n## Lone {#lone}\n\n![Shapes of Lone](stencil:lone)\n";
    dir.write("help/topics/guides/two.md", &topic("two", "Second guide", "path: guides/two\n", body));
    dir.write("i18n/help/de/two.tsv", "para\tA lead.\tEin Anfang.\n");
    dir.write(
        "i18n/site/de/common.tsv",
        "help\tThe {count} shapes of {stencil}\tDie {count} Formen von {stencil}\nhelp\tThe shape of {stencil}\tDie Form von {stencil}\n",
    );
    let page = built(&dir, "de/guides/two.html");
    for wanted in ["alt=\"Die 2 Formen von Valves 1\"", "alt=\"Die Form von Lone\""] {
        assert!(page.contains(wanted), "{wanted}: {page}");
    }
    assert!(built(&dir, "guides/two.html").contains("alt=\"The 2 shapes of Valves 1\""), "the English page is what it was");
}

#[test]
fn a_link_to_a_topic_without_a_translation_goes_to_the_english_page() {
    let dir = fixture();
    dir.write("i18n/languages.toml", LANGUAGES);
    page_setup_in_german(&dir);
    let page = built(&dir, "de/help/page-setup.html");
    assert!(page.contains("<a href=\"/guides/one.html\">eins</a>"), "{page}");
    dir.write("i18n/help/de/one.tsv", "title\tFirst guide\tErste Anleitung\n");
    let page = built(&dir, "de/help/page-setup.html");
    assert!(page.contains("<a href=\"/de/guides/one.html\">eins</a>"), "{page}");
}

/// The changelog page as a language's words make it: one item of one release says German.
fn german(source: &str, name: &str) -> Result<String, String> {
    Ok(if name == "de/changelog.html" { source.replace("Notes of three zero.", "Notizen zu drei null.") } else { source.to_owned() })
}

#[test]
fn whats_new_is_made_from_the_changelogs_words() {
    let dir = TempDir::new("help-whats-new");
    dir.write("i18n/languages.toml", LANGUAGES);
    dir.write("Cargo.toml", "[workspace.package]\nversion = \"0.3.1\"\n");
    dir.write("site/changelog.html", &changelog());
    dir.write("i18n/site/de/changelog.tsv", "# words\n");
    dir.write("i18n/site/de/common.tsv", "help\tWhat's New\tNeues\n");
    let written = whatsnew::translated::write(dir.path(), &german).unwrap();
    assert_eq!(written, ["i18n/help/de/whats-new.tsv"]);
    let made = read(&dir, "i18n/help/de/whats-new.tsv");
    for wanted in ["title\tWhat's New\tNeues\n", "item\tNotes of three zero.\tNotizen zu drei null.\n"] {
        assert!(made.contains(wanted), "{wanted}: {made}");
    }
    assert!(!made.contains("Notes of two nine."), "a piece with no words stays English: {made}");
    assert_eq!(whatsnew::translated::stale(dir.path(), &german).unwrap(), Vec::<String>::new());
    dir.write("i18n/help/de/whats-new.tsv", &format!("{made}item\tMore.\tMehr.\n"));
    let stale = whatsnew::translated::stale(dir.path(), &german).unwrap();
    assert!(stale.len() == 1 && stale[0].starts_with("i18n/help/de/whats-new.tsv:"), "{stale:?}");
}

#[test]
fn whats_new_says_a_file_type_for_a_programs_name_and_keeps_words_that_are_the_same_in_both_languages() {
    let dir = TempDir::new("help-whats-new-names");
    dir.write("i18n/languages.toml", LANGUAGES);
    dir.write("Cargo.toml", "[workspace.package]\nversion = \"0.3.1\"\n");
    let notes = changelog()
        .replace("Fixes", "BPMN")
        .replace("Notes of three zero.", "Open draw.io files.")
        .replace("Notes of two nine.", "Save draw.io files.");
    dir.write("site/changelog.html", &notes);
    dir.write("i18n/site/de/changelog.tsv", "\tBPMN\tBPMN\n");
    let finish = |source: &str, _: &str| Ok(source.replace("Open draw.io files.", "draw.io-Dateien öffnen."));
    whatsnew::translated::write(dir.path(), &finish).unwrap();
    let made = read(&dir, "i18n/help/de/whats-new.tsv");
    for wanted in ["heading\tBPMN\tBPMN\n", "item\tOpen .drawio files.\t.drawio-Dateien öffnen.\n"] {
        assert!(made.contains(wanted), "{wanted}: {made}");
    }
    assert!(!made.contains("Save "), "a note with no words of the language has no row: {made}");
    // The same words may stand in the catalog that the pages share.
    dir.write("i18n/site/de/changelog.tsv", "# words\n");
    dir.write("i18n/site/de/common.tsv", "\tBPMN\tBPMN\n");
    whatsnew::translated::write(dir.path(), &finish).unwrap();
    assert!(read(&dir, "i18n/help/de/whats-new.tsv").contains("heading\tBPMN\tBPMN\n"));
}

#[test]
fn the_repositorys_pages_are_written_as_they_are() {
    let dir = fixture();
    let english = build(dir.path(), &keys(), &plain).unwrap().pages;
    // With languages published and no topic translated, not one byte differs and no page is added.
    dir.write("i18n/languages.toml", LANGUAGES);
    assert_eq!(build(dir.path(), &keys(), &plain).unwrap().pages, english);
    assert!(!english.iter().any(|page| page.html.contains("translation-behind")));
}
