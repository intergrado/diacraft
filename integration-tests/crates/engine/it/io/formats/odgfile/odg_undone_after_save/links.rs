//! The links of a text: a save that takes one out of the file keeps nothing of it there, and the drawing has it still for an undo.

use super::*;
use crate::io::formats::odgfile::odg_table_join::set_text as type_in;
use crate::io::formats::odgfile::odg_table_words::{one_table, paragraph, table};
use crate::support::odg_build::{Drawing, GR1, content_of};

const LINK: &str = "text:a";

/// The styles of the letters of a link: red, green, and those that a link names itself.
const LETTERS: &str = concat!(
    r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#cc0000"/></style:style>"##,
    r##"<style:style style:name="T2" style:family="text"><style:text-properties fo:color="#00aa00"/></style:style>"##,
    r##"<style:style style:name="T5" style:family="text"><style:text-properties fo:color="#000080"/></style:style>"##,
    r##"<style:style style:name="T6" style:family="text"><style:text-properties fo:color="#800000"/></style:style>"##,
);

/// A link to the page `page` round `words`, with the attributes `more`.
fn link(page: &str, more: &str, words: &str) -> String {
    format!(r#"<text:a xlink:type="simple" xlink:href="https://example.org/{page}"{more}>{words}</text:a>"#)
}

/// A drawing of one box that holds `words`.
fn drawing(words: &str) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto = format!("{GR1}{LETTERS}");
    drawing.page(&a_box("A", 3, words))
}

/// The box holds `text` in place of its characters from `start` to before `end`.
fn typed(start: usize, end: usize, text: &str) -> (&'static str, Value) {
    ("shape.set_text", json!({ "id": 1, "text": text, "start": start, "end": end }))
}

/// The `content.xml` of `file` with a plain space for each counted one, which the writer puts after a link.
fn with_spaces(file: &[u8]) -> String {
    content_of(file).replace("<text:s/>", " ")
}

fn emptied() -> (&'static str, Value) {
    ("shape.set_text", json!({ "id": 1, "text": "" }))
}

/// The words of the link are others, and so are all the words of the box, or it has none.
#[test]
fn a_link_stands_round_its_old_words_again() {
    let words = format!("<text:p>See {} for more</text:p>", link("a", "", "the page"));
    let file = drawing(&words).bytes();
    for edit in [typed(4, 12, "chapter two"), typed(0, 21, "Nothing of it"), typed(4, 12, "the book"), typed(4, 13, ""), typed(9, 21, ""), emptied()]
    {
        let back = with_spaces(&comes_back(&edit.1.to_string(), &file, LINK, &edit));
        assert!(back.contains(&words), "{}: {back}", edit.1);
    }
}

/// Two links of a paragraph, one of which stays, and links in two paragraphs, which one line break less makes one.
#[test]
fn each_link_of_a_text_comes_back_to_its_own_words() {
    let two = format!("<text:p>See {} or {} for more</text:p>", link("a", "", "the page"), link("b", "", "the book"));
    let file = drawing(&two).bytes();
    for edit in [typed(4, 12, "chapter two"), typed(16, 24, "chapter two"), typed(4, 24, "none"), typed(0, 33, "Nothing"), emptied()] {
        let back = with_spaces(&comes_back(&edit.1.to_string(), &file, LINK, &edit));
        assert!(back.contains(&two), "{}: {back}", edit.1);
    }
    let lines = format!("<text:p>See {}</text:p><text:p>{} too</text:p>", link("a", "", "the page"), link("b", "", "the book"));
    let file = drawing(&lines).bytes();
    for edit in [typed(4, 12, "it"), typed(13, 21, "it"), typed(4, 21, "it"), emptied()] {
        let back = with_spaces(&comes_back(&edit.1.to_string(), &file, LINK, &edit));
        assert!(back.contains(&lines), "{}: {back}", edit.1);
    }
}

