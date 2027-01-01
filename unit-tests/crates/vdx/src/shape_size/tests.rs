use diacraft_doc::{Cell, CellName, Value};

use super::*;

/// Style `id`, based on `bases` by line, fill and text, that states the cells of `cells`.
fn style(id: u32, bases: [Option<u32>; 3], cells: &[&str]) -> Arc<Style> {
    let [line, fill, text] = bases;
    let mut sheet = Sheet { links: Links { line, fill, text }, ..Sheet::default() };
    for name in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text("1")));
    }
    Arc::new(Style { id, sheet: Arc::new(sheet), ..Style::default() })
}

/// A cell a style states is stated by every style based on it, by any of the three links and however far, also round a circle of them.
#[test]
fn a_cell_spreads_from_a_style_to_those_based_on_it() {
    let styles = [
        style(1, [None, None, Some(2)], &["LocPinY"]),
        style(2, [None, Some(3), None], &[]),
        style(3, [Some(4), None, None], &["Height"]),
        style(4, [Some(1), Some(99), None], &[]),
        style(5, [None, None, None], &[]),
    ];
    let sizes = style_sizes(&styles);
    let both = [false, true, false, true];
    for id in [1, 2, 3, 4] {
        assert_eq!(sizes.get(&id), Some(&both), "style {id}");
    }
    assert_eq!(sizes.get(&5), Some(&[false; 4]));
    assert_eq!(sizes.get(&99), None);
}
