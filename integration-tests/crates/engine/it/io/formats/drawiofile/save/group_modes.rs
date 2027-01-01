//! A group that hides its own figure, saved as a draw.io file (vector V127):
//! its cell is a `group;` with no fill or line, its words stay in the file hidden, its members keep their places, and it is counted once when it has an
//! outline.

use diacraft_doc::{Document, Value};
use diacraft_engine::draw::shape_corners;
use diacraft_engine::drawiofile::written::words;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use crate::io::formats::drawiofile::drawio_save_group_1d::{connected, counted, glue};
use crate::io::formats::drawiofile::drawio_save_shapes::{attr, box_geometry, boxed, cell, key_of, letter, one_page, rect, reopen, save};
use crate::io::formats::drawiofile::save::group_line_glue::line;

const HIDDEN: &str = "drawio_write_group_figure_hidden";

/// The members of a group 3 by 3 in, in the group's frame.
fn with_members(group: ShapeBuilder) -> ShapeBuilder {
    group.child(rect(2, 0.8, 0.8, 1.0, 1.0)).child(rect(3, 2.2, 2.2, 1.0, 1.0))
}

/// A group 3 by 3 in about (4, 4), filled and lined, with two members.
fn framed() -> ShapeBuilder {
    with_members(box_geometry(boxed(1, 4.0, 4.0, 3.0, 3.0).group(), 3.0, 3.0))
}

fn mode(shape: ShapeBuilder, mode: u32) -> ShapeBuilder {
    shape.cell("DisplayMode", &mode.to_string())
}

/// The `mxGeometry` of cell `id`.
fn geometry(xml: &str, id: &str) -> String {
    let element = cell(xml, id);
    let at = element.find("<mxGeometry").unwrap_or_else(|| panic!("no geometry: {element}"));
    let end = element[at..].find("/>").expect("the geometry ends") + at;
    element[at..end].to_owned()
}