/// A link has the styles that it names, and stands round all the spans of its words.
#[test]
fn a_link_comes_back_with_its_styles_and_round_its_spans() {
    let spans = r#"<text:span text:style-name="T1">the </text:span><text:span text:style-name="T2">page</text:span>"#;
    let named = r#" text:style-name="T5" text:visited-style-name="T6" office:name="first" office:target-frame-name="_blank" xlink:show="new""#;
    for (what, words) in [
        ("two spans", link("a", "", spans)),
        ("styles of its own", link("a", named, "the page")),
        ("an address with signs", link("a?x=1&amp;y=%20&quot;", "", "the page")),
    ] {
        let words = format!("<text:p>See {words} for more</text:p>");
        for edit in [typed(4, 12, "chapter two"), typed(0, 21, "Nothing of it"), emptied()] {
            let back = with_spaces(&comes_back(&format!("{what}, {}", edit.1), &drawing(&words).bytes(), LINK, &edit));
            let name = |style: &str| format!(r#"text:style-name="{style}""#);
            assert_eq!(back.contains(&name("T5")), words.contains(&name("T5")), "{what}: {back}");
        }
    }
}

/// A link in a list, whose line stays in the list.
#[test]
fn a_link_in_a_list_comes_back_in_its_line() {
    let list =
        format!("<text:list text:style-name=\"L1\"><text:list-item><text:p>See {}</text:p></text:list-item></text:list>", link("a", "", "the page"));
    let style = r#"<text:list-style style:name="L1"><text:list-level-style-bullet text:level="1" text:bullet-char="●"/></text:list-style>"#;
    let mut drawing = drawing(&list);
    drawing.auto.push_str(style);
    for edit in [typed(4, 12, "chapter two"), typed(0, 12, "Nothing of it")] {
        let back = with_spaces(&comes_back(&edit.1.to_string(), &drawing.bytes(), LINK, &edit));
        assert_eq!(back.matches("<text:list ").count(), 1, "{back}");
    }
}

#[test]
fn a_link_in_a_cell_of_a_table_comes_back() {
    let linked = format!("See {}", link("a", "", "the page"));
    let file = one_table(&table([&paragraph(&linked), &paragraph("b1"), &paragraph("a2"), &paragraph("b2")])).bytes();
    for typed in ["Nothing of it", ""] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", &file);
        s.open_tables();
        type_in(&mut s, "T", (0, 0), typed);
        save(&mut s);
        assert!(!content_of(&dir.read("a.odg")).contains("<text:a "), "{typed:?}");
        run(&mut s, "edit.undo", json!({}));
        let back = saved(&mut s, &dir, "the undo");
        // (The save may say the look of the letters on a span.)
        let said = |file: &[u8]| {
            let links = Parts::of(file).content;
            outermost(&links, LINK).into_iter().map(|el| (attr(el, "xlink:href").map(str::to_owned), words(el))).collect::<Vec<_>>()
        };
        assert_eq!(said(&back), said(&file), "{typed:?}: {}", content_of(&back));
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The file binds the prefix of the addresses on the paragraph alone, and another element binds it to something else.
#[test]
fn a_link_that_comes_back_says_the_namespace_of_its_attributes() {
    let words = format!("<text:p>See {} for more</text:p>", link("a", r#" xmlns:other="urn:example:one" other:mark="1""#, "the page"));
    let beside = a_box("B", 9, r#"<text:p>See <text:span xmlns:other="urn:example:two" other:mark="2">it</text:span></text:p>"#);
    let mut file = drawing(&words);
    file = file.page(&beside);
    // (The first edit leaves the link in the file, round other words, and the second takes it out.)
    for edit in [typed(4, 12, "chapter two"), typed(0, 21, "Nothing of it")] {
        let back = with_spaces(&comes_back("a prefix of its own", &file.bytes(), LINK, &edit));
        assert!(back.contains(r#"xmlns:other="urn:example:one""#), "{}: {back}", edit.1);
    }
}
