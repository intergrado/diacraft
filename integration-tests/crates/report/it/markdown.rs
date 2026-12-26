//! A text written in Markdown, read into the blocks of a report. The vectors are named after their rules in the BPMN modeling page of the specs.

use diacraft_report::html::{Headings, write_blocks};
use diacraft_report::markdown::{Documentation, read};
use diacraft_report::{Align, Block, Link, Run, Table, Target, TextKind};
use proptest::collection::vec;
use proptest::prelude::{ProptestConfig, Strategy, any, prop_oneof, proptest};
use proptest::sample::select;

/// Words and marks in any order. Not among them: what makes an address, a tag, a table or the words after a code fence, whose letters are no text.
const PIECES: [Piece; 30] = [
    ("Total", "Total"),
    ("é漢ß", "é漢ß"),
    ("x7", "x7"),
    ("word", "word"),
    ("*", ""),
    ("**", ""),
    ("***", ""),
    ("_", ""),
    ("~~", ""),
    ("`", ""),
    ("[", ""),
    ("]", ""),
    ("![", ""),
    ("!", ""),
    ("<", ""),
    ("> ", ""),
    (">", ""),
    ("- ", ""),
    ("+ ", ""),
    ("# ", ""),
    ("### ", ""),
    ("=", ""),
    ("    ", ""),
    ("\t", ""),
    (" ", ""),
    ("  \n", ""),
    ("\n", ""),
    ("\r\n", ""),
    ("\n\n", ""),
    ("\\", ""),
];

/// What makes links, pictures, tags, tables and comments, whole and broken.
const HOSTILE: [&str; 40] = [
    "a",
    "Zz",
    "9",
    " ",
    "\n",
    "\n\n",
    "    ",
    "\t",
    "*",
    "**",
    "_",
    "~~",
    "`",
    "```",
    "~~~",
    "[",
    "]",
    "(",
    ")",
    "](",
    "][",
    "]: ",
    "![",
    "<",
    ">",
    "</",
    "<br>",
    "<!--",
    "-->",
    "|",
    "|-|-|",
    "- ",
    "1. ",
    "&#58;",
    "&amp;",
    "\\",
    "https://a.b/",
    "javascript:",
    "data:image/png;base64,AAAA",
    "\u{fdd0}",
];

/// A piece of a text, and the letters and digits of it that every output shows.
type Piece = (&'static str, &'static str);

/// The blocks in short: the kind, a bar, and the text with its marks in braces.
fn shown(documentation: &Documentation) -> Vec<String> {
    documentation.blocks.iter().map(block).collect()
}

fn block(block: &Block) -> String {
    match block {
        Block::Text { kind, runs: content } => {
            let kind = match kind {
                TextKind::Paragraph => "p".to_owned(),
                TextKind::Heading { level, anchor: None, listed: false } => format!("h{level}"),
                TextKind::Quote => "quote".to_owned(),
                TextKind::Code => "code".to_owned(),
                TextKind::ListItem { level, number: None } => format!("{level}-"),
                TextKind::ListItem { level, number: Some(number) } => format!("{level}-{number}"),
                TextKind::ListMore { level } => format!("{level}+"),
                TextKind::Heading { .. } => panic!("a listed heading, or one with an anchor: {block:?}"),
            };
            format!("{kind}|{}", runs(content))
        }
        Block::Table(table) => table_text(table),
        Block::Rule => "rule".to_owned(),
        Block::Picture(_) => panic!("a picture: {block:?}"),
    }
}

fn table_text(table: &Table) -> String {
    let align = table.columns.iter().map(|column| match column.align {
        Align::Left => 'l',
        Align::Center => 'c',
        Align::Right => 'r',
    });
    let row = |cells: &Vec<diacraft_report::Cell>| cells.iter().map(|cell| runs(&cell.runs)).collect::<Vec<_>>().join(" ; ");
    let rows = std::iter::once(&table.header).chain(&table.rows).map(row).collect::<Vec<_>>();
    format!("table {}|{}", align.collect::<String>(), rows.join(" / "))
}

fn runs(runs: &[Run]) -> String {
    runs.iter().map(run).collect()
}

