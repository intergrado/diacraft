//! A style that the drawing holds whole is looked for in the file, but where the file's shapes alone name it.

use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape};

use crate::io::check::Class;

/// An element that names the style `Held` as `attribute` says.
fn element(attribute: &str) -> RawElement {
    RawElement { name: Arc::from("ext:note"), attrs: RawAttrs::from_pairs([(attribute, "Held")]), children: Vec::new() }
}

/// A drawing of one shape that names the paragraph style `Held`, on a background page or not.
fn naming(background: bool) -> Document {
    let mut shape = Shape::new(1);
    shape.ext.make_mut().odf.kept.raw = RawAttrs::from_pairs([("draw:text-style-name", "Held")]);
    let mut doc = Document::new_blank();
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
    page.background = background;
    page.shapes.push(Arc::new(shape));
    doc
}

/// `doc` with an element in the kept markup of its shape that names the style, inside another.
fn with_markup(mut doc: Document) -> Document {
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
    let shape = Arc::make_mut(page.shapes.get_mut(0).expect("the shape"));
    let outer = RawElement { name: Arc::from("ext:notes"), attrs: RawAttrs::new(), children: vec![RawNode::Element(element("text:style-name"))] };
    shape.ext.make_mut().odf.kept.kept = Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Element(outer) }]);
    doc
}

/// What the check counts when the drawing holds the style `Held` of `family` beside what `file` holds.
fn lost(family: &str, file: &Document) -> u64 {
    let mut before = file.clone();
    let style = KeptStyle { family: Arc::from(family), name: Arc::from("Held"), element: Arc::new(element("style:name")) };
    before.ext.make_mut().odf.styles.push(style);
    let budget = super::super::budget(&before, file);
    let mut walk = super::super::Compare::new(&before, file, false, budget);
    assert_eq!(walk.run(), Ok(()), "{family}");
    walk.tally.count(Class::StyleContent)
}

#[test]
fn a_style_that_only_the_shapes_of_its_part_name_is_no_loss() {
    assert_eq!(lost("unused:paragraph", &naming(false)), 0);
    assert_eq!(lost("unused-styles:paragraph", &naming(true)), 0);
    assert_eq!(lost("unused:paragraph", &naming(true)), 1, "the shape is in the other part");
    assert_eq!(lost("unused-styles:paragraph", &naming(false)), 1, "the shape is in the other part");
    assert_eq!(lost("unused:text", &naming(false)), 1, "the shape names a style of another family");
    assert_eq!(lost("repeat:paragraph", &naming(false)), 1, "no name finds a repeat");
}

#[test]
fn a_style_that_kept_markup_or_nothing_names_is_a_loss() {
    assert_eq!(lost("unused:paragraph", &with_markup(naming(false))), 1);
    assert_eq!(lost("unused:paragraph", &Document::new_blank()), 1);
}

/// A drawing opened from an `.odg` of some two hundred BPMN Tasks holds two thousand styles, and so does its file: each is looked for among those of its name, and the check of a save is not given up.
#[test]
fn thousands_of_styles_are_compared_in_steps_that_follow_their_number() {
    let steps = |count: usize| {
        let mut doc = Document::new_blank();
        let styles = (0..count).map(|at| KeptStyle {
            family: Arc::from("unused:graphic"),
            name: Arc::from(format!("gr{at}")),
            element: Arc::new(element("style:name")),
        });
        doc.ext.make_mut().odf.styles = styles.collect();
        let file = doc.clone();
        let mut walk = super::super::Compare::new(&doc, &file, false, super::super::MAX_STEPS);
        assert_eq!(walk.run(), Ok(()), "{count} styles");
        assert_eq!(walk.tally.count(Class::StyleContent), 0);
        super::super::MAX_STEPS - walk.meter.left()
    };
    let (small, large) = (steps(1_000), steps(4_000));
    assert!(large <= small * 5, "{small} steps for 1,000 styles and {large} for 4,000");
}
