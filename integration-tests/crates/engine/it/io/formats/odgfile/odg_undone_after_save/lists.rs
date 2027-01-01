//! The lists of a text: the style of a list says more than the cells of its lines do.

use diacraft_engine::ClipboardOffer;

use super::*;
use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::pictures::pictures::real_png;
use crate::support::odg_build::{Drawing, GR1, content_of, open_drawing, part_bytes};

/// A style for the letters of a mark.
const RED: &str = r##"<style:style style:name="T9" style:family="text"><style:text-properties fo:color="#cc0000"/></style:style>"##;
const LIST: &str = "text:list";

/// The style of a list with a green bullet at each of `levels` levels.
fn dots(name: &str, levels: u32) -> String {
    let level = |at: u32| {
        format!(
            r##"<text:list-level-style-bullet text:level="{at}" text:style-name="T9" text:bullet-char="●"><style:list-level-properties text:space-before="0.{at}cm" text:min-label-width="0.6cm"/><style:text-properties fo:color="#00aa00"/></text:list-level-style-bullet>"##
        )
    };
    style(name, &(1..=levels).map(level).collect::<String>())
}

/// The style of a list with numbers in brackets, from 3.
fn numbers(name: &str) -> String {
    style(
        name,
        r##"<text:list-level-style-number text:level="1" text:style-name="T9" style:num-format="1" style:num-prefix="(" style:num-suffix=")" text:start-value="3"><style:list-level-properties text:min-label-width="0.6cm"/><style:text-properties fo:color="#00aa00"/></text:list-level-style-number>"##,
    )
}