fn run(run: &Run) -> String {
    let style = run.style;
    let mut marks: Vec<String> = [(style.bold, "b"), (style.italic, "i"), (style.strike, "s"), (style.code, "c")]
        .into_iter()
        .filter(|(is_set, _)| *is_set)
        .map(|(_, mark)| mark.to_owned())
        .collect();
    if let Some(link) = &run.link {
        let Target::Address(address) = link.target() else { panic!("a link inside the document") };
        marks.push(address.to_owned());
    }
    if marks.is_empty() { run.text.clone() } else { format!("{{{}: {}}}", marks.join(","), run.text) }
}

/// The text of a block, with no mark.
fn letters(block: &Block) -> String {
    let text = |runs: &[Run]| runs.iter().map(|run| run.text.as_str()).collect::<String>();
    match block {
        Block::Text { runs, .. } => text(runs),
        Block::Table(table) => table.header.iter().chain(table.rows.iter().flatten()).map(|cell| text(&cell.runs)).collect(),
        Block::Picture(_) | Block::Rule => String::new(),
    }
}

fn runs_of(block: &Block) -> Vec<&Run> {
    match block {
        Block::Text { runs, .. } => runs.iter().collect(),
        Block::Table(table) => table.header.iter().chain(table.rows.iter().flatten()).flat_map(|cell| &cell.runs).collect(),
        Block::Picture(_) | Block::Rule => Vec::new(),
    }
}

/// Whether a character that marks the text for the reader is still in a block.
fn block_text_has_marks(block: &Block) -> bool {
    let has_marks = |text: &str| text.contains(['\u{fdd0}', '\u{fdd1}']);
    runs_of(block).iter().any(|run| {
        has_marks(&run.text) || run.link.as_ref().is_some_and(|link| matches!(link.target(), Target::Address(address) if has_marks(address)))
    })
}

fn all_letters(documentation: &Documentation) -> String {
    documentation.blocks.iter().map(letters).collect::<String>().chars().filter(|c| c.is_alphanumeric()).collect()
}

fn check(text: &str, blocks: &[&str]) {
    let read = read(text);
    assert_eq!(shown(&read), blocks, "{text:?}");
    assert!(!read.plain, "{text:?}");
}

#[track_caller]
fn check_plain(text: &str) {
    let read = read(text);
    assert!(read.plain);
    assert!(read.blocks.iter().all(
        |block| matches!(block, Block::Text { kind: TextKind::Paragraph, runs } if runs.len() == 1 && runs[0] == Run::plain(&runs[0].text[..]))
    ));
    let whole = read.blocks.iter().map(letters).collect::<Vec<_>>().join("\n\n");
    assert!(whole == text.trim_matches('\n'), "the text is not whole");
}

// ------------------------------------------------------------------------------------------------------------ what is read

#[test]
fn bm_v48_a_paragraph_of_two_lines_and_a_list_under_it() {
    check("Check the **total**.\nThen:\n\n- sign\n- file", &["p|Check the {b: total}.\nThen:", "0-|sign", "0-|file"]);
}

#[test]
fn bm_v61_a_star_is_a_mark_and_with_a_backslash_a_character() {
    check("2*3*4", &["p|2{i: 3}4"]);
    check("2\\*3\\*4", &["p|2*3*4"]);
}

#[test]
fn bm_r55_every_line_end_inside_a_paragraph_is_a_line_break() {
    check("a\nb  \nc\\\nd\r\ne\rf", &["p|a\nb\nc\nd\ne\nf"]);
    // Two backslashes are one, shown, and the line ends after it.
    check("a\\\\\nb", &["p|a\\\nb"]);
    check("> a\n> b\nc", &["quote|a\nb\nc"]);
    check("- a\n  b", &["0-|a\nb"]);
}

#[test]
fn e13_a_blank_text_gives_no_block() {
    for text in ["", " ", "\n", "\r\n\t \n", "\u{feff}"] {
        assert_eq!(read(text), Documentation::default(), "{text:?}");
    }
    check("<!-- nothing to see -->", &[]);
}

