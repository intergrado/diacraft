//! A page that an undo brings back after a save took its element out of the file: it is written with the markup that the drawing keeps of it, and each name in that
//! markup leads to what it led to, whatever the file has under that name by now. What cannot be written is left out, and the save says so.

use std::sync::Arc;

use diacraft_doc::{Document, Page, RawAttrs, RawElement, RawNode};
use diacraft_odg::SaveNote;

use crate::support::drawing::Drawing;
use crate::write::package::write_picture::save;
use crate::write::plan::write_core::{Open, custom, open, open_bytes, part};

const DP2: &str = r##"<style:style style:name="dp2" style:family="drawing-page"><style:drawing-page-properties draw:fill="solid" draw:fill-color="#ffffcc"/></style:style>"##;
const NOTES: &str =
    r#"<presentation:notes><draw:page-thumbnail draw:id="id9" svg:width="2cm" svg:height="2cm" svg:x="1cm" svg:y="1cm"/></presentation:notes>"#;
/// The master page of the second page alone, with a page layout and a style of its own.
const MASTER: &str = r#"<style:master-page style:name="Wide" style:display-name="Wide sheet" style:page-layout-name="PM2" draw:style-name="Mdp2"/>"#;
const LAYOUT: &str = r##"<style:page-layout style:name="PM2"><style:page-layout-properties fo:margin-top="1cm" fo:margin-bottom="1cm" fo:margin-left="1cm" fo:margin-right="1cm" fo:page-width="42cm" fo:page-height="29.7cm" style:print-orientation="landscape" style:writing-mode="lr-tb"/></style:page-layout><style:style style:name="Mdp2" style:family="drawing-page"><style:drawing-page-properties draw:fill="solid" draw:fill-color="#e0f0ff"/></style:style>"##;

/// A drawing of two pages, the second of which has a style, notes and a master page that the first has not.
fn two_pages() -> Drawing {
    let mut d = Drawing::a4().auto(DP2).page(&custom("a", "2cm"));
    d.styles_auto += LAYOUT;
    d.masters += MASTER;
    d.pages += &format!(
        r#"<draw:page draw:name="page2" draw:style-name="dp2" draw:master-page-name="Wide" xmlns:ext="urn:x-more" ext:mark="7">{}<ext:data ext:of="page2"/>{NOTES}</draw:page>"#,
        custom("b", "4cm")
    );
    d
}

fn without_page(doc: &Document, at: usize) -> Document {
    let mut doc = doc.clone();
    doc.pages.remove(at);
    doc
}

/// `o` after a save of `doc` into it, with the notes of the save.
#[track_caller]
fn saved(doc: &Document, o: &Open) -> (Open, Vec<SaveNote>) {
    let done = save(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the save is refused: {e}"));
    (Open { bytes: done.bytes, doc: doc.clone(), index: done.index }, done.notes)
}

/// The start tag of the element of the second page.
fn tag_of_page2(bytes: &[u8]) -> String {
    let content = part(bytes, "content.xml");
    let at = content.match_indices("<draw:page ").map(|(at, _)| at).nth(1).unwrap();
    content[at..].split_inclusive('>').next().unwrap().to_owned()
}

/// The value of the attribute `name` in `tag`.
fn value<'t>(tag: &'t str, name: &str) -> &'t str {
    let from = tag.find(&format!(" {name}=\"")).unwrap_or_else(|| panic!("no {name} in {tag}")) + name.len() + 3;
    tag[from..].split('"').next().unwrap()
}

/// The element that starts with `start` in the part `name`, up to the end tag `end`.
fn element(bytes: &[u8], name: &str, start: &str, end: &str) -> String {
    let xml = part(bytes, name);
    let from = xml.find(start).unwrap_or_else(|| panic!("no {start} in {xml}"));
    let length = xml[from..].find(end).unwrap() + end.len();
    xml[from..from + length].to_owned()
}

