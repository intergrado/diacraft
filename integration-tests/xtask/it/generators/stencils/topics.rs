//! `cargo xtask stencils` writes the help topics of the stencils: one for each folder of More Shapes, so that every stencil with a shape to see stands in one topic with
//! its shapes, and `--check` fails when a topic is not what the stencils make.

use std::fs;
use std::path::{Path, PathBuf};

use diacraft_help::{Block, parse};
use xtask::generators::stencils::topics::{check, write};

use crate::TempDir;

/// The most stencils a topic holds.
const MOST: usize = 11;

/// A description of a length a page of the website takes, with room for the letters of a part before it.
fn described(folder: &str) -> String {
    let mut text = format!("About {folder}: ");
    while text.chars().count() < 144 {
        text.push('w');
    }
    text.push('.');
    text
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn entry(root: &Path, id: &str, title: &str, folder: &str, rest: &str) {
    let text = format!("stencil\t{id}\ttitle={title}\tfolder={folder}\t{rest}\n");
    put(root, &format!("crates/engine/stencil-index/{id}.tsv"), &text);
}

/// A tree of a few folders: `big` with thirty stencils under the category `cat`, `small` with three under it, `five` with five, `cat` with two of its own, and the category
/// `lone` with three and a stencil of `cat` listed in it too. One stencil shows nothing.
fn tree(dir: &TempDir) -> (PathBuf, PathBuf) {
    let root = dir.path().join("root");
    let run = dir.path().join("run");
    for (letter, first, many) in [("Alpha", 0, 6), ("Beta", 6, 5), ("Gamma", 11, 10), ("Iota", 21, 9)] {
        for n in first..first + many {
            entry(&root, &format!("big-{n:02}"), &format!("{letter} {n:02}"), "big", "shown=2");
        }
    }
    for word in ["one", "two", "three"] {
        entry(&root, &format!("small-{word}"), &format!("Small {word}"), "small", "shown=1");
        entry(&root, &format!("lone-{word}"), &format!("Lone {word}"), "lone", "shown=4");
    }
    entry(&root, "cat-one", "Cat one", "cat", "shown=7");
    entry(&root, "cat-two", "Cat *two*", "cat", "also=lone\tshown=3");
    for n in 0..5 {
        entry(&root, &format!("five-{n}"), &format!("Five {n}"), "five", "shown=6");
    }
    entry(&root, "unseen", "Unseen", "cat", "shown=0");
    let folders =
        "folder\tbig\tBig Things\tcat\nfolder\tsmall\tSmall Things\tcat\nfolder\tcat\tCategory\t\nfolder\tfive\tFive\tcat\nfolder\tlone\tLone\t\n";
    put(&run, "page.tsv", &format!("templates\t1\n{folders}"));
    let rows: String = ["all", "big", "cat", "five", "lone"]
        .iter()
        .map(|f| format!("{f}\t{f} stencils\tThe {f} stencils.\t{f}, stencils\tWords about {f}.\t{}\n", described(f)))
        .collect();
    put(&root, "help/stencil-topics.tsv", &format!("# folder, title, summary, keywords, words, description\n{rows}"));
    (root, run)
}

fn generated(root: &Path) -> PathBuf {
    root.join("help/topics/generated")
}

/// Every generated topic of the stencils as (file name without `.md`, text), sorted.
fn topics(root: &Path) -> Vec<(String, String)> {
    let mut found: Vec<(String, String)> = fs::read_dir(generated(root))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter_map(|p| {
            let name = p.file_stem()?.to_str()?.to_owned();
            name.starts_with("stencils-").then(|| (name, fs::read_to_string(&p).unwrap()))
        })
        .collect();
    found.sort();
    found
}

/// The ids of the stencils whose shapes a topic draws, in the order of the topic.
fn shown_in(name: &str, text: &str) -> Vec<String> {
    let parsed = parse(text).unwrap();
    assert!(parsed.problems.is_empty(), "{name}: {:?}", parsed.problems);
    parsed.topic.doc.blocks.iter().filter_map(|b| if let Block::Shapes { stencil, .. } = b { Some(stencil.clone()) } else { None }).collect()
}

#[test]
fn every_stencil_that_shows_a_shape_is_in_one_topic_and_no_topic_holds_more_than_eleven() {
    let dir = TempDir::new("stencil-topics");
    let (root, run) = tree(&dir);
    write(&root, &run).unwrap();
    let topics = topics(&root);
    let names: Vec<&str> = topics.iter().map(|(n, _)| n.as_str()).collect();
    // A folder under five stencils joins its category's topic, a category keeps its own, and a folder over eleven is cut at a letter.
    let parts = ["stencils-all", "stencils-big-1", "stencils-big-2", "stencils-big-3", "stencils-cat", "stencils-five", "stencils-lone"];
    assert_eq!(names, parts);
    let mut seen = Vec::new();
    for (name, text) in topics.iter().filter(|(n, _)| n != "stencils-all") {
        let ids = shown_in(name, text);
        assert!(!ids.is_empty() && ids.len() <= MOST, "{name}: {}", ids.len());
        for id in &ids {
            assert!(text.contains(&format!("{{#{id}}}")), "{name}: {id} has no heading with its id");
            assert!(text.contains(&format!("(stencil:{id})")), "{name}: {id} has no link that opens it");
        }
        seen.extend(ids);
    }
    seen.sort();
    let mut all: Vec<String> = (0..30).map(|n| format!("big-{n:02}")).collect();
    all.extend(["one", "two", "three"].iter().flat_map(|w| [format!("small-{w}"), format!("lone-{w}")]));
    all.extend(["cat-one".to_owned(), "cat-two".to_owned()]);
    all.extend((0..5).map(|n| format!("five-{n}")));
    all.sort();
    assert_eq!(seen, all, "every stencil that shows a shape, once");
}

fn text_of(root: &Path, name: &str) -> String {
    fs::read_to_string(generated(root).join(format!("{name}.md"))).unwrap()
}

#[test]
fn a_topic_says_what_it_holds_and_the_parts_are_named_by_their_letters() {
    let dir = TempDir::new("stencil-topics-words");
    let (root, run) = tree(&dir);
    write(&root, &run).unwrap();
    let first = text_of(&root, "stencils-big-1");
    assert!(first.contains("title: big stencils: A to B\n"), "{first}");
    assert!(text_of(&root, "stencils-big-2").contains("title: big stencils: G\n"));
    assert!(text_of(&root, "stencils-big-3").contains("title: big stencils: I\n"));
    // Every topic is a page of the website: it has a description of its own, the letters before it where a folder is cut.
    assert!(first.contains("unlisted: yes\n") && first.contains(&format!("description: A to B: {}\n", described("big"))), "{first}");
    assert!(text_of(&root, "stencils-five").contains(&format!("description: {}\n", described("five"))));
    assert!(!first.contains("site: no"), "{first}");
    assert!(first.contains("Words about big."), "{first}");
    assert!(first.contains("2 shapes. [Open this stencil](stencil:big-00)\n\n![Shapes of Alpha 00](stencil:big-00)\n"), "{first}");
    assert!(text_of(&root, "stencils-cat").contains("1 shape. [Open this stencil](stencil:small-one)"));
    // A title is written so that it reads as written.
    let cat = text_of(&root, "stencils-cat");
    let parsed = parse(&cat).unwrap();
    let headed: Vec<String> =
        parsed.topic.doc.blocks.iter().filter_map(|b| if let Block::Heading { text, .. } = b { Some(text.source.clone()) } else { None }).collect();
    assert!(headed.contains(&"Cat \\*two\\*".to_owned()), "{headed:?}");
    // A stencil listed in two folders is written once and linked from the other.
    let lone = text_of(&root, "stencils-lone");
    assert!(lone.contains("[Cat \\*two\\*](topic:stencils-cat#cat-two)"), "{lone}");
    assert!(!lone.contains("(stencil:cat-two)"), "{lone}");
}

#[test]
fn the_topic_of_all_stencils_names_every_one_as_a_link_to_its_heading() {
    let dir = TempDir::new("stencil-topics-all");
    let (root, run) = tree(&dir);
    write(&root, &run).unwrap();
    let all = text_of(&root, "stencils-all");
    assert!(!all.contains("unlisted: yes"), "the help home lists it: {all}");
    assert!(parse(&all).unwrap().problems.is_empty(), "{:?}", parse(&all).unwrap().problems);
    for (name, id) in [("Alpha 00", "stencils-big-1#big-00"), ("Small two", "stencils-cat#small-two"), ("Lone one", "stencils-lone#lone-one")] {
        assert!(all.contains(&format!("[{name}](topic:{id})")), "{name}: {all}");
    }
    assert!(!all.contains("Unseen"), "{all}");
    // The categories in the order of More Shapes; a category's own stencils stand before its folders, which are by name.
    let at = |needle: &str| all.find(needle).unwrap_or_else(|| panic!("{needle} is not in {all}"));
    assert!(at("## Category") < at("Cat one") && at("Cat one") < at("### Big Things"));
    assert!(at("### Big Things") < at("### Five") && at("### Five") < at("### Small Things") && at("### Small Things") < at("## Lone"));
}

#[test]
fn a_changed_title_and_a_stale_topic_fail_the_check_and_writing_puts_them_right() {
    let dir = TempDir::new("stencil-topics-check");
    let (root, run) = tree(&dir);
    assert!(check(&root, &run).unwrap_err().contains("cargo xtask stencils"));
    write(&root, &run).unwrap();
    assert_eq!(check(&root, &run), Ok(()));
    assert_eq!(write(&root, &run).unwrap(), Vec::<String>::new(), "a second run writes nothing");
    entry(&root, "five-0", "Fiver", "five", "shown=6");
    let why = check(&root, &run).unwrap_err();
    assert!(why.contains("stencils-five.md") && why.contains("stencils-all.md") && why.contains("cargo xtask stencils"), "{why}");
    write(&root, &run).unwrap();
    assert_eq!(check(&root, &run), Ok(()));
    put(&root, "help/topics/generated/stencils-gone.md", "old\n");
    let why = check(&root, &run).unwrap_err();
    assert!(why.contains("stencils-gone.md"), "{why}");
    write(&root, &run).unwrap();
    assert!(!generated(&root).join("stencils-gone.md").exists());
    assert_eq!(check(&root, &run), Ok(()));
}

#[test]
fn a_folder_with_no_row_in_the_table_fails_in_words_and_nothing_is_written() {
    let dir = TempDir::new("stencil-topics-row");
    let (root, run) = tree(&dir);
    let table = root.join("help/stencil-topics.tsv");
    let rows = fs::read_to_string(&table).unwrap();
    fs::write(&table, rows.lines().filter(|l| !l.starts_with("five\t")).collect::<Vec<_>>().join("\n")).unwrap();
    for why in [write(&root, &run).map(|_| ()), check(&root, &run)] {
        let why = why.unwrap_err();
        assert!(why.contains("help/stencil-topics.tsv") && why.contains("no row for the folder `five`"), "{why}");
    }
    assert!(!generated(&root).exists());
}

/// The index of the repository: (id, how many shapes it shows).
fn index_of_the_repository() -> Vec<(String, u32)> {
    let index = xtask::root().join("crates/engine/stencil-index");
    fs::read_dir(index)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "tsv") && !p.file_name().unwrap().to_string_lossy().starts_with('_'))
        .filter_map(|p| {
            let text = fs::read_to_string(p).unwrap();
            let line = text.lines().find(|l| l.starts_with("stencil\t") || l.starts_with("bundled\t"))?.to_owned();
            let mut fields = line.split('\t').skip(1);
            let id = fields.next()?.to_owned();
            let shown = fields.find_map(|f| f.strip_prefix("shown="))?.parse().ok()?;
            Some((id, shown))
        })
        .collect()
}

