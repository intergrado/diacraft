//! The links of a group to a style sheet (as a shape's): a group whose three links name one style sheet has an automatic style of its own that names the sheet as
//! its parent and sets nothing, so that a group that draws a figure of its own follows the theme when the file is opened again. A new group, and a group of the file whose links change.

use std::sync::Arc;

use diacraft_doc::{Links, Shape, ShapeType};
use diacraft_odg::{Limits, read};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, custom, open, open_bytes, part, real};
use crate::write::shapes::write_groups::{group, member};
use crate::write::shapes::write_new::push_shape;
use crate::write::styles::write_styles_new::style_sheet;

fn all(id: u32) -> Links {
    Links { line: Some(id), fill: Some(id), text: Some(id) }
}

/// A drawing of one shape and a new group of two rectangles on `links`, with the style sheet `Theme` added last.
fn with_a_group_on(links: impl Fn(u32) -> Links) -> (Open, u32) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let theme = u32::try_from(o.doc.styles.len()).unwrap();
    o.doc.styles.push(Arc::new(style_sheet(theme, "Theme", 0)));
    let first = o.index.next_id(0).unwrap();
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut new = group(first + 2, (10.0, 12.0, 18.0, 18.0), members);
    Arc::make_mut(&mut new.sheet).links = links(theme);
    push_shape(&mut o.doc, new);
    (o, theme)
}

/// The one group of the first page.
fn group_of(doc: &diacraft_doc::Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|shape| shape.kind == ShapeType::Group).unwrap()
}

fn link_the_group(o: &mut Open, to: Links) {
    let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.kind == ShapeType::Group).unwrap();
    Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(at).unwrap()).sheet).links = to;
}

/// The save of `o`, which reads back with the links `wanted` on its group and with no warning, and which a second save does not change.
fn saved_with(o: &Open, wanted: Links) -> Vec<u8> {
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(saved.edited, "the links are an edit");
    let (back, report) = read(&saved.bytes, &Limits::default()).unwrap();
    assert_eq!(report.warnings, Vec::<String>::new());
    assert_eq!(group_of(&back).sheet.links, wanted);
    assert_eq!(group_of(&back).children.iter().map(|member| member.sheet.links).collect::<Vec<_>>(), [all(0), all(0)], "the members keep theirs");
    assert_eq!(group_of(&back).sheet.cells.keys().find(|name| name.as_str().starts_with("Fill") || name.as_str().starts_with("Line")), None);
    let again = real(&o.doc, &saved.bytes, &saved.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "a second save is no edit");
    let reread = open_bytes(saved.bytes.clone());
    assert!(!real(&reread.doc, &reread.bytes, &reread.index).unwrap().edited, "nor is a save of the model the file reads as");
    saved.bytes
}

#[test]
fn a_new_group_on_a_style_sheet_names_it_as_the_parent_of_a_style_of_its_own_that_sets_nothing() {
    let (o, theme) = with_a_group_on(all);
    let bytes = saved_with(&o, all(theme));
    let content = part(&bytes, "content.xml");
    assert_eq!(content.matches("style:parent-style-name=\"Theme\"").count(), 1, "the group's style alone: {content}");
    let named =
        content.split("<draw:g ").nth(1).and_then(|tag| tag.split("draw:style-name=\"").nth(1)).and_then(|rest| rest.split('"').next()).unwrap();
    assert!(
        content.contains(&format!(
            "<style:style style:name=\"{named}\" style:family=\"graphic\" style:parent-style-name=\"Theme\"><style:graphic-properties/></style:style>"
        )),
        "{named} names the sheet and sets nothing: {content}"
    );
}

#[test]
fn a_group_of_the_file_given_a_style_sheet_follows_it_and_goes_back_to_the_root() {
    let (o, theme) = with_a_group_on(|_| all(0));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(!part(&saved.bytes, "content.xml").contains("style:parent-style-name=\"Theme\""), "a group on the root names no style sheet");
    let mut linked = open_bytes(saved.bytes);
    link_the_group(&mut linked, all(theme));
    let bytes = saved_with(&linked, all(theme));
    assert_eq!(part(&bytes, "content.xml").matches("style:parent-style-name=\"Theme\"").count(), 1);
    let mut unlinked = open_bytes(bytes);
    link_the_group(&mut unlinked, all(0));
    let bytes = saved_with(&unlinked, all(0));
    assert!(!part(&bytes, "content.xml").contains("style:parent-style-name=\"Theme\""), "the root takes the parent out");
}

/// One parent says the line, the fill and the text of a group, so links that differ are refused in words, for a new group and for a group of the file.
#[test]
fn a_group_whose_links_name_different_style_sheets_is_refused_in_words() {
    let mixed = |theme: u32| Links { line: Some(theme), fill: Some(theme), text: Some(0) };
    let (new, theme) = with_a_group_on(mixed);
    let words = real(&new.doc, &new.bytes, &new.index).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(words.contains("a new group on a style sheet"), "{words}");
    let (plain, _) = with_a_group_on(|_| all(0));
    let saved = real(&plain.doc, &plain.bytes, &plain.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let mut of_the_file = open_bytes(saved.bytes);
    link_the_group(&mut of_the_file, mixed(theme));
    let words = real(&of_the_file.doc, &of_the_file.bytes, &of_the_file.index).err().map(|e| e.to_string()).unwrap_or_default();
    assert!(words.contains("naming different style sheets"), "{words}");
}
