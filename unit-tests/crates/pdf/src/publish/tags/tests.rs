use craft_pdf::write::backend as krilla;
use krilla::tagging::{ContentTag, TagKind};

use super::*;

/// `count` marked sequences of a page, which a tree can hold.
fn leaves(count: usize) -> Vec<Identifier> {
    let mut document = krilla::Document::new();
    let mut page = document.start_page();
    let mut surface = page.surface();
    let found = (0..count)
        .map(|_| {
            let leaf = surface.start_tagged(ContentTag::Other);
            surface.end_tagged();
            leaf
        })
        .collect();
    surface.finish();
    found
}

/// The tree as one line: what each element is and says, and what it holds.
fn line(node: &Node) -> String {
    let Node::Group(group) = node else { return ".".to_owned() };
    let any = group.tag.as_any();
    let what = match &group.tag {
        TagKind::Part(_) => format!("Part({})", any.title().unwrap_or("-")),
        TagKind::Figure(_) => format!("Figure({})", any.alt_text().unwrap_or("-")),
        TagKind::P(_) => format!("P({})", any.actual_text().unwrap_or("-")),
        TagKind::Link(_) => "Link".to_owned(),
        _ => "?".to_owned(),
    };
    format!("{what}[{}]", group.children.iter().map(line).collect::<Vec<_>>().join(" "))
}

fn figure(alt: &str) -> Kind {
    Kind::Figure(alt.to_owned())
}

#[test]
fn a_page_is_a_part_with_its_name_and_holds_its_elements_in_order() {
    let mut tree = PageTree::new("Page-1".to_owned());
    let valve = tree.add(PageTree::PAGE, figure("A valve"));
    let words = tree.add(PageTree::PAGE, Kind::Paragraph(None));
    let link = tree.add(valve, Kind::Link);
    let [one, two, three, four] = leaves(4)[..] else { panic!("four leaves") };
    tree.put(valve, one);
    tree.put(words, two);
    tree.put(link, three);
    tree.put(valve, four);
    assert_eq!(line(&Node::Group(tree.into_part())), "Part(Page-1)[Figure(A valve)[Link[.] . .] P(-)[.]]");
}

#[test]
fn an_element_that_holds_nothing_is_left_out_but_for_the_page() {
    let mut tree = PageTree::new("Empty".to_owned());
    let outer = tree.add(PageTree::PAGE, figure("outer"));
    let inner = tree.add(outer, figure("inner"));
    tree.add(inner, Kind::Link);
    assert_eq!(line(&Node::Group(tree.into_part())), "Part(Empty)[]");
}

#[test]
fn a_paragraph_says_its_words_and_no_other_element_takes_them() {
    let mut tree = PageTree::new("P".to_owned());
    let words = tree.add(PageTree::PAGE, Kind::Paragraph(None));
    let shape = tree.add(PageTree::PAGE, figure("a"));
    tree.say(words, "Hello".to_owned());
    tree.say(shape, "Hello".to_owned());
    tree.say(99, "Hello".to_owned());
    let [one, two] = leaves(2)[..] else { panic!("two leaves") };
    tree.put(words, one);
    tree.put(shape, two);
    tree.put(99, two);
    assert_eq!(line(&Node::Group(tree.into_part())), "Part(P)[P(Hello)[.] Figure(a)[.]]");
}

#[test]
fn figures_nested_two_hundred_deep_are_all_there() {
    let mut tree = PageTree::new("Deep".to_owned());
    let innermost = (0..200).fold(PageTree::PAGE, |around, n| tree.add(around, figure(&n.to_string())));
    tree.put(innermost, leaves(1)[0]);
    let part = line(&Node::Group(tree.into_part()));
    assert_eq!(part.matches("Figure(").count(), 200);
    assert!(part.starts_with("Part(Deep)[Figure(0)[Figure(1)["), "{part}");
}
