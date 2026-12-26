//! The empty lines an HTML label ends with: draw.io counts a line feed at the end of a label, and an empty last block, as one
//! more line. The model's text adds no line for a last line feed, so a text that ends in an empty line ends in one more line feed.

use crate::model::mapping_vectors::shapes_model::{only, read_cells};
use crate::model::text_vectors::{labelled, text};

/// A break inside a paragraph.
const BR: &str = "\u{2028}";

/// The value as the attribute holds it, the keys, how many lines draw.io shows and the line its words are on.
const V31: [(&str, &str, usize, usize); 17] = [
    ("word", "html=1;", 1, 1),
    ("word&#xa;", "html=1;", 2, 1),
    ("&#xa;word", "html=1;", 2, 2),
    ("&#xa;word&#xa;", "html=1;", 3, 2),
    ("word&#xa;&#xa;", "html=1;", 3, 1),
    ("&lt;div&gt;word&lt;/div&gt;&#xa;", "html=1;", 2, 1),
    ("&lt;div&gt;word&lt;br&gt;&lt;/div&gt;&#xa;", "html=1;", 2, 1),
    ("word&lt;div&gt;&lt;br&gt;&lt;/div&gt;", "html=1;", 2, 1),
    ("&lt;br&gt;word", "html=1;", 2, 2),
    ("&lt;div&gt;&lt;br&gt;&lt;/div&gt;word", "html=1;", 2, 2),
    ("&lt;b&gt;word&lt;/b&gt;&lt;br&gt;", "html=1;", 1, 1),
    ("word&lt;br&gt;&lt;br&gt;", "html=1;", 2, 1),
    ("word&#xa;", "html=1;nl2Br=0;", 2, 1),
    ("&#xa;word", "html=1;nl2Br=0;", 1, 1),
    ("&#xa;word&#xa;", "html=1;nl2Br=0;", 2, 1),
    ("word&#xa;", "", 2, 1),
    ("&#xa;word", "", 2, 2),
];

fn read(style: &str, value: &str) -> String {
    text(&only(&read_cells(&labelled("2", style, value, 0.0, 0.0, 80.0, 80.0))))
}

/// The lines DiaCraft draws of a text: paragraphs by line feed, the last one adding none, and each break inside one a line more, also a break that ends it.
fn drawn(text: &str) -> usize {
    text.strip_suffix('\n').unwrap_or(text).split('\n').map(|para| 1 + para.matches(BR).count()).sum()
}

/// The line, from 1, that holds the words.
fn line_of_words(text: &str) -> usize {
    let lines = text.strip_suffix('\n').unwrap_or(text).split('\n').flat_map(|para| para.split(BR));
    lines.enumerate().find(|(_, line)| line.contains("word")).map_or(0, |(at, _)| at + 1)
}

#[test]
fn v31_a_label_has_the_lines_that_draw_io_shows() {
    for (value, keys, lines, words_on) in V31 {
        let got = read(keys, value);
        assert_eq!((drawn(&got), line_of_words(&got)), (lines, words_on), "{value} {keys}: {got:?}");
    }
}

#[test]
fn a_text_that_ends_in_an_empty_line_ends_in_one_line_feed_more() {
    for keys in ["html=1;", ""] {
        assert_eq!(read(keys, "word&#xa;"), "word\n\n", "{keys}");
    }
    assert_eq!(read("html=1;", "word&#xa; "), "word", "white space after the line feed ends the value");
}

#[test]
fn an_empty_line_before_the_end_of_a_block_is_drawn() {
    // The block, escaped as the attribute holds it, and the lines draw.io shows of it; a word stands before it, then after it.
    let blocks = [
        ("&lt;div&gt;a&lt;br&gt;&lt;/div&gt;", 1),
        ("&lt;div&gt;a&lt;br&gt;&lt;br&gt;&lt;/div&gt;", 2),
        ("&lt;div&gt;a&lt;br&gt;&lt;br&gt;&lt;br&gt;&lt;/div&gt;", 3),
        ("&lt;div&gt;&lt;br&gt;&lt;/div&gt;", 1),
    ];
    for (block, shown) in blocks {
        for value in [format!("{block}word"), format!("word{block}")] {
            let got = read("html=1;", &value);
            assert_eq!(drawn(&got), shown + 1, "{value}: {got:?}");
        }
    }
}
