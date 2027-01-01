use super::*;
use crate::ext::native::reads_back;

/// A group `side` by `side` that holds `members`.
fn group(id: u32, side: f64, members: Vec<Shape>) -> Shape {
    let mut shape = Shape::new(id);
    for name in ["Width", "Height"] {
        let value = Cell::read(None, Some(&side.to_string()), None, None, &mut 64);
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), value);
    }
    shape.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    shape
}

#[test]
fn a_member_off_by_twice_what_its_groups_were_allowed_is_refused() {
    let shapes = ShapeList::from_vec(vec![
        Arc::new(group(1, 4.0, vec![Shape::new(2)])),
        Arc::new(group(3, 4.0, vec![group(4, 2.0, vec![Shape::new(5)])])),
        Arc::new(Shape::new(6)),
    ]);
    let index = places_off(&shapes);
    let cell = |value: f64| Cell::read(None, Some(&value.to_string()), None, None, &mut 64);
    let mut carried = Tier2::default();
    carried.cells.insert(CellName::new("PinY"), cell(0.5));
    let check = |id: u32, by: f64| {
        let mut read = Shape::new(id);
        Arc::make_mut(&mut read.sheet).cells.insert(CellName::new("PinY"), cell(0.5 + by));
        reads_back(&carried, &read, index[&id].1, &mut 0)
    };
    // A member of a group has that group's share; a member of a group in a group has both, and so has the inner group, whose place its members say.
    for (id, allowed) in [(2, 1e-6), (4, 2e-6), (5, 2e-6)] {
        assert_eq!(index[&id].1, allowed, "shape {id}");
        assert_eq!(check(id, 0.9 * allowed), Ok(()), "shape {id}");
        assert_eq!(check(id, 2.0 * allowed), Err("a cell"), "shape {id}");
        assert_eq!(check(id, -2.0 * allowed), Err("a cell"), "shape {id}");
    }
    for id in [1, 3, 6] {
        assert_eq!(check(id, 2e-9), Err("a cell"), "shape {id} is in no group");
    }
}

#[test]
fn the_refusal_names_the_first_cell_that_the_check_refuses_with_both_values_of_a_place() {
    let cell = |value: &str| Cell::read(None, Some(value), None, None, &mut 64);
    let mut carried = Tier2::default();
    carried.cells.insert(CellName::new("PinX"), cell("0.5"));
    carried.cells.insert(CellName::new("Width"), cell("2"));
    let mut read = Shape::new(1);
    let held = &mut Arc::make_mut(&mut read.sheet).cells;
    held.insert(CellName::new("PinX"), cell("0.500000002"));
    held.insert(CellName::new("Width"), cell("3"));
    assert_eq!(named("a cell", &carried, &read, 1e-6), "a cell (Width: 2, and 3 in the file)");
    assert_eq!(named("a cell", &carried, &read, 0.0), "a cell (PinX: 0.5, and 0.500000002 in the file)");
}

#[test]
fn a_refusal_never_holds_what_a_person_wrote() {
    let cell = |value: &str| Cell::read(None, Some(value), None, None, &mut 64);
    for (name, was, is) in [("Comment", "Call Ana", "Call"), ("Comment", "5551234", "0"), ("PinX", "Call Ana", "0.4")] {
        let mut carried = Tier2::default();
        carried.cells.insert(CellName::new(name), cell(was));
        let mut read = Shape::new(1);
        assert_eq!(named("a cell", &carried, &read, 0.0), format!("a cell ({name})"), "gone from the file");
        Arc::make_mut(&mut read.sheet).cells.insert(CellName::new(name), cell(is));
        assert_eq!(named("a cell", &carried, &read, 0.0), format!("a cell ({name})"));
    }
}
