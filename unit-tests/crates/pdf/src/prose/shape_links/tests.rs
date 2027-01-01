use std::collections::HashMap;

use diacraft_report::Anchor;

use super::*;

#[test]
fn an_href_is_a_heading_or_an_address_that_a_click_follows() {
    assert_eq!(target_of("#element-1-3"), Some(LinkTo::Anchor(Anchor::new("element", &[1, 3]))));
    assert_eq!(target_of("https://example.org/a"), Some(LinkTo::Address("https://example.org/a".to_owned())));
    for nothing in ["", "#", "#Element-1", "#a b", "javascript:alert(1)", "file:///etc/passwd", " https://example.org"] {
        assert_eq!(target_of(nothing), None, "{nothing:?}");
    }
}

#[test]
fn a_link_says_the_elements_name_else_the_heading_it_goes_to_else_the_address() {
    let headings = HashMap::from([(Anchor::new("a", &[]), "1 Take".to_owned())]);
    let heading = LinkTo::Anchor(Anchor::new("a", &[]));
    assert_eq!(words_of("Take\u{1}it", &heading, &headings), "Take it");
    assert_eq!(words_of(" \n ", &heading, &headings), "1 Take");
    let address = LinkTo::Address("https://example.org".to_owned());
    assert_eq!(words_of("", &address, &headings), "https://example.org");
}

#[test]
fn the_links_a_picture_keeps_are_those_of_the_largest_boxes_in_the_order_painted() {
    let sizes = vec![1.0, 9.0, 4.0, 16.0, 4.0];
    assert_eq!(largest(sizes, 3, |size| *size), (vec![9.0, 4.0, 16.0], 2));
    assert_eq!(largest(vec![2.0, 1.0], 3, |size| *size), (vec![2.0, 1.0], 0));
    assert_eq!(largest(Vec::<f64>::new(), 0, |size| *size), (Vec::new(), 0));
}

#[test]
fn a_later_link_of_a_shape_takes_the_place_of_the_earlier_one_and_tables_join() {
    let link = |href: &str| ShapeLink { href: href.to_owned(), title: String::new(), words_alone: false };
    let mut links = ShapeLinks::new();
    links.set_link(1, 1, link("#a"));
    links.set_link(1, 1, link("#b"));
    let mut more = ShapeLinks::new();
    more.set_link(2, 1, link("#c"));
    links.add_all(&more);
    let held: Vec<((u32, u32), &str)> = links.by_shape.iter().map(|(shape, link)| (*shape, link.href.as_str())).collect();
    assert_eq!(held, [((1, 1), "#b"), ((2, 1), "#c")]);
}
