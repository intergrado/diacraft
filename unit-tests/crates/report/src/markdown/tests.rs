use proptest::collection::vec;
use proptest::prelude::{ProptestConfig, proptest};
use proptest::sample::select;
use proptest::test_runner::FileFailurePersistence;

use super::*;

/// Lines that each begin a block, and lines that go on with one.
const LINES: [&str; 22] = [
    "a",
    "**b** c",
    "- d",
    "  - e",
    "1. f",
    "   2. g",
    "3) h",
    "# i",
    "### j ###",
    "===",
    "---",
    "|k|l|",
    "|-|:-:|",
    "|m||",
    "***",
    "> n",
    "> - o",
    ">",
    "",
    "    p",
    "```",
    "[q]: r",
];

/// A picture of one dot, held in an address: a whole PNG file.
const DOT: &str = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAAAAAA6fptVAAAACklEQVR42mNgAAAAAgAB5Sfe/AAAAABJRU5ErkJggg==";

/// `text` as the reader gives it with the blanks that [`lines::marked`] added taken off again, each line break in it a blank: without the added blanks the reader joins the lines of a paragraph so.
fn unmarked_read(text: &str) -> Documentation {
    let marked = lines::marked(text);
    let plain: String = marked.split('\n').map(lines::unpadded).collect::<Vec<_>>().join("\n");
    joined(Blocks::of(&craft_markdown::parse(&plain).blocks).into_documentation())
}

fn joined(mut read: Documentation) -> Documentation {
    for block in &mut read.blocks {
        if let Block::Text { runs, .. } = block {
            runs.iter_mut().for_each(|run| run.text = run.text.replace('\n', " "));
        }
    }
    read
}

/// The texts of the paragraphs, each of one run.
fn typed_lines(documentation: &Documentation) -> Vec<&str> {
    fn text(block: &Block) -> &str {
        match block {
            Block::Text { kind: TextKind::Paragraph, runs } if runs.len() == 1 => runs[0].text.as_str(),
            other => panic!("{other:?}"),
        }
    }
    documentation.blocks.iter().map(text).collect()
}

#[test]
fn a_plain_text_keeps_its_marks_and_its_lines_in_paragraphs() {
    let shown = plain("# a\r\n**b**\n\n\n\n- c\n");
    assert!(shown.plain);
    assert_eq!(typed_lines(&shown), ["# a\n**b**", "- c"]);
    assert_eq!((shown.links_dropped, shown.pictures), (0, 0));
}

#[test]
fn a_blank_text_shown_plain_has_no_block() {
    assert_eq!(plain(" \n\n\t\n").blocks, []);
}

#[test]
fn the_last_plain_paragraph_holds_what_is_past_the_most_blocks() {
    let shown = plain(&"a\n\n".repeat(limits::MAX_BLOCKS + 1));
    let lines = typed_lines(&shown);
    assert_eq!(lines.len(), limits::MAX_BLOCKS);
    assert_eq!(lines.last(), Some(&"a\n\na"));
}

#[test]
fn a_picture_shows_as_its_words_and_the_program_knows_no_picture_format() {
    let text = format!("![the plan]({DOT}) and ![the site](https://x.y/z.png)");
    let shown = read(&text);
    assert_eq!(typed_lines(&shown), ["the plan and the site"]);
    assert_eq!((shown.pictures, shown.links_dropped, shown.plain), (2, 0, false));
    // The shared reader alone, with nothing marked for it: built without its picture formats, it takes even a whole picture for its words.
    let flow = craft_markdown::parse(&text);
    let [craft_flow::FBlock::Para(para)] = &flow.blocks[..] else { panic!("one paragraph: {:?}", flow.blocks) };
    assert!(para.inlines.iter().all(|inline| matches!(inline, craft_flow::Inline::Text(..))), "{:?}", para.inlines);
}

#[test]
fn the_added_blanks_change_no_list_table_or_heading() {
    let texts = [
        "1. a\n2. b\n   - c\n     - d\n\n3. e\n\n   f",
        "| a | b |\n|:-:|--:|\n| **c** | `d` |\n| e |\n\nf",
        "# a\n## b ##\nc\n===\nd\n---\n#e",
        "> a\n>\n> - b\n> - c\n>\n> ```\n> d\n>\n> ```",
        "***\n    a\n\n    b\n\n~~~text\nc\n~~~\n\n[d]: https://x.y 'e'\n\n[d]",
    ];
    for text in texts {
        assert_eq!(joined(read(text)), unmarked_read(text), "{text:?}");
    }
}

/// Two fenced blocks with only a blank line between them are two blocks, not one with the lines of both.
#[test]
fn two_fences_with_a_blank_line_between_them_are_two_code_blocks() {
    let shown = read("```\none\n```\n\n```\ntwo\n```");
    let texts: Vec<&str> = shown
        .blocks
        .iter()
        .map(|block| match block {
            Block::Text { kind: TextKind::Code, runs } => runs.first().map_or("", |run| run.text.as_str()),
            other => panic!("not code: {other:?}"),
        })
        .collect();
    assert_eq!(texts, ["one", "two"]);
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_added_blanks_change_no_block_of_any_text(lines in vec(select(&LINES[..]), 0..24)) {
        let text = lines.join("\n");
        if text.trim().is_empty() {
            return Ok(());
        }
        assert_eq!(joined(read(&text)), unmarked_read(&text), "{text:?}");
    }
}
