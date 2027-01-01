use std::sync::Arc;

use diacraft_doc::{Cell, Master, Shape, Style};

use super::super::tests::{number, sheet};
use super::*;

const STYLE: u32 = 3;
const MASTER: u32 = 7;

/// A page that holds the cells `cells`.
fn page(cells: &[(&str, Cell)]) -> Page {
    let mut page = Page::new(1, "page");
    page.sheet = Arc::new(sheet(cells));
    page
}

fn style(id: u32, cells: &[(&str, Cell)]) -> Arc<Style> {
    Arc::new(Style { id, sheet: Arc::new(sheet(cells)), ..Style::default() })
}

/// The master of `id`: a group (the shape 1) with a member (the shape 2) that holds `cells`.
fn master(id: u32, cells: &[(&str, Cell)]) -> Arc<Master> {
    let mut member = Shape::new(2);
    member.sheet = Arc::new(sheet(cells));
    let mut group = Shape::new(1);
    group.children = ShapeList::from_vec(vec![Arc::new(member)]);
    Arc::new(Master { id, shapes: ShapeList::from_vec(vec![Arc::new(group)]), ..Master::default() })
}

/// A drawing with a root style, a style sheet with a shadow and a master whose member has one, each made anew as a file read again gives them.
fn drawing() -> Document {
    let mut doc = Document::empty();
    doc.styles.push(style(0, &[]));
    doc.styles.push(style(STYLE, &[("ShdwPattern", number(1.0)), ("LineWeight", number(0.01))]));
    doc.masters.push(master(MASTER, &[("ShdwPattern", number(1.0)), ("ShdwForegnd", Cell::constant(Value::from_text("#102030")))]));
    doc
}

/// Whether `doc` gives a page with no shadow cell another shadow than the drawing of the file does, and the steps it took.
fn changed(doc: &Document) -> (bool, u64) {
    let base = drawing();
    let mut steps = 0;
    let changed = ShadowDefaults::new(doc, &base).changed_for(&page(&[]), &page(&[]), &mut steps);
    (changed, steps)
}

#[test]
fn a_drawing_read_again_gives_the_same_shadows_and_each_sheet_is_a_step() {
    let (is_changed, steps) = changed(&drawing());
    assert!(!is_changed);
    // The page, the two style sheets, the master and its two shapes.
    assert_eq!(steps, 6);
}

#[test]
fn a_shadow_cell_of_the_page_alone_changes_what_its_shapes_show() {
    let (doc, base) = (drawing(), drawing());
    let defaults = ShadowDefaults::new(&doc, &base);
    let asked = |now: &[(&str, Cell)], was: &[(&str, Cell)]| defaults.changed_for(&page(now), &page(was), &mut 0);
    let offset = |inches: f64| [("ShdwOffsetX", number(inches))];
    assert!(asked(&offset(0.2), &offset(0.1)));
    assert!(asked(&offset(0.2), &[]), "a cell the page did not hold");
    assert!(asked(&[("ShdwType", number(3.0))], &[]));
    assert!(!asked(&[("ShdwOffsetX", Cell::constant(Value::from_text("0.10")))], &offset(0.1)), "the same number, written another way");
    assert!(!asked(&[("PageWidth", number(20.0))], &[("PageWidth", number(11.0))]), "a cell no shadow is drawn with");
}

#[test]
fn a_style_sheet_that_gives_another_shadow_or_none_at_all_changes_it_and_its_other_cells_do_not() {
    let with = |cells: &[(&str, Cell)]| {
        let mut doc = drawing();
        *doc.styles.get_mut(1).unwrap() = style(STYLE, cells);
        changed(&doc).0
    };
    assert!(with(&[("ShdwPattern", number(0.0))]), "the shadow turned off");
    assert!(with(&[("ShdwPattern", number(1.0)), ("ShapeShdwOffsetX", number(0.1))]));
    assert!(with(&[("ShdwPattern", number(1.0)), ("EnableFillProps", number(0.0))]), "a style sheet that gives no fill any more");
    assert!(!with(&[("ShdwPattern", number(1.0)), ("LineWeight", number(0.5))]), "another line");
    let mut linked = drawing();
    Arc::make_mut(&mut Arc::make_mut(linked.styles.get_mut(1).unwrap()).sheet).links.fill = Some(0);
    assert!(changed(&linked).0, "a link to another style sheet");
}

