//! A translated topic: the catalogs are read when a topic first asks for them, a piece with no translation stays English, and what is written from the blocks
//! reads back as the same blocks.

use std::fmt::Write as _;

use diacraft_help::catalog::{Catalog, segments, translate};
use diacraft_help::write::write_markdown;
use diacraft_help::{Block, Bundle, Code, List, Parts, Topic, embedded, from_parts, parse};

const ALPHA: &str =
    "---\nid: alpha\ntitle: Alpha\nsummary: About alpha.\nkeywords: alpha\nsite: no\n---\nSee [help](topic:use-help).\n\nThe second paragraph.\n";
const BETA: &str = "---\nid: beta\ntitle: Beta\nsummary: About beta.\nkeywords: beta\nsite: no\n---\nBeta text.\n";
const ALPHA_DE: &str =
    "title\tAlpha\tAlfa\npara\tSee [help](topic:use-help).\tSiehe [Hilfe](topic:use-help).\npara\tThe second paragraph.\tDer zweite Absatz.\n";

fn bundle(alpha: &str, catalogs: &[(&str, &str, &str)]) -> Bundle {
    from_parts(&Parts { topics: &[("alpha.md", alpha), ("beta.md", BETA)], tips: "", map: "", sections: "", catalogs })
}

fn paragraphs(topic: &Topic) -> Vec<&str> {
    topic.doc.blocks.iter().filter_map(|block| if let Block::Para(text) = block { Some(text.source.as_str()) } else { None }).collect()
}

#[test]
fn opening_one_topic_reads_one_catalog() {
    let beta_de = "title\tBeta\tBeta\n";
    let fr = "title\tAlpha\tAlphe\n";
    let help = bundle(ALPHA, &[("de", "alpha", ALPHA_DE), ("de", "beta", beta_de), ("fr", "alpha", fr)]);
    assert_eq!(help.catalogs_read(), 0, "no catalog is read before a topic is asked for");
    assert_eq!(help.translated("alpha", "de").map(|t| t.header.title), Some("Alfa".to_owned()));
    assert_eq!(help.catalogs_read(), 1);
    assert!(help.translated("alpha", "de").is_some());
    assert_eq!(help.catalogs_read(), 1, "a catalog is read once");
    assert!(help.translated("alpha", "fr").is_some());
    assert_eq!(help.catalogs_read(), 2);
}

#[test]
fn a_changed_english_paragraph_is_shown_in_english_and_the_rest_is_translated() {
    let changed = ALPHA.replace("The second paragraph.", "A second paragraph, changed.");
    let help = bundle(&changed, &[("de", "alpha", ALPHA_DE)]);
    let german = help.translated("alpha", "de").unwrap();
    assert_eq!(german.header.title, "Alfa");
    assert_eq!(paragraphs(&german), ["Siehe [Hilfe](topic:use-help).", "A second paragraph, changed."]);
}

#[test]
fn a_translation_that_changes_a_link_is_left_out_and_the_paragraph_is_english() {
    let wrong = ALPHA_DE.replace("[Hilfe](topic:use-help)", "[Hilfe](topic:elsewhere)");
    let help = bundle(ALPHA, &[("de", "alpha", &wrong)]);
    let german = help.translated("alpha", "de").unwrap();
    assert_eq!(paragraphs(&german), ["See [help](topic:use-help).", "Der zweite Absatz."]);
    let found = help.take_problems();
    assert!(found.iter().any(|(file, p)| file.starts_with("de/alpha.tsv") && p.code == Code::TranslationTargets), "{found:?}");
    assert!(help.take_problems().is_empty(), "each problem is taken once");
}

#[test]
fn a_paragraph_translated_as_a_list_is_left_out_and_a_line_break_is_one_space() {
    let de = "para\tSee [help](topic:use-help).\t- eine Liste, siehe [Hilfe](topic:use-help).\npara\tThe second paragraph.\tErste Zeile\\nzweite.\n";
    let help = bundle(ALPHA, &[("de", "alpha", de)]);
    let german = help.translated("alpha", "de").unwrap();
    assert_eq!(paragraphs(&german), ["See [help](topic:use-help).", "Erste Zeile zweite."]);
}

/// Every run of text with its line number taken out, which the writing of a topic does not keep.
fn without_lines(topic: &Topic) -> Vec<Block> {
    let mut blocks = topic.doc.blocks.clone();
    for block in &mut blocks {
        match block {
            Block::Heading { text, .. } | Block::Para(text) | Block::Note(text) => text.line = 0,
            Block::List(list) => strip_list(list),
            Block::Table { header, rows } => header.iter_mut().chain(rows.iter_mut().flatten()).for_each(|t| t.line = 0),
            Block::Picture { line, .. } | Block::Shapes { line, .. } => *line = 0,
            Block::Code { .. } => {}
        }
    }
    blocks
}

fn strip_list(list: &mut List) {
    for item in &mut list.items {
        item.text.line = 0;
        if let Some(sub) = &mut item.sub {
            strip_list(sub);
        }
    }
}

/// A catalog that translates every segment of `topic` by putting a word before it.
fn made_up(topic: &Topic) -> Catalog {
    let cell = |text: &str| text.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n");
    let mut rows = String::new();
    for segment in segments(topic) {
        let _ = writeln!(rows, "{}\t{}\t{}", segment.context, cell(&segment.source), cell(&format!("\u{dc} {}", segment.source)));
    }
    Catalog::parse(&rows, false).0
}

fn reread(markdown: &str) -> Topic {
    let parsed = parse(&format!("---\nid: x\ntitle: x\nsummary: x\nkeywords: x\nsite: no\n---\n{markdown}")).unwrap();
    assert!(parsed.problems.is_empty(), "{:?}\n{markdown}", parsed.problems);
    parsed.topic
}

/// The browser shows what the desktop shows: every topic of the help, English and translated, written from its blocks and read again, has the same blocks.
#[test]
fn a_topic_written_and_read_again_has_the_same_blocks() {
    let help = embedded();
    assert!(help.ids().len() > 50, "the help tree is smaller than it was: {}", help.ids().len());
    for id in help.ids() {
        let english = help.topic(id).unwrap();
        for topic in [english.clone(), translate(english, &made_up(english)).topic] {
            let written = write_markdown(&topic);
            assert_eq!(without_lines(&reread(&written)), without_lines(&topic), "{id}:\n{written}");
        }
    }
}

#[test]
fn a_persons_own_rows_stand_over_the_built_in_ones_and_the_rest_stays() {
    let (mut own, problems) = Catalog::parse("title\tAlpha\tAlfa neu\n", false);
    assert!(problems.is_empty(), "{problems:?}");
    let (built, _) = Catalog::parse(ALPHA_DE, false);
    own.fill_from(&built);
    assert_eq!(own.get("title", "Alpha"), Some("Alfa neu"));
    assert_eq!(own.get("para", "The second paragraph."), Some("Der zweite Absatz."));
    assert_eq!(own.len(), built.len());
}
