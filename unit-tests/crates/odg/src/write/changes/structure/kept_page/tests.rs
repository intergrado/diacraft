use std::sync::Arc;

use super::*;

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

fn page(raw: &[(&str, &str)], children: Vec<RawElement>) -> Page {
    let mut page = Page::new(0, "Page");
    let kept = &mut page.ext.make_mut().odf.kept;
    kept.raw = RawAttrs::from_pairs(raw.iter().copied());
    children.into_iter().for_each(|child| kept.kept.push(0, RawNode::Element(child)));
    page
}

#[test]
fn a_page_that_was_a_master_page_has_the_markup_of_a_page_only_as_a_background() {
    let mut was_master = page(&[], vec![element("presentation:notes", &[], Vec::new())]);
    was_master.ext.make_mut().odf.master_page_attrs.push("draw:style-name", "Mdp1");
    assert!(kept_of(&was_master).is_none(), "a page of the drawing now");
    was_master.background = true;
    assert!(kept_of(&was_master).is_some());
    // A page of the file holds the attributes of its master page beside its own.
    let mut was_page = page(&[("draw:style-name", "dp1")], Vec::new());
    was_page.ext.make_mut().odf.master_page_attrs.push("draw:style-name", "Mdp1");
    assert!(kept_of(&was_page).is_some());
    assert!(kept_of(&Page::new(0, "Page")).is_none());
}

#[test]
fn the_highest_id_is_that_of_any_element_of_the_markup() {
    let deep = element("draw:frame", &[("draw:id", "id12")], vec![RawNode::Element(element("text:p", &[("xml:id", "id40")], Vec::new()))]);
    assert_eq!(highest_id(&page(&[("xml:id", "id7")], vec![element("presentation:notes", &[], vec![RawNode::Element(deep)])])), 40);
    assert_eq!(highest_id(&page(&[("xml:id", "id7"), ("draw:id", "other99")], Vec::new())), 7);
    assert_eq!(highest_id(&page(&[("draw:name", "id7")], Vec::new())), 0, "a name is no id");
    assert_eq!(highest_id(&Page::new(0, "Page")), 0);
}

#[test]
fn an_id_that_is_taken_is_left_out_at_any_depth_and_counted() {
    let child = element("text:p", &[("xml:id", "id2"), ("text:style-name", "P1")], Vec::new());
    let el = element(
        "draw:frame",
        &[("draw:id", "id1"), ("xml:id", "id1"), ("draw:name", "id1")],
        vec![RawNode::Element(child), RawNode::Text(Arc::from("x"))],
    );
    let mut left = 0;
    let free = without_ids(&el, &HashSet::from(["id1"]), &mut left);
    assert_eq!((left, free.attrs.iter().collect::<Vec<_>>()), (2, vec![("draw:name", "id1")]));
    assert_eq!(free.children, el.children, "an id that is free stays");
    let mut left = 0;
    let free = without_ids(&el, &HashSet::from(["id2"]), &mut left);
    assert_eq!((left, free.attrs.len(), free.children.len()), (1, 3, 2));
}

#[test]
fn a_child_stands_where_the_schema_has_it() {
    let of = |uri, local| Stands::of(Some(uri), local);
    assert!(of(DRAW_URI, "layer-set") == Stands::Before && of(SVG_URI, "title") == Stands::Before);
    assert!(of(OFFICE_URI, "forms") == Stands::Before && of(OFFICE_URI, "annotation") == Stands::Among);
    assert!(of(OFFICE_URI, "event-listeners") == Stands::After && Stands::of(None, "x") == Stands::After);
}
