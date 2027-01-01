use diacraft_doc::{Cell, CellName, Master, Page, ShapeType, Value};

use super::*;

/// A drawing of one master of one shape on the root, and `pages` pages, each with an instance of it (`ID` 1) whose own links are `own`.
fn drawing(pages: &[(u32, Links)]) -> Document {
    let mut doc = Document::empty();
    let mut master = Master { id: 7, ..Master::default() };
    let mut shape = Shape::new(1);
    shape.kind = ShapeType::Shape;
    Arc::make_mut(&mut shape.sheet).links = Links { line: Some(0), fill: Some(0), text: Some(0) };
    master.shapes.push(Arc::new(shape));
    doc.masters.push(Arc::new(master));
    for &(id, own) in pages {
        let mut page = Page::new(id, "P");
        let mut instance = Shape::new(1);
        instance.kind = ShapeType::Shape;
        instance.master = Some(7);
        Arc::make_mut(&mut instance.sheet).links = own;
        page.shapes.push(Arc::new(instance));
        doc.pages.push(Arc::new(page));
    }
    doc
}

fn select(doc: &mut Document, page: u32, number: &str) {
    let at = doc.pages.iter().position(|p| p.id == page).unwrap();
    let p = Arc::make_mut(doc.pages.get_mut(at).unwrap());
    for name in SCHEME_CELLS {
        Arc::make_mut(&mut p.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(number)));
    }
}

fn wanted() -> Families {
    Families::from([(MasterShape { master: 7, path: vec![0] }, [true; 3])])
}

fn census<'a>(covered: &'a [u32], held: &'a Families, themed: &[(u32, Vec<u32>)]) -> Census<'a> {
    Census { wanted: wanted(), covered, held, themed: themed.iter().cloned().collect() }
}

#[test]
fn a_master_whose_other_instances_are_on_pages_with_no_theme_can_follow() {
    let doc = drawing(&[(1, Links::default()), (2, Links::default())]);
    let none = Families::new();
    assert_eq!(can_follow(&doc, census(&[1], &none, &[])), wanted(), "page 2 selects no theme");
}

#[test]
fn an_instance_on_another_themed_page_that_reads_through_the_master_keeps_it_and_one_with_a_link_of_its_own_does_not() {
    let mut doc = drawing(&[(1, Links::default()), (2, Links::default())]);
    select(&mut doc, 2, "1001");
    let none = Families::new();
    assert_eq!(can_follow(&doc, census(&[1], &none, &[])), Families::new(), "page 2's instance would change");
    assert_eq!(can_follow(&doc, census(&[], &none, &[(1, vec![0]), (2, vec![0])])), wanted(), "unless the pass themes it");
    let mut doc = drawing(&[(1, Links::default()), (2, Links { line: Some(3), fill: None, text: Some(3) })]);
    select(&mut doc, 2, "1001");
    let only_fill = Families::from([(MasterShape { master: 7, path: vec![0] }, [true, false, true])]);
    assert_eq!(can_follow(&doc, census(&[1], &none, &[])), only_fill, "a family it links itself is not read through the master");
}

#[test]
fn a_shape_that_selects_a_theme_of_its_own_on_a_page_with_none_keeps_the_master() {
    let mut doc = drawing(&[(1, Links::default()), (2, Links::default())]);
    let p = Arc::make_mut(doc.pages.get_mut(1).unwrap());
    let shape = Arc::make_mut(p.shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("ColorSchemeIndex"), Cell::constant(Value::from_text("40")));
    let none = Families::new();
    assert_eq!(can_follow(&doc, census(&[1], &none, &[])), Families::new());
}

#[test]
fn an_uncached_scheme_selector_protects_the_same_master_as_its_saved_value() {
    for (page_cell, value, protects) in [(false, 40, true), (false, 0, false), (false, 65534, false), (true, 0, false), (true, 40, true)] {
        for saved in [true, false] {
            let mut doc = drawing(&[(1, Links::default()), (2, Links::default())]);
            let page = Arc::make_mut(doc.pages.get_mut(1).unwrap());
            let sheet = if page_cell { &mut page.sheet } else { &mut Arc::make_mut(page.shapes.get_mut(0).unwrap()).sheet };
            let cache = saved.then(|| Value::from_text(&value.to_string()));
            Arc::make_mut(sheet).cells.insert(CellName::new("ColorSchemeIndex"), Cell::with_formula(&format!("{value}+0"), cache));
            let found = can_follow(&doc, census(&[1], &Families::new(), &[]));
            assert_eq!(found.is_empty(), protects, "page cell {page_cell}, value {value}, cached {saved}");
        }
    }
}

#[test]
fn what_the_planner_held_on_a_locked_layer_keeps_the_master() {
    let doc = drawing(&[(1, Links::default())]);
    let held = Families::from([(MasterShape { master: 7, path: vec![0] }, [false, true, false])]);
    let left = Families::from([(MasterShape { master: 7, path: vec![0] }, [true, false, true])]);
    assert_eq!(can_follow(&doc, census(&[1], &held, &[])), left);
}

#[test]
fn linking_a_master_writes_its_shape_once_and_takes_the_kept_text_of_the_old_links_away() {
    let mut doc = drawing(&[(1, Links::default())]);
    let m = Arc::make_mut(doc.masters.get_mut(0).unwrap());
    let shape = Arc::make_mut(m.shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).raw.push("LineStyle", "00");
    assert_eq!(link(&mut doc, &wanted(), &mut Figures::new(5)).unwrap(), 3);
    let shape = doc.master(7).unwrap().shapes.get(0).unwrap();
    assert_eq!(shape.sheet.links, Links { line: Some(5), fill: Some(5), text: Some(5) });
    assert!(shape.sheet.raw.iter().all(|(name, _)| name != "LineStyle"));
    assert_eq!(link(&mut doc, &wanted(), &mut Figures::new(5)).unwrap(), 0, "a link it holds is left");
    assert!(
        link(&mut doc, &Families::from([(MasterShape { master: 9, path: vec![0] }, [true; 3])]), &mut Figures::new(5)).is_err(),
        "a master that is not there"
    );
}

/// A `draw:g` may say nothing that a group holds, so its first member that is not deleted answers for it, at any depth.
#[test]
fn a_group_of_an_odg_is_known_by_its_first_member() {
    let of_an_odg = |id: u32| {
        let mut shape = Shape::new(id);
        shape.ext.make_mut().odf.style_name = Some("gr1".into());
        shape
    };
    let around = |id: u32, members: Vec<Shape>| {
        let mut group = Shape::new(id);
        group.kind = ShapeType::Group;
        members.into_iter().for_each(|member| group.children.push(Arc::new(member)));
        group
    };
    let deleted = Shape { del: true, ..Shape::new(9) };
    assert!(from_odg(&of_an_odg(1)));
    assert!(from_odg(&around(1, vec![deleted, around(2, vec![of_an_odg(3)])])));
    assert!(!from_odg(&around(1, vec![Shape::new(2), Shape::new(3)])));
    assert!(!from_odg(&around(1, Vec::new())));
}