#[test]
fn a_heading_has_its_level_and_no_place_in_the_contents() {
    check("# One\n\n### Three ###\ntext\n\nTwo\n---", &["h1|One", "h3|Three", "p|text", "h2|Two"]);
}

#[test]
fn a_numbered_list_counts_from_its_first_number() {
    check("3. three\n4. four\n9. five", &["0-3|three", "0-4|four", "0-5|five"]);
    check("0. nought\n1. one", &["0-0|nought", "0-1|one"]);
    check("1. a\n2. b\n\ntext\n\n1. c", &["0-1|a", "0-2|b", "p|text", "0-1|c"]);
}

#[test]
fn a_nested_list_has_levels_and_numbers_of_its_own() {
    check("1. a\n   - b\n     1. c\n     2. d\n   - e\n2. f\n   1. g", &["0-1|a", "1-|b", "2-1|c", "2-2|d", "1-|e", "0-2|f", "1-1|g"]);
}

#[test]
fn a_further_paragraph_of_an_item_keeps_the_list_going() {
    check("1. a\n\n   b\n\n2. c", &["0-1|a", "0+|b", "0-2|c"]);
}

#[test]
fn a_block_in_a_list_item_is_a_part_of_its_text() {
    check("- # a\n- b", &["0-|{b: a}", "0-|b"]);
    check("- a\n\n  ```\n  x = 1\n\n  y = 2\n  ```\n- b", &["0-|a\nx = 1\n\ny = 2", "0-|b"]);
    check("-     x = 1", &["0-|{c: x = 1}"]);
}

#[test]
fn a_table_has_a_header_and_a_bold_cell() {
    check("| Step | Who |\n|---|:-:|\n| **sign** | Ana |\n| file |", &["table lc|Step ; Who / {b: sign} ; Ana / file ; "]);
    check("a|b\n-:|-\n`c`|d<br>e", &["table rl|a ; b / {c: c} ; d\ne"]);
}

#[test]
fn code_keeps_its_line_ends_and_its_blanks_and_gets_none() {
    check("    a\n\n      b  \n    c\\\n    d", &["code|a\n\n  b  \nc\\\nd"]);
    check("```rust\nlet a = \"![b](c)\";\n\n  data: 1\n```", &["code|let a = \"![b](c)\";\n\n  data: 1"]);
    check("> ```\n> a\n>\n> b\n> ```", &["code|a\n\nb"]);
}

#[test]
fn marks_inside_a_line_are_read() {
    check("**a *b* ~~c~~** `d  e` ---", &["p|{b: a }{b,i: b}{b:  }{b,s: c} {c: d  e} ---"]);
    check("a\n\n***\n\nb", &["p|a", "rule", "p|b"]);
}

#[test]
fn a_link_in_every_form_goes_to_its_address() {
    check("[a](https://x.y \"t\")", &["p|{https://x.y: a}"]);
    check("[a](<https://x.y/(z>)", &["p|{https://x.y/(z: a}"]);
    check("[a][it] and [It]\n\n[it]: mailto:a@b.c", &["p|{mailto:a@b.c: a} and {mailto:a@b.c: It}"]);
    check("## See [a](ftp://x.y)", &["h2|See {ftp://x.y: a}"]);
    check("<https://x.y>", &["p|{https://x.y: https://x.y}"]);
    check("[a **b**](https://x.y)", &["p|{https://x.y: a }{b,https://x.y: b}"]);
}

// ------------------------------------------------------------------------------------------------------------ what is held back

#[test]
fn bm_v49_a_tag_is_words_an_unsafe_link_is_words_and_a_picture_is_its_text() {
    let text = "See <script>alert(1)</script> [a](javascript:x) [b](https://example.org) ![plan](https://example.org/p.png)";
    let read = read(text);
    assert_eq!(shown(&read), ["p|See <script>alert(1)</script> a {https://example.org: b} plan"]);
    assert_eq!((read.links_dropped, read.pictures, read.plain), (1, 1, false));
    let mut page = String::new();
    write_blocks(&mut page, &read.blocks, Headings::Bold, usize::MAX).unwrap();
    assert!(!page.contains("<script") && !page.contains("<img") && !page.contains("javascript"), "{page}");
}