fn style(name: &str, levels: &str) -> String {
    format!(r#"<text:list-style style:name="{name}">{levels}</text:list-style>"#)
}

fn list(style: &str, items: &[&str]) -> String {
    let items: String = items.iter().map(|words| format!("<text:list-item><text:p>{words}</text:p></text:list-item>")).collect();
    format!(r#"<text:list text:style-name="{style}">{items}</text:list>"#)
}

/// A drawing with the automatic styles `styles` whose page holds `shapes`.
fn drawing(styles: &str, shapes: &str) -> Drawing {
    let mut drawing = Drawing::new();
    drawing.auto = format!("{GR1}{RED}{styles}");
    drawing.page(shapes)
}

/// A drawing of one box, `A`, with a list of two green bullets.
fn green() -> Drawing {
    drawing(&dots("L1", 1), &a_box("A", 3, &list("L1", &["Lighthouse", "Pier"])))
}

fn delete(id: u32) -> (&'static str, Value) {
    ("shape.delete", json!({ "ids": [id] }))
}

#[test]
fn a_box_with_a_list_comes_back_with_the_list_style_it_had() {
    let one = drawing(&dots("L1", 1), &a_box("A", 3, &list("L1", &["Lighthouse"]))).bytes();
    let back = content_of(&comes_back("a bullet", &one, LIST, &delete(1)));
    assert!(back.contains(&dots("L1", 1)), "under its own name, with the same children and attributes: {back}");
    for (what, styles, words) in [
        ("numbers", numbers("L1"), list("L1", &["Lighthouse", "Pier"])),
        ("an item with a number of its own", numbers("L1"), list("L1", &["Lighthouse"]).replace("<text:list-item>", r#"<text:list-item text:start-value="7">"#)),
        (
            "three levels",
            dots("L1", 3),
            r#"<text:list text:style-name="L1"><text:list-item><text:p>Coast</text:p><text:list><text:list-item><text:p>Harbour</text:p><text:list><text:list-item><text:p>Pier</text:p></text:list-item></text:list></text:list-item></text:list></text:list-item></text:list>"#.to_owned(),
        ),
        ("a list among paragraphs", dots("L1", 1), format!("<text:p>Coast</text:p>{}<text:p>Sea</text:p>", list("L1", &["Pier"]))),
    ] {
        comes_back(what, &drawing(&styles, &a_box("A", 3, &words)).bytes(), LIST, &delete(1));
    }
}

/// The picture of a mark is a part of the package.
#[test]
fn a_list_with_a_picture_for_its_mark_comes_back_with_the_picture() {
    let mark = r#"<text:list-level-style-image text:level="1" xlink:href="Pictures/mark.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"><style:list-level-properties style:vertical-pos="middle" style:vertical-rel="line" fo:width="0.3cm" fo:height="0.3cm"/></text:list-level-style-image>"#;
    let png = real_png(4, 4);
    let file = drawing(&style("L1", mark), &a_box("A", 3, &list("L1", &["Lighthouse"]))).file("Pictures/mark.png", &png).bytes();
    let back = comes_back("a picture", &file, LIST, &delete(1));
    assert_eq!(part_bytes(&back, "Pictures/mark.png"), Some(png));
}

/// Two boxes have one style between them, and one box has a style of `office:styles`: the style is in the file all the time, once.
#[test]
fn a_list_style_that_stays_in_the_file_is_named_again() {
    let two = a_box("A", 3, &list("L1", &["Lighthouse"])) + &a_box("B", 9, &list("L1", &["Pier"]));
    let back = content_of(&comes_back("two boxes", &drawing(&dots("L1", 1), &two).bytes(), LIST, &delete(1)));
    assert_eq!(back.matches("<text:list-style ").count(), 1, "{back}");

    let common = dots("Dots", 1).replace(r#" text:style-name="T9""#, "");
    let file = drawing("", &a_box("A", 3, &list("Dots", &["Lighthouse", "Pier"]))).common(&common).bytes();
    let back = content_of(&comes_back("a common style", &file, LIST, &delete(1)));
    assert!(back.contains(r#"text:style-name="Dots""#) && !back.contains("<text:list-style "), "{back}");
}

#[test]
fn a_table_comes_back_with_the_list_in_its_cell() {
    let cells = r##"<style:style style:name="co1" style:family="table-column"><style:table-column-properties style:column-width="4cm"/></style:style><style:style style:name="ro1" style:family="table-row"><style:table-row-properties style:row-height="2cm"/></style:style>"##;
    let table = format!(
        r#"<draw:frame draw:style-name="gr1" draw:name="A" svg:width="4cm" svg:height="2cm" svg:x="3cm" svg:y="3cm"><table:table xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0"><table:table-column table:style-name="co1"/><table:table-row table:style-name="ro1"><table:table-cell>{}</table:table-cell></table:table-row></table:table></draw:frame>"#,
        list("L1", &["Lighthouse", "Pier"])
    );
    for styles in [dots("L1", 1), numbers("L1")] {
        comes_back("a cell", &drawing(&(styles + cells), &table).bytes(), LIST, &delete(1));
    }
}

/// Cut and Paste are another way to take a box away and to have it back.
#[test]
fn a_box_that_was_cut_is_pasted_with_its_list() {
    let first = Parts::of(&green().bytes()).said(LIST);
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &green());
    run(&mut s, "edit.cut", json!({ "ids": [1] }));
    assert!(!content_of(&saved(&mut s, &dir, "cut")).contains("text:list"));
    run(&mut s, "edit.paste", json!({}));
    let bytes = saved(&mut s, &dir, "pasted");
    assert_eq!(Parts::of(&bytes).said(LIST), first, "{}", content_of(&bytes));
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A copy has the list of what it is a copy of, and names the same style.
#[test]
fn a_copy_has_the_list_style_of_its_original() {
    for styles in [dots("L1", 1), numbers("L1")] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(&styles, &a_box("A", 3, &list("L1", &["Lighthouse", "Pier"]))));
        let first = Parts::of(&dir.read("a.odg")).said(LIST);
        run(&mut s, "shape.duplicate", json!({ "ids": [1] }));
        let bytes = saved(&mut s, &dir, "a copy");
        let content = content_of(&bytes);
        assert_eq!(Parts::of(&bytes).said(LIST), [&first[..], &first[..]].concat(), "{content}");
        assert_eq!(content.matches("<text:list-style ").count(), 1, "{content}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

/// The shapes of a background page are in `styles.xml`, whose names lead to styles there.
#[test]
fn a_copy_on_a_background_page_names_a_list_style_of_its_part() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &green().page(&a_box("B", 3, "<text:p>Sea</text:p>")));
    let first = Parts::of(&dir.read("a.odg")).said(LIST);
    let second = s.document().unwrap().pages.get(1).unwrap().id;
    run(&mut s, "page.type", json!({ "page": second, "type": "background" }));
    save(&mut s);
    run(&mut s, "edit.copy", json!({ "ids": [1] }));
    run(&mut s, "edit.paste", json!({ "page": second }));
    let bytes = saved(&mut s, &dir, "on the background page");
    let styles = part_of(&bytes, "styles.xml");
    assert!(styles.contains("Lighthouse"), "{styles}");
    assert_eq!(Parts::of(&bytes).said(LIST), [&first[..], &first[..]].concat(), "{styles}");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// Gives a copy of the box in `file` the format `change`, before the copy is first saved and after it, and gives each time what the two lists of the file say, and the file: the first box keeps the list
/// it had.
#[track_caller]
fn changed_copies(file: &[u8], change: &Value) -> Vec<(Vec<String>, String)> {
    let first = Parts::of(file).said(LIST);
    let mut files = Vec::new();
    for is_saved_first in [false, true] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.odg", file);
        let copy = run(&mut s, "shape.duplicate", json!({ "ids": [1] }))["ids"][0].clone();
        if is_saved_first {
            save(&mut s);
        }
        let mut format = change.clone();
        format["ids"] = json!([copy]);
        run(&mut s, "text.format", format);
        save(&mut s);
        let bytes = dir.read("a.odg");
        let (said, content) = (Parts::of(&bytes).said(LIST), content_of(&bytes));
        assert_eq!(said.first(), first.first(), "{change}, saved first: {is_saved_first}: {content}");
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
        files.push((said, content));
    }
    files
}

/// The mark of a copy is another, or none: the first box keeps the mark it had.
#[test]
fn a_copy_that_is_given_another_mark_leaves_the_first_box_as_it_was() {
    for change in [json!({ "bullet": 2 }), json!({ "bullet_size": 80 })] {
        for (said, content) in changed_copies(&green().bytes(), &change) {
            assert!(said.len() == 2 && said[0] != said[1], "{change}: {content}");
        }
    }
    for (said, content) in changed_copies(&green().bytes(), &json!({ "bullet": 0 })) {
        assert_eq!(said.len(), 1, "{content}");
    }
}

/// The indents and the alignment of the lines are their paragraphs': the copy stands in the list still, which has the colour of its marks and its numbers.
#[test]
fn a_copy_whose_lines_are_moved_stays_in_the_list() {
    let numbered = drawing(&numbers("L1"), &a_box("A", 3, &list("L1", &["Lighthouse", "Pier"])));
    for file in [green().bytes(), numbered.bytes()] {
        for (change, says) in [
            (json!({ "indent": "increase" }), "fo:margin-left"),
            (json!({ "ind_left": 1.0 }), "fo:margin-left"),
            (json!({ "align": "right" }), "fo:text-align"),
        ] {
            for (said, content) in changed_copies(&file, &change) {
                assert!(said.len() == 2 && said[0] == said[1], "{change}: {content}");
                assert!(content.contains(says), "{change}: {content}");
            }
        }
    }
}

/// Another drawing has nothing of the first one's file. The copy takes no style of that drawing for its own by the name alone.
#[test]
fn a_copy_in_another_drawing_says_what_its_cells_say() {
    let dir = Dir::new();
    let mut first = open_drawing(&dir, &green());
    run(&mut first, "edit.copy", json!({ "ids": [1] }));
    let other = drawing(&numbers("L1"), &a_box("B", 9, &list("L1", &["Sea"])));
    let there = Dir::new();
    let mut s = open_drawing(&there, &other);
    let own = Parts::of(&other.bytes()).said(LIST);
    s.receive_clipboard(ClipboardOffer::Shapes(&fragment_of(&first))).unwrap();
    run(&mut s, "edit.paste", json!({}));
    save(&mut s);
    let bytes = there.read("a.odg");
    let (content, said) = (content_of(&bytes), Parts::of(&bytes).said(LIST));
    assert_eq!((said.len(), said.first()), (2, own.first()), "{content}");
    assert!(said[1].contains("text:bullet-char=●") && !said[1].contains("num-format"), "{content}");
    assert_saves_again_as_no_edit(&there, &mut s, "a.odg");
}