#[test]
fn the_committed_topics_hold_every_stencil_of_the_repository_once() {
    let listed = index_of_the_repository();
    assert!(listed.len() > 250, "{}", listed.len());
    let root = xtask::root();
    let mut held: Vec<String> = Vec::new();
    let found = topics(&root);
    for (name, text) in found.iter().filter(|(n, _)| n != "stencils-all") {
        let ids = shown_in(name, text);
        assert!(ids.len() <= MOST, "{name}: {}", ids.len());
        held.extend(ids);
    }
    held.sort();
    let mut wanted: Vec<String> = listed.iter().filter(|(_, shown)| *shown > 0).map(|(id, _)| id.clone()).collect();
    wanted.sort();
    assert_eq!(held, wanted, "every stencil that shows a shape, once");
    let all = found.iter().find(|(n, _)| n == "stencils-all").map(|(_, t)| t.as_str()).unwrap();
    for id in &wanted {
        assert!(all.contains(&format!("#{id})")), "stencils-all does not link {id}");
    }
}

#[test]
fn every_row_of_the_repository_table_makes_a_title_and_a_description_a_page_can_take() {
    let table = fs::read_to_string(xtask::root().join("help/stencil-topics.tsv")).unwrap();
    for row in table.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let fields: Vec<&str> = row.split('\t').collect();
        let &[folder, title, .., description] = fields.as_slice() else { panic!("{row}") };
        // The letters of a part, `A to B: `, stand before the description and after the title, and a page's title ends with ` · DiaCraft`.
        assert!((140..=150).contains(&description.chars().count()), "{folder}: {}", description.chars().count());
        assert!(title.chars().count() + ": A to B".len() + " · DiaCraft".chars().count() <= 60, "{folder}: {title}");
    }
}
