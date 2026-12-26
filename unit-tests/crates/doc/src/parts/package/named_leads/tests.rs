//! The leads that shapes name: which attributes count, for which part, and what the note of a drawing holds.

use std::collections::HashSet;
use std::sync::Arc;

use super::{Care, LEAD_KINDS, LeadNames, NamedLeads, each_named_id};
use crate::package::VsdxHeld;
use crate::{Document, ForeignData, Master, Media, Page, Passthrough, RawAttrs, RawElement, RawNode, Rel, Shape, ShapeList};

const NS_REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PAGE1: &str = "/visio/pages/page1.xml";
const PAGE2: &str = "/visio/pages/page2.xml";

fn row(source: &str, id: &str, kind: &str) -> Rel {
    Rel { source: Arc::from(source), id: Arc::from(id), kind: Arc::from(kind), target: Arc::from("../embeddings/a.docx"), external: false }
}

fn object(id: u32, rel: &str) -> Shape {
    let mut shape = Shape::new(id);
    shape.foreign = Some(Arc::new(ForeignData { rel_id: Some(Arc::from(rel)), ..ForeignData::default() }));
    shape
}

/// A shape that shows a picture, which was read, through the relationship `rel`.
fn picture(id: u32, rel: &str) -> Shape {
    let media = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from([1_u8]) };
    let attrs = RawAttrs::from_pairs([("ForeignType", "Bitmap")]);
    let mut shape = Shape::new(id);
    shape.foreign = Some(Arc::new(ForeignData { attrs, rel_id: Some(Arc::from(rel)), picture: Some(Arc::new(media)), ..ForeignData::default() }));
    shape
}

/// A shape that keeps an element with the attributes `attrs`.
fn keeping(id: u32, attrs: &[(&str, &str)]) -> Shape {
    let inner = RawElement { name: Arc::from("Rel"), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() };
    let mut shape = Shape::new(id);
    let mut kept = Passthrough::new();
    kept.push(0, RawNode::Element(RawElement { name: Arc::from("Kept"), attrs: RawAttrs::new(), children: vec![RawNode::Element(inner)] }));
    shape.passthrough = kept;
    shape
}

fn page(id: u32, part: Option<&str>, shapes: Vec<Shape>) -> Arc<Page> {
    let mut page = Page::new(id, "P");
    page.part_name = part.map(Arc::from);
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    Arc::new(page)
}

fn drawing(rels: Vec<Rel>, pages: Vec<Arc<Page>>) -> Document {
    let mut doc = Document::empty();
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, ..VsdxHeld::default() }));
    for page in pages {
        doc.pages.push(page);
    }
    doc
}

fn ids(of: &[&str]) -> HashSet<String> {
    of.iter().map(|id| (*id).to_owned()).collect()
}

fn found(shape: &Shape, around: &[&RawAttrs], care: Care) -> Vec<String> {
    let list = ShapeList::from_vec(vec![Arc::new(shape.clone())]);
    let mut out = Vec::new();
    assert!(each_named_id(&list, around, care, &mut 1_000, &mut |_, id| out.push(id.to_owned())));
    out
}

#[test]
fn an_attribute_names_a_relationship_by_what_its_prefix_is_bound_to() {
    let bound = RawAttrs::from_pairs([("xmlns:q", NS_REL), ("xmlns:x", "urn:other")]);
    let shape = keeping(1, &[("q:id", "rId1"), ("x:id", "rId2"), ("r:embed", "rId3"), ("id", "rId4"), ("xmlns:z", "rId5")]);
    assert_eq!(found(&shape, &[&bound], Care::Named), ["rId1", "rId3"], "`r` is bound by the root of every part");
    assert_eq!(found(&shape, &[&bound], Care::MayBe), ["rId1", "rId2", "rId3"], "whatever has a prefix may be one");
    // The nearest declaration counts.
    let mut inner = shape.clone();
    inner.raw = RawAttrs::from_pairs([("xmlns:q", "urn:other"), ("xmlns:x", NS_REL)]);
    assert_eq!(found(&inner, &[&bound], Care::Named), ["rId2", "rId3"]);
}

