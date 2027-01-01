//! Items that do not read, V218, and files that ask much of a reader by them.

use diacraft_odg::Limits;

use super::two_members::{self, Form, SEVEN, TwoMembers, member};
use super::{Slot, frame, inherited, warned};

/// 11 as its markup gives it: its pin in its middle.
fn of_the_markup() -> Vec<(&'static str, Slot, f64)> {
    let own = |text: &str| Slot::Own(text.to_owned());
    vec![
        ("PinX", Slot::Number, 1.8),
        ("PinY", Slot::Number, 0.8),
        ("LocPinX", own("Width*0.5"), 0.1),
        ("LocPinY", own("Height*0.5"), 0.1),
        ("Width", Slot::Number, 0.2),
        ("Height", Slot::Number, 0.2),
    ]
}

/// V218.
#[test]
fn an_item_that_does_not_read_leaves_the_markups_frame() {
    let whole = [
        "2 m.91efb0fdd3648ba6 c.PinX=1.7".to_owned(),
        "1 m.91EFB0FDD3648BA6 c.PinX=1.7".to_owned(),
        "1 m.91efb0fdd3648ba6".to_owned(),
        "1  m.91efb0fdd3648ba6 c.PinX=1.7".to_owned(),
    ];
    let long = format!("c.PinX={}", "1".repeat(512 * 1024));
    let tokens = [
        "c.PinX=1.7 c.PinX=1.7",
        "c.PinY=0.7 c.PinX=1.7",
        "c.PinX",
        "c.PinX=",
        "c.PinX=1_2E7",
        "i.PinX",
        "c.Rounding=0",
        // Shape 7 of the master has no formula for it.
        "c.Angle=0",
        &long,
    ];
    for item in whole.into_iter().chain(tokens.map(|tokens| format!("1 m.{SEVEN} {tokens}"))) {
        let said: String = item.chars().take(60).collect();
        let (doc, report) = TwoMembers::new().with(1, |m| m.item = item).read(Form::Item);
        assert_eq!(frame(member(&doc, 1)), of_the_markup(), "{said}");
        assert_eq!(member(&doc, 1).master_shape, Some(7), "{said}");
        assert_eq!(warned(&report), (0, 1), "{said}: {:?}", report.warnings);
        assert_eq!(frame(member(&doc, 0)), inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]), "{said}");
    }
}

/// The last: a value that is no number, or none that is finite, reads as it does in `cells`.
#[test]
fn a_value_that_is_no_number_reads_as_in_the_long_form() {
    for text in ["nan", "1e999", "~"] {
        let drawing = TwoMembers::new().with(1, |m| {
            m.item = m.item.replace("c.Width=0.2", &format!("c.Width={text}"));
            let value = if text == "~" { String::new() } else { format!(r#" V="{text}""#) };
            m.cells = m.cells.replace(r#"N="Width" V="0.2""#, &format!(r#"N="Width"{value}"#));
        });
        let ((is, _), (was, _)) = (drawing.read(Form::Item), drawing.read(Form::Long));
        let width = |doc| {
            let cell = member(doc, 1).sheet.cells.get("Width").cloned().unwrap();
            (cell.value.map(|value| value.text().to_owned()), cell.unit)
        };
        assert_eq!(width(&is), width(&was), "{text}");
    }
}

/// A master whose formulas name their own shape, or one another in a ring, is held as any other: a reader works out no formula.
#[test]
fn a_master_whose_formula_names_itself_reads() {
    let mut drawing = TwoMembers::new();
    drawing.master = two_members::master(&two_members::seventh("Sheet.7!PinX+Sheet.6!PinX"));
    let stamp = {
        let (doc, _) = drawing.read(Form::Item);
        diacraft_odg::test_support::stamps::master_frame(doc.masters.get(0).unwrap().shapes.get(0).unwrap().children.get(1).unwrap())
    };
    let linked = drawing.with(1, |m| m.item = m.item.replace(SEVEN, &stamp));
    let (doc, report) = linked.read(Form::Item);
    assert_eq!(frame(member(&doc, 1)), inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]));
    assert_eq!(warned(&report), (0, 0));
    // The member loses its link, and its place names itself by the page's name.
    let (doc, _) = linked.with(1, |m| m.path = m.path.replacen("21600", "21000", 1)).read(Form::Item);
    assert_eq!(frame(member(&doc, 1)).first(), Some(&("PinX", Slot::Own("Sheet.11!PinX+Sheet.10!PinX".to_owned()), 1.7)));
}

/// Shape 10, and 300 members that have `formula` for their `PinX` from the master.
fn members_with(formula: &str) -> TwoMembers {
    let mut drawing = TwoMembers::new();
    drawing.master = two_members::master(&two_members::seventh(formula));
    let stamp = {
        let (doc, _) = drawing.read(Form::Item);
        diacraft_odg::test_support::stamps::master_frame(doc.masters.get(0).unwrap().shapes.get(0).unwrap().children.get(1).unwrap())
    };
    let one = drawing.members.get(1).unwrap().clone();
    drawing.members.truncate(1);
    for at in 0..300 {
        let mut m = two_members::Member { id: 11 + at, ..one.clone() };
        m.item = m.item.replace(SEVEN, &stamp).replace("c.PinX=1.7", &format!("c.PinX=1.7{at:04}1"));
        drawing.members.push(m);
    }
    drawing
}

/// The names in a formula are looked through for each member of an instance in which a link was lost, at an item for each name: a small file cannot make a reader go through a long formula thousands of
/// times for nothing.
#[test]
fn the_names_in_a_formula_are_charged_for_each_member() {
    const NAMES: u64 = 2_000;
    let names: Vec<String> = (0..NAMES).map(|at| format!("Sheet.{}!Width", 1_000 + at)).collect();
    let items = |drawing: &TwoMembers| drawing.read(Form::Item).1.work.items;
    let drawing = members_with(&format!("SUM({})", names.join(",")));
    let linked = items(&drawing);
    let lost = items(&drawing.with(0, |m| m.path = m.path.replacen("21600", "21000", 1)));
    assert!(lost >= linked + 300 * NAMES, "{lost} against {linked}");
}

/// Thousands of members with a value of their own each, all of which lost their link to one long formula: every copy is charged, so that a small file cannot make many formulas for nothing.
#[test]
fn a_copy_of_a_formula_is_charged() {
    let long = format!("Sheet.5!Width{}", "+Sheet.5!Width".repeat(70));
    let mut drawing = members_with(&long);
    let bytes = |drawing: &TwoMembers| drawing.drawing(Form::Item).bytes();
    let read = |bytes: &[u8]| diacraft_odg::read(bytes, &Limits::default()).unwrap().1.work.items;
    let linked = read(&bytes(&drawing));
    for m in drawing.members.iter_mut().skip(1) {
        m.path = m.path.replacen("21600", "21000", 1);
    }
    let lost = bytes(&drawing);
    let spent = read(&lost);
    assert!(spent > linked + 300 * (long.len() as u64) / 64, "{spent} against {linked}");
    let tight = Limits { max_items: usize::try_from(spent - 1).unwrap(), ..Limits::default() };
    assert!(diacraft_odg::read(&lost, &tight).is_err());
}
