use diacraft_doc::{Cell, CellAddr, RowKey, Sheet, Value};

use super::{of, opacity, same, share_of};
use crate::write::styling::shown_looks::ShownGradient;
use crate::write::styling::stylemap::Val;

/// A sheet whose stops hold the shares `shares`, `None` for a stop with no cell.
fn sheet(shares: &[Option<f64>]) -> Sheet {
    let mut sheet = Sheet::default();
    for (ix, share) in (0_u32..).zip(shares) {
        let mut put = |name: &str, value: f64| {
            let at = CellAddr::in_row("FillGradient", None, RowKey::Ix(ix), name);
            sheet.set_cell(&at, Cell::constant(Value::number9(value))).unwrap();
        };
        put("GradientStopPosition", f64::from(ix));
        if let Some(share) = share {
            put("GradientStopColorTrans", *share);
        }
    }
    sheet
}

#[test]
fn stops_that_are_alike_have_one_see_through() {
    assert_eq!(of(&sheet(&[Some(0.5), Some(0.5)]), None), Some(0.5));
    assert_eq!(of(&sheet(&[None, Some(0.0)]), None), Some(0.0), "a stop with no cell lets nothing through");
    assert_eq!(of(&sheet(&[Some(0.3), Some(0.7)]), None), None);
    assert_eq!(of(&sheet(&[None, Some(0.7)]), None), None);
    assert_eq!(of(&sheet(&[]), None), None);
    assert_eq!(of(&sheet(&[Some(1.5), Some(1.5)]), None), None, "no share");
}

#[test]
fn the_shown_gradient_says_it_before_the_rows() {
    let shown = ShownGradient { see_through: Some(0.25), ..ShownGradient::default() };
    assert_eq!(of(&sheet(&[Some(0.5), Some(0.5)]), Some(&shown)), Some(0.25));
    assert_eq!(of(&sheet(&[Some(0.5), Some(0.5)]), Some(&ShownGradient::default())), None);
}

#[test]
fn a_share_is_said_as_its_complement_and_read_back() {
    assert_eq!(opacity(0.25), Some(Val::Text("75%".to_owned())));
    assert_eq!(opacity(0.0), Some(Val::Text("100%".to_owned())));
    assert_eq!(opacity(1.5), None);
    assert!(same(share_of(&Val::Text("70%".to_owned())).unwrap(), 0.3));
    assert_eq!(share_of(&Val::Remove), None);
}