#[test]
fn a_shape_inside_a_group_of_a_master_changes_it_and_its_other_cells_do_not() {
    let with = |cells: &[(&str, Cell)]| {
        let mut doc = drawing();
        *doc.masters.get_mut(0).unwrap() = master(MASTER, cells);
        changed(&doc).0
    };
    let colour = |text: &str| ("ShdwForegnd", Cell::constant(Value::from_text(text)));
    assert!(with(&[("ShdwPattern", number(1.0)), colour("#aa0000")]));
    assert!(!with(&[("ShdwPattern", number(1.0)), colour("#102030"), ("Width", number(3.0))]), "a master of another size");
    let mut emptied = drawing();
    Arc::make_mut(emptied.masters.get_mut(0).unwrap()).shapes = ShapeList::default();
    assert!(changed(&emptied).0, "a master with other shapes");
}

#[test]
fn a_style_sheet_or_a_master_taken_away_changes_it_and_one_that_is_added_does_not() {
    let mut added = drawing();
    added.styles.push(style(9, &[("ShdwPattern", number(1.0))]));
    added.masters.push(master(8, &[("ShdwPattern", number(1.0))]));
    assert!(!changed(&added).0, "no shape of the file names it");
    let taken: [fn(&mut Document); 2] =
        [|doc| doc.styles = SharedVec::from_vec(vec![style(0, &[])]), |doc| doc.masters = SharedVec::from_vec(Vec::new())];
    for take in taken {
        let mut doc = drawing();
        take(&mut doc);
        assert!(changed(&doc).0);
    }
}

#[test]
fn the_style_sheets_and_the_masters_are_looked_at_once_for_all_the_pages() {
    let (doc, base) = (drawing(), drawing());
    let defaults = ShadowDefaults::new(&doc, &base);
    let mut steps = 0;
    for _ in 0..100 {
        assert!(!defaults.changed_for(&page(&[]), &page(&[]), &mut steps));
    }
    assert_eq!(steps, 6 + 99);
}

#[test]
fn the_markup_of_a_style_sheet_says_a_cell_by_its_value_and_an_empty_one_says_none() {
    let (doc, base) = (drawing(), drawing());
    let native = |cells: &[(&str, Cell)]| NativeStyle { sheet: Arc::new(sheet(cells)), ..NativeStyle::default() };
    let one = Value::from_text("1");
    // The root says nothing, and the style sheet says its shadow as another program wrote it.
    let green = Cell::constant(Value::from_text("#00aa00"));
    let file = [native(&[]), native(&[("ShdwPattern", number(1.0)), ("ShdwForegnd", green)])];
    let defaults = ShadowDefaults::new(&doc, &base);
    assert!(defaults.said(&file, (STYLE, "ShdwPattern"), &one));
    assert!(defaults.said(&file, (STYLE, "ShdwForegnd"), &Value::from_text("#00AA00")));
    assert!(!defaults.said(&file, (STYLE, "ShdwForegnd"), &Value::from_text("#102030")), "another colour than its markup has");
    assert!(!defaults.said(&file, (STYLE, "ShdwPattern"), &Value::from_text("0")), "another number");
    assert!(!defaults.said(&file, (STYLE, "ShdwForegndTrans"), &Value::from_text("0.4")), "a cell its markup has not");
    assert!(!defaults.said(&file, (0, "ShdwPattern"), &one));
    assert!(!defaults.said(&file, (99, "ShdwPattern"), &one), "a style sheet the save adds is an empty common style");
    // A flat drawing has no document file: its markup says what a style sheet holds.
    assert!(ShadowDefaults::new(&doc, &base).said(&[], (STYLE, "ShdwPattern"), &one));
}

#[test]
fn the_drawing_of_the_file_with_one_page_holds_the_page_as_it_is_given() {
    let (doc, mut base) = (drawing(), drawing());
    base.pages.push(Arc::new(Page::new(1, "as the file has it")));
    base.pages.push(Arc::new(Page::new(2, "another")));
    let saved = page(&[("ShdwOffsetX", number(0.2))]);
    let alone = ShadowDefaults::new(&doc, &base).file_with(&saved);
    assert_eq!(alone.pages.len(), 1);
    assert_eq!(alone.pages.get(0).map(|page| &**page), Some(&saved));
    assert_eq!((alone.styles, alone.masters), (base.styles, base.masters));
}
