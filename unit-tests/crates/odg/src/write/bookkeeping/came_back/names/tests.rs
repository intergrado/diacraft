//! The numbers in the names of objects, and the names a shape's markup and its picture have after a change of them.

use super::*;
use diacraft_doc::ForeignData;
use diacraft_doc::package::entry_names_of;

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawNode {
    RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children })
}

fn new_names(pairs: &[(&str, &str)]) -> HashMap<String, String> {
    pairs.iter().map(|(old, new)| ((*old).to_owned(), (*new).to_owned())).collect()
}

#[test]
fn a_name_of_an_object_is_told_by_its_number() {
    assert_eq!(numbered("Object 12"), Some(("", 12, "")));
    assert_eq!(numbered("Object 1/content.xml"), Some(("", 1, "/content.xml")));
    assert_eq!(numbered("ObjectReplacements/Object 3"), Some(("ObjectReplacements/", 3, "")));
    for name in ["Object", "Object ", "Object x", "Object 1a", "object 1", "Pictures/Object 1", "Object 99999999999999999999999", "Pictures/a.png"] {
        assert_eq!(numbered(name), None, "{name}");
    }
}

#[test]
fn an_entry_goes_with_the_folder_it_is_in() {
    let names = new_names(&[("Object 1", "Object 4"), ("Pictures/a.png", "Pictures/a 2.png")]);
    let new = |name: &str| new_name(name, &names);
    assert_eq!(new("Object 1").as_deref(), Some("Object 4"));
    assert_eq!(new("Object 1/Pictures/x.png").as_deref(), Some("Object 4/Pictures/x.png"));
    assert_eq!(new("Pictures/a.png").as_deref(), Some("Pictures/a 2.png"));
    for name in ["Object 11", "Object 11/content.xml", "Pictures/b.png", "ObjectReplacements/Object 1", ""] {
        assert_eq!(new(name), None, "{name}");
    }
}

#[test]
fn a_reference_keeps_its_form_with_the_new_name() {
    let names = new_names(&[("Object 1", "Object 4"), ("50% of a", "50% of a 2")]);
    let new = |href: &str| renamed_href(href, &names);
    assert_eq!(new("./Object 1").as_deref(), Some("./Object 4"));
    assert_eq!(new("Object 1/").as_deref(), Some("Object 4/"));
    assert_eq!(new("./Object%201/content.xml").as_deref(), Some("./Object 4/content.xml"));
    // A percent sign of a name is written so that it is read as one.
    assert_eq!(new("50%25 of a").as_deref(), Some("50%25 of a 2"));
    assert_eq!(new("./Object 2"), None);
}

/// Every reference in the markup of the frame, however deep, and the name of the picture; what is no reference stays as it was, and so does the shape given.
#[test]
fn the_markup_and_the_picture_of_a_shape_have_the_new_names() {
    let inner = element("a", &[("xlink:href", "Object 1/b.xml")], Vec::new());
    let deep = element("draw:object", &[("xlink:href", "./Object 1"), ("draw:notify", "Object 1")], vec![inner]);
    let mut shape = Shape::new(1);
    let kept = &mut shape.ext.make_mut().odf.kept.kept;
    kept.push(0, element("svg:desc", &[], vec![RawNode::Text(Arc::from("Object 1"))]));
    kept.push(2, deep);
    let media = Media { part: Arc::from("ObjectReplacements/Object 1"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"p"[..]) };
    shape.foreign = Some(Arc::new(ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() }));

    let names = new_names(&[("Object 1", "Object 2"), ("ObjectReplacements/Object 1", "ObjectReplacements/Object 2")]);
    let new = renamed(&shape, &names);
    let mut said = entry_names_of(&new).unwrap();
    said.sort_unstable();
    assert_eq!(said, ["./Object 2", "Object 2/b.xml", "ObjectReplacements/Object 2"]);
    let picture = new.foreign.as_deref().unwrap().picture.as_deref().unwrap();
    assert_eq!((&*picture.content_type, &*picture.bytes), ("image/png", &b"p"[..]));
    let kept: Vec<&Placed> = new.ext.get().unwrap().odf.kept.kept.iter().collect();
    assert_eq!(kept.iter().map(|placed| placed.after).collect::<Vec<_>>(), [0, 2], "each stands where it stood");
    assert_eq!(kept[0].node, element("svg:desc", &[], vec![RawNode::Text(Arc::from("Object 1"))]));
    assert!(matches!(&kept[1].node, RawNode::Element(e) if e.attrs.iter().any(|(name, value)| (name, value) == ("draw:notify", "Object 1"))));
    assert_eq!(entry_names_of(&shape).unwrap().len(), 3);
    assert!(entry_names_of(&shape).unwrap().iter().all(|name| name.contains("Object 1")));
}
