use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::{SWITCH, unsay};
use crate::ext::native::Display;
use crate::write::styling::fx::{Fill, Stands};
use crate::write::styling::shown_looks::ShownGradient;

const TWO: [(u32, f64); 2] = [(0x00ff_0000, 0.0), (0x0000_00ff, 1.0)];

fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    sheet
}

fn shown(dir: u8, angle: f64, stops: &[(u32, f64)]) -> ShownGradient {
    ShownGradient { dir, angle, stops: stops.to_vec(), see_through: None, outline: None }
}

/// The gradient `shown` for a shape that stands upright.
fn followed(sheet: &Sheet, shown: Option<&ShownGradient>) -> Option<Fill> {
    super::followed(sheet, shown, Stands::UPRIGHT)
}

fn name(fill: Option<Fill>) -> Option<String> {
    match fill? {
        Fill::Gradient(key) => Some(key.name()),
        _ => None,
    }
}

/// The name is laid out for the shape's box, one stop is its colour from end to end, and what the name cannot say is no gradient.
#[test]
fn a_shown_gradient_is_named_for_the_box_of_the_shape() {
    let square = sheet(&[("Width", "1"), ("Height", "1")]);
    let wide = sheet(&[("Width", "3"), ("Height", "1")]);
    let slanted = shown(0, std::f64::consts::FRAC_PI_4, &TWO);
    assert_eq!(name(followed(&square, Some(&slanted))).unwrap(), "DiaCraft_20_gradient_20_0_20_450_20_ff0000p146_20_0000ffp854");
    assert_eq!(name(followed(&wide, Some(&slanted))).unwrap(), "DiaCraft_20_gradient_20_0_20_184_20_ff0000p146_20_0000ffp854");
    let one = shown(3, 0.0, &TWO[..1]);
    assert_eq!(name(followed(&square, Some(&one))).unwrap(), "DiaCraft_20_gradient_20_3_20_0_20_ff0000p0_20_ff0000p1000");
    for none in [shown(14, 0.0, &TWO), shown(0, 0.0, &[]), shown(0, 0.0, &[TWO[0]; 11])] {
        assert_eq!(followed(&square, Some(&none)), None, "{none:?}");
    }
    assert_eq!(followed(&square, None), None);
}

/// The markup gives the switch, so the data says that the shape holds none, or its own; a shape that holds it at 1 has it in the markup.
#[test]
fn the_switch_and_the_pattern_the_markup_adds_are_said() {
    let fill = followed(&sheet(&[]), Some(&shown(0, 0.0, &TWO))).unwrap();
    let said = |own: &Sheet, names: &[&'static str]| {
        let (mut names, mut display) = (names.to_vec(), Display::default());
        unsay(own, &fill.ops(), &mut names, &mut display);
        (names, display.adds)
    };
    assert_eq!(said(&sheet(&[("FillPattern", "28")]), &["FillForegnd"]), (vec!["FillForegnd"], vec![SWITCH]));
    assert_eq!(said(&sheet(&[("FillPattern", "28"), (SWITCH, "0")]), &[SWITCH]), (vec![], vec![SWITCH]));
    assert_eq!(said(&sheet(&[(SWITCH, "1")]), &[SWITCH]), (vec![SWITCH], vec!["FillPattern"]));
    // Another program's fill, held for the shape, is not the gradient's.
    let mut display = Display::default();
    unsay(&sheet(&[]), &[], &mut Vec::new(), &mut display);
    assert!(display.adds.is_empty() && display.native.is_empty());
}
