use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Style, Value};

use super::*;

/// A shape of the `ID` `id` with the members `children`, whose text style is `text` and whose master is `master`.
fn shape(id: u32, children: Vec<Arc<Shape>>, text: Option<u32>, master: Option<u32>) -> Shape {
    let mut shape = Shape { id, children: children.into_iter().collect(), master, ..Shape::default() };
    Arc::make_mut(&mut shape.sheet).links.text = text;
    shape
}

/// A drawing whose style sheet 1 gives a left margin of 0.4, and whose page holds a group on the root (1) with a group on the style sheet (2) in it, one on a style sheet that is not there (3), and an
/// instance of a master (4).
fn drawing() -> Document {
    let member = |id: u32| Arc::new(shape(id, Vec::new(), None, None));
    let mut doc = Document::new_blank();
    let mut style = Style { id: 1, ..Style::default() };
    Arc::make_mut(&mut style.sheet).cells.insert(CellName::new("LeftMargin"), Cell::constant(Value::from_number(0.4).expect("a number")));
    doc.styles.push(Arc::new(style));
    let inner = Arc::new(shape(2, vec![member(20)], Some(1), None));
    let mut page = Page::new(0, "page1");
    for group in [shape(1, vec![inner], None, None), shape(3, vec![member(30)], Some(9), None), shape(4, vec![member(40)], None, Some(5))] {
        page.shapes.push(Arc::new(group));
    }
    doc.pages = std::iter::once(Arc::new(page)).collect();
    doc
}

/// A group has its margins from its text style, and from the root where that says none.
#[test]
fn a_group_has_the_margins_of_its_text_style_and_then_of_the_root() {
    let doc = drawing();
    let resolver = Resolver::new(&doc);
    let usual = UsualBlock::new(&resolver, doc.pages.get(0).expect("the page"));
    let mut steps = Steps::new(1_000);
    let mut is = |id: u32, name: &str, value: f64| usual.is(id, name, value, &mut steps);
    for (id, left) in [(1, 0.055_555_56), (2, 0.4), (3, 0.055_555_56)] {
        assert!(is(id, "LeftMargin", left) && is(id, "LeftMargin", left + 1e-9) && !is(id, "LeftMargin", left + 0.001), "the group {id}");
        assert!(is(id, "TopMargin", 0.055_555_56) && is(id, "VerticalAlign", 1.0) && !is(id, "VerticalAlign", 0.0), "the group {id}");
        assert!(!is(id, "NoSuchCell", 0.0), "a cell that nothing gives a value: the group {id}");
    }
    assert!(!is(4, "LeftMargin", 0.055_555_56), "an instance has its margins from its master");
    assert!(!is(20, "LeftMargin", 0.055_555_56) && !is(7, "LeftMargin", 0.055_555_56), "a shape that is no group, and one that is not there");
}

/// The page is walked once, a step for each shape, and with no steps left nothing is what a group has anyway.
#[test]
fn the_groups_are_found_once_and_never_past_the_steps() {
    let doc = drawing();
    let resolver = Resolver::new(&doc);
    let page = doc.pages.get(0).expect("the page");
    let mut steps = Steps::new(100);
    let usual = UsualBlock::new(&resolver, page);
    assert_eq!(steps.left(), 100, "a page that nobody asks about costs nothing");
    assert!(usual.is(1, "LeftMargin", 0.055_555_56, &mut steps));
    assert_eq!(steps.left(), 100 - 7 - 1, "seven shapes, and the look at one cell");
    assert!(usual.is(2, "LeftMargin", 0.4, &mut steps));
    assert_eq!(steps.left(), 100 - 7 - 2);
    assert!(!UsualBlock::new(&resolver, page).is(1, "LeftMargin", 0.055_555_56, &mut Steps::new(3)));
    assert!(!UsualBlock::new(&resolver, page).is(1, "LeftMargin", 0.055_555_56, &mut Steps::new(7)));
}
