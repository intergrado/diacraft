//! A style that the drawing holds whole is looked for in the file, but where the file's shapes alone name it.

use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape};

use crate::io::check::{Class, Rewritten, Said};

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

/// A drawing whose page keeps an element that names the style `Held`, and which holds that style as one of `family` that no shape names.
fn with_notes(family: &str) -> Document {
    let mut doc = with_style(Document::new_blank(), family);
    let page = Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
    let notes =
        RawElement { name: Arc::from("presentation:notes"), attrs: RawAttrs::new(), children: vec![RawNode::Element(element("draw:style-name"))] };
    page.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(notes));
    doc
}

fn with_style(mut doc: Document, family: &str) -> Document {
    let style = KeptStyle { family: Arc::from(family), name: Arc::from("Held"), element: Arc::new(element("style:name")) };
    doc.ext.make_mut().odf.styles.push(style);
    doc
}

/// What the check counts after a save of `drawing` into the file that was last saved as `last`, where the file is `Document::new_blank` now, and what it tells the next save.
fn after_a_save(drawing: &Document, last: &Document, earlier: &Rewritten) -> (u64, Rewritten) {
    let file = Document::new_blank();
    let budget = super::super::budget(drawing, &file);
    let mut walk = super::super::Compare::new(drawing, &file, false, budget).for_splice(Some(last), earlier, &Said::default());
    assert_eq!(walk.run(), Ok(()));
    (walk.tally.count(Class::StyleContent), walk.rewrote())
}

#[test]
fn a_style_that_left_the_file_with_the_page_that_named_it_is_no_loss_in_that_save_and_those_after_it() {
    for family in ["unused:graphic", "unused:list-style"] {
        let without_the_page = with_style(Document::new_blank(), family);
        let (told, earlier) = after_a_save(&without_the_page, &with_notes(family), &Rewritten::default());
        assert_eq!(told, 0, "{family}");
        assert_eq!(after_a_save(&without_the_page, &without_the_page, &earlier).0, 0, "{family}, the save after it");
        // The page is back: the file lacks a style that it names.
        assert_eq!(after_a_save(&with_notes(family), &without_the_page, &earlier).0, 1, "{family}, named again");
        assert_eq!(after_a_save(&without_the_page, &without_the_page, &Rewritten::default()).0, 1, "{family}, which nothing named");
    }
    // A page is in `content.xml`, and a style of `styles.xml` is not the one that it names.
    let of_styles = with_style(Document::new_blank(), "unused-styles:graphic");
    assert_eq!(after_a_save(&of_styles, &with_notes("unused-styles:graphic"), &Rewritten::default()).0, 1);
}