#[test]
fn e12_an_address_is_judged_after_its_escapes_whatever_its_letter_case() {
    for address in [
        "JaVaScript:x",
        "java\\script:x",
        "javascript\\:x",
        "java\tscript:x",
        "<java\tscript:x>",
        "<ht\ttps://x.y>",
        "vbscript:x",
        "file:///x",
        "//x.y",
        "#a",
        "x",
    ] {
        let read = read(&format!("[a]({address})"));
        let links = read.blocks.iter().filter(|block| matches!(block, Block::Text { runs, .. } if runs.iter().any(|run| run.link.is_some())));
        assert_eq!(links.count(), 0, "{address:?}");
        assert!(all_letters(&read).starts_with('a'), "{address:?}");
    }
    let dropped = read("[a](javascript\\:x) <javascript://x> [**b** c](data:text/html,x)\n\n[d]\n\n[d]: javascript:x");
    assert_eq!(shown(&dropped), ["p|a javascript://x {b: b} c", "p|d"]);
    assert_eq!(dropped.links_dropped, 4);
    check("[a](HTTPS\\://x.y)", &["p|{HTTPS://x.y: a}"]);
}

#[test]
fn bm_r57_a_picture_is_its_text_wherever_it_stands_and_none_is_decoded() {
    let read = read(
        "![a](x) \\![b](https://x.y) `![c](x)` ![d]\n\n[![e](x)](https://x.y) ![](x)\n\n|![f](x)|\n|-|\n\n![g][it] ![h](data:image/png;base64,AAAA) ![i](data\\:,j)\n\n[it]: x",
    );
    assert_eq!(shown(&read), ["p|a !{https://x.y: b} {c: ![c](x)} ![d]", "p|{https://x.y: e}", "table l|f", "p|g h i"]);
    assert_eq!((read.pictures, read.links_dropped), (7, 0));
}

#[test]
fn bm_r57_two_tags_are_read_and_the_others_shown() {
    check("a<br>b<BR/>c<a id=\"x\"></a>d<b>e</b><!-- f -->g", &["p|a\nb\ncd<b>e</b>g"]);
}

#[test]
fn bm_r57_a_comment_hides_itself_and_no_text_beside_it() {
    check("<!-- a --> b\nc", &["p|b\nc"]);
    check("- <!-- a -->b\n- c", &["0-|b", "0-|c"]);
    check("a\n\n<!-- b\n\nc -->\n\nd", &["p|a", "p|d"]);
    // A comment without an end is no comment.
    check("a\n\n<!-- b\n\nc", &["p|a", "p|<!-- b", "p|c"]);
    check("```\n<!-- a --> b\n```", &["code|<!-- a --> b"]);
}

#[test]
fn a_link_too_long_to_keep_counts_as_one_left_out() {
    let read = read(&format!("[a](https://x.y/{})", "z".repeat(9_000)));
    assert_eq!(shown(&read), ["p|a"]);
    assert_eq!(read.links_dropped, 1);
}

// ------------------------------------------------------------------------------------------------------------ the limits

#[test]
fn bm_r60_a_text_of_65_536_characters_is_formatted_and_a_longer_one_is_not() {
    let text = format!("**é**{}", "é".repeat(65_536 - 5));
    assert_eq!(shown(&read(&text)), [format!("p|{{b: é}}{}", "é".repeat(65_536 - 5))]);
    check_plain(&format!("{text}é"));
    // A line end is one character, however it is written.
    assert!(!read(&format!("{}\r\n**b**", "a".repeat(65_536 - 6))).plain);
}

#[test]
fn bm_v51_a_long_text_and_a_deep_quote_are_shown_as_typed() {
    check_plain(&"**ab** cd\n".repeat(7_000));
    check_plain(&format!("{}a **b**", "> ".repeat(40)));
}

#[test]
fn bm_r60_a_text_of_2_000_blocks_is_formatted_and_a_longer_one_is_not() {
    let text = "- a\n".repeat(2_000);
    assert_eq!(read(&text).blocks.len(), 2_000);
    assert!(!read(&text).plain);
    check_plain(&format!("{text}- a"));
    // The lines of a code block are one block.
    check(&format!("```\n{}```", "a\n".repeat(3_000)), &[&format!("code|{}a", "a\n".repeat(2_999))]);
}