#[test]
fn a_declaration_ends_with_its_element_and_the_one_around_it_counts_again() {
    let around = RawAttrs::from_pairs([("xmlns:q", NS_REL)]);
    let element = |name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>| {
        RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children })
    };
    let inner = element("Inner", &[("xmlns:q", "urn:other"), ("q:id", "rId1")], vec![element("Deep", &[("q:id", "rId2")], Vec::new())]);
    let mut shape = Shape::new(1);
    shape.passthrough.push(0, element("Kept", &[], vec![inner, element("After", &[("q:id", "rId3")], Vec::new())]));
    assert_eq!(found(&shape, &[&around], Care::Named), ["rId3"]);
}

#[test]
fn a_declaration_on_a_group_counts_for_its_members_and_not_for_the_next_shape() {
    let mut group = Shape::new(1);
    group.raw = RawAttrs::from_pairs([("xmlns:q", NS_REL)]);
    group.children = ShapeList::from_vec(vec![Arc::new(keeping(2, &[("q:id", "rId1")]))]);
    let list = ShapeList::from_vec(vec![Arc::new(group), Arc::new(keeping(3, &[("q:id", "rId2")]))]);
    let mut named = Vec::new();
    assert!(each_named_id(&list, &[], Care::Named, &mut 1_000, &mut |shape, id| named.push((shape.id, id.to_owned()))));
    assert_eq!(named, [(2, "rId1".to_owned())]);
}

#[test]
fn a_walk_past_its_room_says_so_and_a_drawing_past_it_has_no_note() {
    let list = ShapeList::from_vec((1..=5).map(|id| Arc::new(Shape::new(id))).collect());
    assert!(!each_named_id(&list, &[], Care::Named, &mut 3, &mut |_, _| {}));
    assert!(each_named_id(&list, &[], Care::Named, &mut 5, &mut |_, _| {}));
}

#[test]
fn the_note_holds_the_leads_that_shapes_named_each_in_its_own_part() {
    let kind = format!("{NS_REL}/package");
    let rels =
        vec![row(PAGE1, "rId1", &kind), row(PAGE2, "rId1", &kind), row(PAGE1, "rId9", &kind), row(PAGE1, "rId3", &format!("{NS_REL}/hyperlink"))];
    let doc = drawing(rels, vec![page(1, Some(PAGE1), vec![object(1, "rId1"), object(2, "rId3")]), page(2, Some(PAGE2), vec![Shape::new(1)])]);
    let note = NamedLeads::of(&doc);
    assert!(note.holds(PAGE1, "rId1") && note.holds("/Visio/Pages/PAGE1.xml", "rId1"), "part names are compared as a package compares them");
    assert!(!note.holds(PAGE1, "RID1"), "relationship Ids are compared as written");
    assert!(!note.holds(PAGE2, "rId1"), "the shape of page 1 names no lead of page 2");
    assert!(!note.holds(PAGE1, "rId9"), "no shape names it");
    assert!(!note.holds(PAGE1, "rId3"), "a relationship of another kind is no lead");
    assert!(note.had_part(PAGE1) && note.had_part(PAGE2) && !note.had_part("/visio/pages/page3.xml"));
    assert!(NamedLeads::most_bytes(&doc) > 0);
}

#[test]
fn a_shape_on_a_page_with_no_part_names_the_lead_of_the_part_it_says_or_every_lead_of_its_id() {
    let kind = format!("{NS_REL}/oleObject");
    let rels = || vec![row(PAGE1, "rId1", &kind), row(PAGE2, "rId1", &kind), row("/visio/document.xml", "rId1", &kind)];
    let pages = |shape: Shape| vec![page(1, Some(PAGE1), vec![]), page(2, Some(PAGE2), vec![]), page(3, None, vec![shape])];
    let mut says = object(1, "rId1");
    says.set_rel_source(Some(PAGE2));
    let note = NamedLeads::of(&drawing(rels(), pages(says)));
    assert!(note.holds(PAGE2, "rId1") && !note.holds(PAGE1, "rId1"));
    let doc = drawing(rels(), pages(object(1, "rId1")));
    let note = NamedLeads::of(&doc);
    assert!(note.holds(PAGE1, "rId1") && note.holds(PAGE2, "rId1"));
    assert!(!note.holds("/visio/document.xml", "rId1"), "the document part is no page");
    let names = LeadNames::of(&doc, &ids(&["rId1"]), Care::MayBe).unwrap();
    assert!(names.has(PAGE1, "rId1") && names.has("/visio/pages/gone.xml", "rId1"), "in doubt it names the lead of a page that is gone too");
    assert!(!names.has(PAGE1, "RID1"), "relationship Ids are compared as written");
}