/// The first page alone, in a file that has nothing of the second, with `auto` for the automatic styles of `content.xml`.
fn first_page_alone(auto: &str) -> Open {
    let (mut d, plain) = (two_pages(), Drawing::a4());
    d.pages.truncate(d.pages.find(r#"<draw:page draw:name="page2""#).unwrap());
    (d.styles_auto, d.masters) = (plain.styles_auto, plain.masters);
    auto.clone_into(&mut d.auto);
    open(&d)
}

#[test]
fn a_page_that_comes_back_has_its_own_attributes_children_and_names_again() {
    let o = open(&two_pages());
    let (gone, _) = saved(&without_page(&o.doc, 1), &o);
    let content = part(&gone.bytes, "content.xml");
    assert!(!content.contains("dp2") && !content.contains("page2"), "{content}");
    let (back, notes) = saved(&o.doc, &gone);
    assert!(notes.is_empty(), "{notes:?}");
    let tag = tag_of_page2(&back.bytes);
    assert_eq!((value(&tag, "draw:style-name"), value(&tag, "draw:master-page-name"), value(&tag, "ext:mark")), ("dp2", "Wide", "7"));
    assert_eq!(value(&tag, "xmlns:ext"), "urn:x-more");
    let content = part(&back.bytes, "content.xml");
    // (The drawing holds a child of the page with the declarations that it was read under, and it is written with them.)
    let data = r#"<ext:data xmlns:ext="urn:x-more" ext:of="page2"/>"#;
    assert!(content.contains(DP2) && content.contains(NOTES) && content.contains(data), "{content}");
    let shape = content.find(r#"draw:name="b""#).unwrap();
    assert!(shape < content.find("<ext:data").unwrap() && shape < content.find("<presentation:notes").unwrap(), "after the shapes");
    assert!(!save(&o.doc, &back.bytes, &back.index).unwrap().edited, "the drawing is the file's again");
    // What a reader makes of it is the page that was there.
    let read = open_bytes(back.bytes.clone()).doc;
    let markup = |doc: &Document| doc.pages.get(1).unwrap().ext.get().unwrap().odf.kept.kept.clone();
    assert_eq!(markup(&read), markup(&o.doc));
    // And it goes as it went.
    let (gone, _) = saved(&without_page(&o.doc, 1), &back);
    assert!(!part(&gone.bytes, "content.xml").contains("page2"));
}

/// The file has other things under the names of the page's style, its master page and its page layout by now.
#[test]
fn a_page_whose_names_were_taken_names_its_own_things_under_new_names() {
    let o = open(&two_pages());
    let (back, notes) = saved(&o.doc, &first_page_alone(&DP2.replacen("#ffffcc", "#00ff00", 1)));
    assert!(notes.is_empty(), "{notes:?}");
    let name = value(&tag_of_page2(&back.bytes), "draw:style-name").to_owned();
    assert_ne!(name, "dp2");
    let style = element(&back.bytes, "content.xml", &format!(r#"<style:style style:name="{name}""#), "</style:style>");
    assert_eq!(style, DP2.replacen("dp2", &name, 1));

    // Nothing of the master page is in the file: it is written again, with its layout and its style.
    let back = saved(&o.doc, &first_page_alone("")).0;
    assert_eq!(value(&tag_of_page2(&back.bytes), "draw:master-page-name"), "Wide");
    let styles = part(&back.bytes, "styles.xml");
    let (layout, style) = LAYOUT.split_at(LAYOUT.find("<style:style").unwrap());
    // (An element of no child has an end tag here.)
    for text in [MASTER.trim_end_matches("/>"), layout, style] {
        assert!(styles.contains(text), "{text} is not in {styles}");
    }

    // Another master page, another layout and another style have the names.
    let mut taken = two_pages();
    taken.pages.truncate(taken.pages.find(r#"<draw:page draw:name="page2""#).unwrap());
    taken.auto.clear();
    taken.styles_auto = taken.styles_auto.replacen("42cm", "10cm", 1).replacen("#e0f0ff", "#123456", 1);
    let back = saved(&o.doc, &open(&taken)).0;
    let master = value(&tag_of_page2(&back.bytes), "draw:master-page-name").to_owned();
    assert_eq!(master, "Wide_2");
    let master = element(&back.bytes, "styles.xml", r#"<style:master-page style:name="Wide_2""#, ">");
    assert_eq!(value(&master, "style:display-name"), "Wide sheet 2");
    let (layout, style) = (value(&master, "style:page-layout-name"), value(&master, "draw:style-name"));
    assert!(layout != "PM2" && style != "Mdp2", "{master}");
    let layout = element(&back.bytes, "styles.xml", &format!(r#"<style:page-layout style:name="{layout}""#), "</style:page-layout>");
    assert!(layout.contains(r#"fo:page-width="42cm""#) && layout.contains(r#"style:writing-mode="lr-tb""#), "{layout}");
    let style = element(&back.bytes, "styles.xml", &format!(r#"<style:style style:name="{style}""#), "</style:style>");
    assert!(style.contains("#e0f0ff"), "{style}");
    let styles = part(&back.bytes, "styles.xml");
    assert!(styles.contains("#123456") && styles.contains("10cm"), "what the file had stays: {styles}");
}

/// The page's style holds a name whose prefix stands for nothing: the page comes back without it, and the save says so.
#[test]
fn a_style_that_cannot_be_written_is_left_out_with_a_note() {
    let o = open(&two_pages());
    let gone = saved(&without_page(&o.doc, 1), &o).0;
    let mut doc = o.doc.clone();
    let styles = &mut doc.ext.make_mut().odf.styles;
    let style = styles.iter_mut().find(|style| &*style.name == "dp2").unwrap();
    Arc::make_mut(&mut style.element).attrs.push("nowhere:mark", "1");
    let (back, notes) = saved(&doc, &gone);
    let tag = tag_of_page2(&back.bytes);
    assert!(!tag.contains("draw:style-name") && tag.contains("ext:mark"), "{tag}");
    assert_eq!(notes, [SaveNote::StyleAttributesNotWritten { attributes: 1 }]);
}

/// A child of the page whose prefix stands for nothing is left out, and counted; the others are written.
#[test]
fn a_child_that_cannot_be_written_is_left_out_with_a_note() {
    let o = open(&two_pages());
    let gone = saved(&without_page(&o.doc, 1), &o).0;
    let mut doc = o.doc.clone();
    let child = RawElement { name: Arc::from("nowhere:data"), attrs: RawAttrs::new(), children: Vec::new() };
    let page = Arc::make_mut(doc.pages.get_mut(1).unwrap());
    page.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(child));
    let (back, notes) = saved(&doc, &gone);
    let content = part(&back.bytes, "content.xml");
    assert!(!content.contains("nowhere") && content.contains(NOTES) && content.contains("<ext:data"), "{content}");
    assert_eq!(notes, [SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: 1 }]);
}

/// The file gave the id of the page's notes to another element in between: an id is one element's.
#[test]
fn an_id_that_another_element_has_by_now_is_not_written_twice() {
    let mut d = two_pages();
    let o = open(&d);
    d.pages.truncate(d.pages.find(r#"<draw:page draw:name="page2""#).unwrap());
    d.pages = d.pages.replacen("<draw:custom-shape ", r#"<draw:custom-shape xml:id="id9" draw:id="id9" "#, 1);
    let file = open(&d);
    let mut doc = o.doc.clone();
    *doc.pages.get_mut(0).unwrap() = Arc::clone(file.doc.pages.get(0).unwrap());
    let (back, notes) = saved(&doc, &file);
    let content = part(&back.bytes, "content.xml");
    assert_eq!(content.matches(r#"draw:id="id9""#).count(), 1, "{content}");
    assert!(content.contains("<draw:page-thumbnail svg:width"), "{content}");
    assert_eq!(notes, [SaveNote::DocumentDataUnwritten { definitions: 0, layers: 0, styles: 0, containers: 1 }]);
}

/// A new page that took the `ID` of a deleted page, and then the page that comes back with Undo: the file's page stands in its place and holds no markup, and the page that comes back is written whole.
#[test]
fn a_page_that_comes_back_over_a_new_page_with_its_id_keeps_its_style_again() {
    let o = open(&two_pages());
    let id = o.doc.pages.get(1).expect("the second page").id;
    let mut doc = without_page(&o.doc, 1);
    let mut added = Page::new(id, "Page-2");
    added.sheet = Arc::clone(&doc.pages.get(0).expect("a page").sheet);
    doc.pages.push(Arc::new(added));
    let (first, _) = saved(&doc, &o);
    let (back, _) = saved(&o.doc, &first);
    let tag = tag_of_page2(&back.bytes);
    assert_eq!(value(&tag, "draw:style-name"), "dp2", "{tag}");
    assert!(part(&back.bytes, "content.xml").contains(DP2), "the page's style is in the file again");
}
