use super::super::{find, find_within};
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Page, Shape, ShapeList, Value};

/// A member of an instance: its number, the shape of the master that it stands for, and the cells it holds.
type Member<'a> = (u32, u32, &'a [(&'a str, Cell)]);

fn shape(id: u32, cells: &[(&str, Cell)], children: Vec<Shape>) -> Shape {
    let mut shape = Shape::new(id);
    for (name, cell) in cells {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell.clone());
    }
    shape.children = ShapeList::from_vec(children.into_iter().map(Arc::new).collect());
    shape
}

fn formula(text: &str) -> Cell {
    Cell::with_formula(text, Some(Value::from_text("1")))
}

fn inherited() -> Cell {
    Cell::inherited(Some(Value::from_text("1")))
}

/// A master with the number 7: a group numbered 5 whose member 6 is as wide as the group, whose member 8 names itself alone, and whose member 9 has a look that reads the group.
fn group_master() -> Master {
    let members = vec![
        shape(6, &[("Width", formula("Sheet.5!Width")), ("PinX", formula("Sheet.5!Width*0.5"))], Vec::new()),
        shape(8, &[("Width", formula("Sheet.8!Height*2")), ("LocPinX", formula("Width*0.5"))], Vec::new()),
        shape(9, &[("LineWeight", formula("Sheet.5!LineWeight"))], Vec::new()),
    ];
    Master { id: 7, shapes: ShapeList::from_vec(vec![Arc::new(shape(5, &[("LocPinX", formula("Width*0.5"))], members))]), ..Master::default() }
}

/// A drawing of one page with `shapes`, and [`group_master`].
fn drawing(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(group_master()));
    let mut page = Page::new(1, "Page-1");
    page.shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc.pages.push(Arc::new(page));
    doc
}

/// An instance of the master numbered `id`, with `members`.
fn instance(id: u32, members: &[Member]) -> Shape {
    let members = members.iter().map(|(id, of, cells)| Shape { master_shape: Some(*of), ..shape(*id, cells, Vec::new()) }).collect();
    Shape { master: Some(7), ..shape(id, &[("LocPinX", inherited())], members) }
}

#[test]
fn a_member_whose_master_reads_the_group_for_its_width_is_counted_where_it_takes_that_width() {
    let counted = |cells: &[(&str, Cell)], of: u32| find(&drawing(vec![instance(20, &[(21, of, cells)])])).cross_shape_formulas;
    assert_eq!(counted(&[("Width", inherited())], 6), 1);
    assert_eq!(counted(&[("Width", inherited()), ("PinX", inherited())], 6), 1, "a shape is counted once");
    assert_eq!(
        counted(&[("Width", formula("2")), ("Height", inherited())], 6),
        0,
        "it has a width of its own, and its height is no formula of the master's"
    );
    assert_eq!(counted(&[("Width", inherited()), ("LocPinX", inherited())], 8), 0, "a formula that names its own shape");
    assert_eq!(counted(&[("LineWeight", inherited())], 9), 0, "the look is the master's, and the file has it");
    assert_eq!(counted(&[("Width", inherited())], 99), 0, "the master has no such shape");
}

#[test]
fn an_instance_and_a_shape_of_no_master_are_no_trigger() {
    assert_eq!(find(&drawing(vec![instance(20, &[])])).cross_shape_formulas, 0);
    let alone = Shape { master_shape: Some(6), ..shape(30, &[("Width", inherited())], Vec::new()) };
    assert_eq!(find(&drawing(vec![alone])).cross_shape_formulas, 0);
    let mut lost = instance(20, &[(21, 6, &[("Width", inherited())])]);
    lost.master = Some(8);
    assert_eq!(find(&drawing(vec![lost])).cross_shape_formulas, 0, "a master that the drawing does not hold");
}

#[test]
fn a_member_of_a_group_in_the_instance_takes_the_same_master_and_an_instance_in_it_its_own() {
    let member = Shape { master_shape: Some(6), ..shape(22, &[("Width", inherited())], Vec::new()) };
    let mut outer = instance(20, &[]);
    outer.children = ShapeList::from_vec(vec![Arc::new(shape(21, &[], vec![member.clone()]))]);
    assert_eq!(find(&drawing(vec![outer.clone()])).cross_shape_formulas, 1);
    let mut other = shape(21, &[], vec![member]);
    other.master = Some(8);
    outer.children = ShapeList::from_vec(vec![Arc::new(other)]);
    assert_eq!(find(&drawing(vec![outer])).cross_shape_formulas, 0, "the nearest shape with a master is of another");
}

/// The master is read once, however many of it the page holds: each instance costs its own cells alone.
#[test]
fn the_steps_of_an_instance_do_not_hold_those_of_its_master() {
    let page = |count: u32| drawing((0..count).map(|at| instance(100 + at * 2, &[(101 + at * 2, 6, &[("Width", inherited())])])).collect());
    let steps = |count: u32| find(&page(count)).steps;
    let (first, each) = (steps(1), steps(2) - steps(1));
    assert_eq!(each, 4, "two shapes and a cell of each");
    assert_eq!(steps(1_000), first + 999 * each);
    let all = find(&page(2));
    assert_eq!((all.cross_shape_formulas, all.stopped), (2, false));
    for most in 0..first {
        assert!(find_within(&page(1), most).stopped, "{most} steps of {first}");
    }
}