/// Holds cell `s1` of the saved text to a `group;` with no fill, no line and no front cell, its members after it.
fn assert_bare_group(xml: &str) {
    assert!(cell(xml, "s1").contains("group;"), "a group cell: {xml}");
    for key in ["fillColor", "strokeColor"] {
        assert_eq!(key_of(xml, "s1", key), None, "{key} is not written: {}", cell(xml, "s1"));
    }
    assert!(!xml.contains(r#"id="s1_front""#), "no front cell: {xml}");
    for id in ["s2", "s3"] {
        assert!(cell(xml, id).contains(r#"parent="s1""#), "{id} is a member: {xml}");
    }
}

/// The group keeps its words hidden, has no fill or line, and is counted once, in words.
#[test]
fn v127_a_group_that_hides_its_figure_is_a_bare_group_with_its_words_hidden() {
    let doc = one_page(letter().shape(mode(framed().text("Frame"), 0)));
    let (xml, saved) = save(&doc);
    assert_bare_group(&xml);
    assert_eq!(attr(cell(&xml, "s1"), "value").as_deref(), Some("Frame"), "{xml}");
    assert_eq!(key_of(&xml, "s1", "noLabel").as_deref(), Some("1"), "{xml}");
    assert_eq!(counted(&doc, HIDDEN), 1);
    assert!(words(&saved.written).contains(&"1 group was saved without its own figure, which it hides.".to_owned()), "{:?}", words(&saved.written));
    // The place of the group and of its members is that of the same group drawn in front.
    let (shown, _) = save(&one_page(letter().shape(framed().text("Frame"))));
    for id in ["s1", "s2", "s3"] {
        assert_eq!(geometry(&xml, id), geometry(&shown, id), "{id}");
    }
}

/// The group's outline and `DisplayMode` come from its master.
#[test]
fn an_inherited_display_mode_of_nought_hides_the_figure_too() {
    let master = MasterBuilder::new().shape(mode(box_geometry(boxed(1, 1.5, 1.5, 3.0, 3.0).group(), 3.0, 3.0), 0));
    let instance = with_members(boxed(1, 4.0, 4.0, 3.0, 3.0).group().master(1).text("Frame"));
    let doc = DocBuilder::new().master(1, master).page(1, letter().shape(instance)).build();
    let (xml, _) = save(&doc);
    assert_bare_group(&xml);
    assert_eq!(key_of(&xml, "s1", "noLabel").as_deref(), Some("1"), "{xml}");
    assert_eq!(counted(&doc, HIDDEN), 1);
}

/// A group that shows its figure, behind its members or in front of them, is written as before, and counted with nothing.
#[test]
fn a_group_drawn_behind_or_in_front_keeps_its_figure() {
    let behind = one_page(letter().shape(mode(framed().text("Frame"), 1)));
    let (xml, _) = save(&behind);
    assert!(key_of(&xml, "s1", "fillColor").is_some(), "{xml}");
    assert!(!xml.contains(r#"id="s1_front""#), "{xml}");
    assert_eq!(counted(&behind, HIDDEN), 0);
    let front = one_page(letter().shape(mode(framed().text("Frame"), 2)));
    let (xml, _) = save(&front);
    assert!(key_of(&xml, "s1_front", "fillColor").is_some(), "{xml}");
    assert_eq!(counted(&front, HIDDEN), 0);
}

/// With no outline there is nothing to lose, and with no words there is no `value` and no `noLabel`.
#[test]
fn a_hidden_group_with_no_outline_or_no_words() {
    let no_outline = one_page(letter().shape(mode(with_members(boxed(1, 4.0, 4.0, 3.0, 3.0).group()).text("Frame"), 0)));
    let (xml, _) = save(&no_outline);
    assert_bare_group(&xml);
    assert_eq!(key_of(&xml, "s1", "noLabel").as_deref(), Some("1"), "{xml}");
    assert_eq!(counted(&no_outline, HIDDEN), 0);

    let no_words = one_page(letter().shape(mode(framed(), 0)));
    let (xml, _) = save(&no_words);
    assert_bare_group(&xml);
    assert_eq!(attr(cell(&xml, "s1"), "value").unwrap_or_default(), "", "{xml}");
    assert_eq!(key_of(&xml, "s1", "noLabel"), None, "{xml}");
    assert_eq!(counted(&no_words, HIDDEN), 1);
}

/// A shape with no members that hides its figure keeps today's way: it is its own outline, and counted with nothing.
#[test]
fn a_hidden_group_with_no_members_is_written_as_before() {
    let doc = one_page(letter().shape(mode(box_geometry(boxed(1, 4.0, 4.0, 3.0, 3.0).group(), 3.0, 3.0), 0)));
    let (xml, _) = save(&doc);
    assert!(key_of(&xml, "s1", "fillColor").is_some(), "{xml}");
    assert_eq!(counted(&doc, HIDDEN), 0);
}

/// Two hidden groups are told in the plural.
#[test]
fn two_hidden_groups_are_counted_together() {
    let other = with_members_from(boxed(11, 4.0, 8.0, 3.0, 3.0).group(), 12);
    let doc = one_page(letter().shape(mode(framed(), 0)).shape(mode(box_geometry(other, 3.0, 3.0), 0)));
    let (_, saved) = save(&doc);
    assert!(
        words(&saved.written).contains(&"2 groups were saved without their own figure, which they hide.".to_owned()),
        "{:?}",
        words(&saved.written)
    );
}

/// Two members of ids from `first`, for a second group of a page.
fn with_members_from(group: ShapeBuilder, first: u32) -> ShapeBuilder {
    group.child(rect(first, 0.8, 0.8, 1.0, 1.0)).child(rect(first + 1, 2.2, 2.2, 1.0, 1.0))
}

/// A connector glued to a hidden group keeps its glue.
#[test]
fn glue_to_a_hidden_group_is_kept() {
    let page: PageBuilder = letter().shape(mode(framed(), 0)).shape(line(5, (1.0, 1.0), (4.0, 4.0)));
    let doc = connected(one_page(page), vec![glue(5, "EndX", 1, 3)]);
    let (xml, _) = save(&doc);
    assert!(cell(&xml, "s5").contains(r#"target="s1""#), "{xml}");
    assert_eq!(counted(&doc, "drawio_write_glue_dropped"), 0);
}

/// The corners of the members of the first group of the page, in drawing order.
fn member_corners(doc: &Document) -> Vec<[(f64, f64); 4]> {
    let page = doc.first_foreground_page().expect("a page");
    let group = page.shapes.get(0).expect("the group");
    group.children.iter().map(|member| shape_corners(doc, page.id, member.id).expect("the member")).collect()
}

/// Opened again, the members stand where they stood, and the group hides nothing it did not hide: it has no figure to show.
#[test]
fn the_members_of_a_hidden_group_stand_where_they_stood_after_a_reopen() {
    let doc = one_page(letter().shape(mode(framed().text("Frame"), 0)));
    let (xml, _) = save(&doc);
    let back = reopen(&xml);
    let (before, after) = (member_corners(&doc), member_corners(&back));
    assert_eq!(before.len(), 2);
    assert_eq!(after.len(), 2);
    for (a, b) in before.iter().flatten().zip(after.iter().flatten()) {
        assert!((a.0 - b.0).abs() < 0.01 && (a.1 - b.1).abs() < 0.01, "{a:?} {b:?}");
    }
    let group = back.first_foreground_page().expect("a page").shapes.get(0).cloned().expect("the group");
    let held = |name: &str| group.sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    assert_eq!(held("HideText"), Some(1.0));
    assert!(!group.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry"), "no figure: {:?}", group.sheet.sections);
    let (again, _) = save(&back);
    assert_eq!(key_of(&again, "s1", "fillColor"), None, "{again}");
}