#[test]
fn bm_r60_32_levels_of_quotes_and_lists_are_formatted_and_33_are_not() {
    for marks in ["> ".repeat(32), "- ".repeat(32), "1. > - ".repeat(10) + "> > "] {
        let read = read(&format!("{marks}a **b**"));
        assert!(!read.plain, "{marks}");
        assert!(shown(&read).iter().any(|block| block.ends_with("|a {b: b}")), "{marks}");
        check_plain(&format!("{marks}> a **b**"));
    }
    let steps = |count: usize| (0..count).map(|level| format!("{}- **a**\n", "  ".repeat(level))).collect::<String>();
    assert_eq!(shown(&read(&steps(32))).last().map(String::as_str), Some("8-|{b: a}"));
    check_plain(&steps(33));
}

#[test]
fn bm_r60_4_096_table_cells_are_formatted_and_more_are_not() {
    let table = |columns: usize, rows: usize| {
        format!("{}|\n{}|\n{}", "|a".repeat(columns), "|-".repeat(columns), format!("{}|\n", "|b".repeat(columns)).repeat(rows - 1))
    };
    assert!(!read(&table(16, 256)).plain);
    check_plain(&table(16, 257));
    // The cells of every table count together.
    assert!(read(&format!("{}\n{}", table(16, 200), table(16, 57))).plain);
    // The reader makes no more than 63 columns, and says nothing of the others.
    assert!(!read(&table(63, 2)).plain);
    check_plain(&table(64, 2));
}

// ------------------------------------------------------------------------------------------------------------ hostile texts

#[test]
fn a_text_that_would_keep_the_reader_busy_is_shown_as_typed() {
    check_plain(&format!("a{}", "<!--".repeat(16_000)));
    check_plain(&format!("{}\n{}|\n{}", "|".repeat(64), "|-".repeat(63), "|\n".repeat(30_000)));
}

#[test]
fn hostile_texts_of_65_536_characters_end_and_keep_their_letters() {
    let fill = |piece: &str| piece.repeat(65_536 / piece.chars().count());
    for piece in [
        "[", "![", "[a](", "[a][", "`", "`a", "<", "*a", "a**b", "_a*b~~", "> ", "- a\n", "#\n", "\\", "&", "a\n", "    a\n", "|\n", "[a]: b\n",
        "a@b<",
    ] {
        let text = fill(piece);
        let shown = read(&text);
        let expected = text.chars().filter(|c| c.is_alphanumeric()).count();
        // A definition of a link is a mark, and shows nothing.
        assert_eq!(all_letters(&shown).chars().count(), if piece == "[a]: b\n" { 0 } else { expected }, "{piece:?}");
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn every_letter_that_is_no_mark_is_shown(pieces in vec(select(&PIECES[..]), 0..150)) {
        // Three backticks or tildes at the start of a line would make the words after them the name of a language.
        let mut text = pieces.iter().map(|piece| piece.0).collect::<String>();
        for (fence, mark) in [("```", "``"), ("~~~", "~~")] {
            while text.contains(fence) {
                text = text.replace(fence, mark);
            }
        }
        let expected: String = pieces.iter().map(|piece| piece.1).collect();
        assert_eq!(all_letters(&read(&text)), expected, "{text:?}");
    }

    #[test]
    fn no_text_gives_an_unsafe_link_or_a_block_a_report_refuses(
        text in prop_oneof![vec(select(&HOSTILE[..]), 0..200).prop_map(|pieces| pieces.concat()), any::<String>()]
    ) {
        let read = read(&text);
        let mut report = diacraft_report::Report::default();
        for block in &read.blocks {
            assert!(!block_text_has_marks(block), "{text:?}");
            for run in runs_of(block) {
                if let Some(Target::Address(address)) = run.link.as_ref().map(Link::target) {
                    assert_eq!(Link::address(address).as_ref(), run.link.as_ref(), "{text:?}");
                }
            }
            report.push(block.clone()).unwrap();
        }
    }
}