#[test]
fn a_picture_that_was_read_names_no_lead_on_a_page_or_a_master_with_no_part() {
    let names = |shape: Shape, part: Option<&str>| {
        let doc = drawing(Vec::new(), vec![page(1, part, vec![shape])]);
        LeadNames::of(&doc, &ids(&["rid1"]), Care::MayBe).unwrap()
    };
    let gone = "/visio/pages/gone.xml";
    assert!(!names(picture(1, "rid1"), None).has(gone, "rid1"), "it is held whole, and its `Id` was of the part that the page left");
    let on_its_page = names(picture(1, "rid1"), Some(PAGE1));
    assert!(on_its_page.has(PAGE1, "rid1") && !on_its_page.has(gone, "rid1"));

    // What it keeps beside the picture may name a lead, and so may a picture that was not read.
    let mut keeps = keeping(1, &[("r:id", "rid1")]);
    keeps.foreign = picture(1, "rid1").foreign;
    assert!(names(keeps, None).has(gone, "rid1"));
    let mut unread = picture(1, "rid1");
    let data = ForeignData { picture: None, ..ForeignData::clone(unread.foreign.as_ref().unwrap()) };
    unread.foreign = Some(Arc::new(data));
    assert!(names(unread, None).has(gone, "rid1"));
    let mut preview = object(1, "rid1");
    let data = ForeignData { picture: picture(1, "rid1").foreign.unwrap().picture.clone(), ..ForeignData::clone(preview.foreign.as_ref().unwrap()) };
    preview.foreign = Some(Arc::new(data));
    assert!(names(preview, None).has(gone, "rid1"), "the picture of an object is a preview, and its `Id` leads to the document");

    // A member of a group on a master with no part.
    let mut group = Shape::new(1);
    group.children = ShapeList::from_vec(vec![Arc::new(picture(2, "rid1"))]);
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(Master { shapes: ShapeList::from_vec(vec![Arc::new(group)]), ..Master::default() }));
    assert!(!LeadNames::of(&doc, &ids(&["rid1"]), Care::MayBe).unwrap().has(gone, "rid1"));
}

#[test]
fn a_shape_elsewhere_that_says_a_part_is_told_from_the_shapes_of_its_page() {
    let mut says = object(1, "rId1");
    says.set_rel_source(Some(PAGE1));
    let copied = vec![page(1, Some(PAGE1), vec![Shape::new(1)]), page(2, None, vec![says.clone()])];
    let names = LeadNames::of(&drawing(Vec::new(), copied), &ids(&["rId1"]), Care::MayBe).unwrap();
    assert!(names.has(PAGE1, "rId1") && names.only_said(PAGE1, "rId1"));
    let both = vec![page(1, Some(PAGE1), vec![object(1, "rId1")]), page(2, None, vec![says])];
    let names = LeadNames::of(&drawing(Vec::new(), both), &ids(&["rId1"]), Care::MayBe).unwrap();
    assert!(names.has(PAGE1, "rId1") && !names.only_said(PAGE1, "rId1"));
}

#[test]
fn a_note_says_nothing_of_the_drawing() {
    let kind = format!("{NS_REL}{}", LEAD_KINDS[0]);
    let doc = drawing(vec![row(PAGE1, "rId1", &kind)], vec![page(1, Some(PAGE1), vec![object(1, "rId1")])]);
    let mut noted = doc.clone();
    noted.named_leads = NamedLeads::of(&noted);
    assert!(doc.named_leads.is_empty() && !noted.named_leads.is_empty());
    assert_eq!(doc, noted);
    let mut later = NamedLeads::default();
    later.note(PAGE1, "rId7");
    assert!(later.holds(PAGE1, "rId7") && !later.is_empty());
}

#[test]
fn a_drawing_with_no_lead_is_not_walked() {
    let doc = drawing(vec![row(PAGE1, "rId1", "urn:any/master")], vec![page(1, Some(PAGE1), vec![object(1, "rId1")])]);
    crate::work::reset();
    assert!(NamedLeads::of(&doc).is_empty());
    assert_eq!((NamedLeads::most_bytes(&doc), crate::work::leads_looked_at()), (0, 0));
}
