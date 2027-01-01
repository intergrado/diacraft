use std::sync::Arc;

use super::*;

#[test]
fn a_cell_is_put_under_its_name_in_place_of_the_cell_of_that_name() {
    let mut cells = Cells::new();
    cells.put("Width", Cell::number(1.0));
    cells.put("Width", Cell::number(2.0));
    assert_eq!(cells.len(), 1);
    assert_eq!(cells.get("Width"), Some(&Cell::number(2.0)));
}

#[test]
fn putting_a_cell_keeps_the_order_the_cells_were_read_in() {
    let mut cells = Cells::new();
    cells.insert_read(CellName::new("Y"), Cell::number(1.0));
    cells.put("X", Cell::number(2.0));
    assert_eq!(cells.read_order(), Some(&[CellName::new("Y")][..]));
    assert_eq!(cells.get("X"), Some(&Cell::number(2.0)));
}

#[test]
fn a_place_in_made_order_puts_a_later_cell_where_a_made_place_does() {
    let mut cells = Cells::new();
    for name in ["TxtHeight", "TxtWidth", "ObjType"] {
        cells.insert_read(CellName::new(name), Cell::default());
    }
    cells.remove("TxtWidth");
    cells.forget_read_order_if_as_new(CellPlace::Sheet);
    assert!(cells.read_order().is_none());

    cells.put("TxtAngle", Cell::default());
    assert_eq!(names(&cells), ["TxtAngle", "TxtHeight", "ObjType"]);
}

#[test]
fn a_place_in_another_order_keeps_its_list_and_puts_a_later_cell_last() {
    let mut cells = Cells::new();
    let read = Arc::new(["ObjType", "TxtHeight"].map(CellName::new).to_vec());
    for name in read.iter() {
        cells.put(name.as_str(), Cell::default());
    }
    cells.set_read_order(Some(Arc::clone(&read)));
    cells.forget_read_order_if_as_new(CellPlace::Sheet);
    assert!(Arc::ptr_eq(cells.read_order_list().unwrap(), &read));

    cells.put("TxtAngle", Cell::default());
    assert_eq!(names(&cells), ["ObjType", "TxtHeight", "TxtAngle"]);
}

#[test]
fn an_empty_place_can_forget_its_read_order() {
    let mut cells = Cells::new();
    cells.set_read_order(Some(Arc::default()));
    cells.forget_read_order_if_as_new(CellPlace::Sheet);
    assert!(cells.read_order().is_none());
}

#[test]
fn a_made_place_keeps_its_written_order() {
    let mut cells = Cells::new();
    cells.put("ObjType", Cell::default());
    cells.put("TxtHeight", Cell::default());
    cells.forget_read_order_if_as_new(CellPlace::Sheet);
    assert!(cells.read_order().is_none());
    assert_eq!(names(&cells), ["TxtHeight", "ObjType"]);
}

fn names(cells: &Cells) -> Vec<&str> {
    cells.written(CellPlace::Sheet).into_iter().map(|(name, _)| name.as_str()).collect()
}

/// Every list of up to three names read, with repeats, against every set of the pool's names held, in each kind of place: the place found without the written list is the place of
/// the name in it. The pool holds three of the ten transform cells (a new one of them moves the read ones), two cells of the index, one a row section orders and one no list names.
#[test]
fn the_place_of_a_cell_is_its_place_in_the_written_list() {
    const POOL: [&str; 7] = ["PinX", "Height", "Angle", "LineWeight", "FillForegnd", "Value", "Zz"];
    let longer = |lists: &[Vec<&'static str>]| -> Vec<Vec<&'static str>> {
        lists.iter().flat_map(|list| POOL.iter().map(move |name| list.iter().chain([name]).copied().collect())).collect()
    };
    let none = vec![Vec::new()];
    let one = longer(&none);
    let two = longer(&one);
    let three = longer(&two);
    let places = [CellPlace::Sheet, CellPlace::Section, CellPlace::Row("Property")];
    let mut compared = 0usize;
    for read in none.iter().chain(&one).chain(&two).chain(&three) {
        for held in 0u32..(1 << POOL.len()) {
            let mut cells = Cells::new();
            for (k, name) in POOL.iter().enumerate() {
                if held & (1 << k) != 0 {
                    cells.put(name, Cell::default());
                }
            }
            if !read.is_empty() {
                cells.set_read_order(Some(Arc::new(read.iter().map(|name| CellName::new(name)).collect())));
            }
            for place in places {
                let written = cells.written_names(place);
                for name in POOL {
                    let expected = written.iter().position(|held| held.as_str() == name);
                    assert_eq!(cells.written_position(name, place), expected, "{name} of {held:#b}, read {read:?}, in {place:?}");
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, (1 + 7 + 49 + 343) * 128 * 3 * 7);
}
