//! What another program did to the members: the same as with the formulas in `cells`, but for the slot of those that stay.

use super::two_members::{self, Form, PATH_AS_WRITTEN, TwoMembers, member};
use super::{Slot, formula, frame, inherited, read_in_both, warned, with};

/// The numbers that stand on 11 where the item was written for another master, or for none that is there.
fn in_numbers() -> Vec<(&'static str, Slot, f64)> {
    let all = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"];
    with(inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]), &all, &Slot::Number)
}

/// The same for 10, whose pin is in its middle.
fn ten_in_numbers() -> Vec<(&'static str, Slot, f64)> {
    let numbers = with(inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]), &["PinX", "PinY", "Width", "Height"], &Slot::Number);
    let middle = with(numbers, &["LocPinX"], &Slot::Own("Width*0.5".to_owned()));
    with(middle, &["LocPinY"], &Slot::Own("Height*0.5".to_owned()))
}

/// 11 moved half an inch to the left. The other cells of both inherit as before.
#[test]
fn a_member_moved_elsewhere_has_its_place_as_a_number() {
    let (doc, report) = read_in_both(&TwoMembers::new().with(1, |m| m.at[0] = 10.668));
    assert_eq!(frame(member(&doc, 1)), with(inherited([1.2, 0.7, 0.0, 0.0, 0.2, 0.2]), &["PinX"], &Slot::Number));
    assert_eq!(frame(member(&doc, 0)), inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]));
    assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
}

/// 11 made half as wide again, and three hundredths of a millimetre wider, which is past what the size of a member is held to.
#[test]
fn a_member_resized_elsewhere_has_its_size_as_a_number() {
    for (width, inches) in [(0.762, 0.3), (0.511, 0.511 / 2.54)] {
        let (doc, report) = read_in_both(&TwoMembers::new().with(1, |m| m.at[2] = width));
        let held = frame(member(&doc, 1));
        assert_eq!(held.get(4).map(|(_, slot, _)| slot), Some(&Slot::Number), "{width}");
        assert!((held.get(4).unwrap().2 - inches).abs() < 1e-5);
        assert_eq!((held.get(2), held.get(5)), (Some(&("LocPinX", Slot::Inherited, 0.0)), Some(&("Height", Slot::Inherited, 0.2))));
        assert!(warned(&report).0 > 0);
    }
    // The left side stays where it was, and the middle of the box moves with the right side: the formula of the place goes, as it does in the long form, whether or not the file says where the box was.
    for written in [None, Some((1.8, 0.8))] {
        let (doc, _) = read_in_both(&TwoMembers::new().with(1, |m| (m.at[2], m.written) = (0.762, written)));
        assert_eq!(frame(member(&doc, 1)).first(), Some(&("PinX", Slot::Number, 1.7)));
    }
}

/// A member resized by two hundredths of a millimetre is the item's number: the size keeps its formula and nothing is said.
#[test]
fn a_member_resized_by_a_grid_step_keeps_its_size_formula() {
    let (doc, report) = read_in_both(&TwoMembers::new().with(1, |m| m.at[2] = 0.51));
    let held = frame(member(&doc, 1));
    assert_eq!(held.get(4).map(|(_, slot, _)| slot), Some(&Slot::Inherited));
    assert!((held.get(4).unwrap().2 - 0.51 / 2.54).abs() < 1e-5, "{:?}", held.get(4));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// V211, the size: the group made 3 in wide from its left side.
#[test]
fn a_group_resized_elsewhere_takes_the_formulas_of_that_side() {
    let drawing = TwoMembers::new().with(0, |m| m.at[2] = 7.62).with(1, |m| (m.at[0], m.at[2]) = (14.097, 0.762));
    let (doc, _) = read_in_both(&drawing);
    let sides = ["PinX", "Width"];
    assert_eq!(frame(member(&doc, 0)), with(inherited([1.5, 0.5, 1.5, 0.5, 3.0, 1.0]), &sides, &Slot::Number));
    assert_eq!(frame(member(&doc, 1)), with(inherited([2.55, 0.7, 0.0, 0.0, 0.3, 0.2]), &sides, &Slot::Number));
}

/// V211, the turn and the mirror, and the turn of one member: what the long form gives, whatever it is.
#[test]
fn members_turned_and_mirrored_elsewhere_read_as_in_the_long_form() {
    // A quarter turn about the middle of the group, (10.16, 7.62) cm: each box is written about its own middle, with the turn.
    let turned = |m: &mut two_members::Member, centre: (f64, f64)| {
        let [_, _, w, h] = m.at;
        let (dx, dy) = (centre.0 - 10.16, centre.1 - 7.62);
        let middle = (10.16 + dy, 7.62 - dx);
        // The box's own corner at (-w/2, -h/2) from the middle, turned by a quarter to the left.
        m.element = format!(r#" draw:transform="rotate(1.5707963267949) translate({}cm {}cm)""#, middle.0 - h / 2.0, middle.1 + w / 2.0);
    };
    let whole = TwoMembers::new().with(0, |m| turned(m, (10.16, 7.62))).with(1, |m| turned(m, (12.192, 6.858)));
    let bare = |drawing: &TwoMembers| {
        let read = |form| {
            let mut file = drawing.drawing(form);
            for m in drawing.members.iter().filter(|m| !m.element.is_empty()) {
                file.pages = file.pages.replacen(&format!(r#" svg:x="{}cm" svg:y="{}cm""#, m.at[0], m.at[1]), "", 1);
            }
            file.read()
        };
        (read(Form::Item).0, read(Form::Long).0)
    };
    let alone = TwoMembers::new().with(1, |m| turned(m, (12.192, 6.858)));
    let mirrored = whole
        .clone()
        .with(0, |m| m.geometry = r#" draw:mirror-horizontal="true""#.to_owned())
        .with(1, |m| m.geometry = r#" draw:mirror-horizontal="true""#.to_owned());
    for (at, drawing) in [whole, alone, mirrored].iter().enumerate() {
        let (is, was) = bare(drawing);
        for member_at in 0..2 {
            let (is, was) = (frame(member(&is, member_at)), frame(member(&was, member_at)));
            let of = |frame: &[(&'static str, Slot, f64)]| {
                frame.iter().map(|(name, slot, value)| (*name, *slot != Slot::Number, *value)).collect::<Vec<_>>()
            };
            assert_eq!(of(&is), of(&was), "drawing {at}, member {member_at}");
            assert!(is.iter().any(|(_, slot, _)| *slot == Slot::Inherited), "something still inherits");
        }
    }
}

/// The group has another name, so nothing says which master it is of.
#[test]
fn a_group_renamed_elsewhere_leaves_its_members_in_numbers() {
    let mut drawing = TwoMembers::new();
    drawing.group_name = "Renamed";
    let (doc, report) = drawing.read(Form::Item);
    assert_eq!(frame(member(&doc, 0)), ten_in_numbers());
    assert_eq!(frame(member(&doc, 1)), in_numbers());
    assert_eq!(warned(&report), (2, 0), "{:?}", report.warnings);
    assert_eq!(report.warnings.iter().filter(|words| words.contains("numbers in their place")).count(), 1, "it is said once");
}

/// The master is not in the file. The links stay as the file says them.
#[test]
fn a_file_without_the_master_gives_numbers_and_keeps_the_links() {
    let mut drawing = TwoMembers::new();
    drawing.master = String::new();
    let (doc, report) = drawing.read(Form::Item);
    assert_eq!(frame(member(&doc, 0)), ten_in_numbers());
    assert_eq!(frame(member(&doc, 1)), in_numbers());
    assert_eq!((member(&doc, 0).master_shape, member(&doc, 1).master_shape), (Some(6), Some(7)));
    assert_eq!(warned(&report), (2, 0));
}

/// A formula of the master's shape 7 is another, which is that shape's alone. A value, and a formula that is a number, are no part of the stamp.
#[test]
fn a_master_with_another_formula_leaves_its_instances_in_numbers() {
    let mut drawing = TwoMembers::new();
    drawing.master = two_members::master(&two_members::seventh("Sheet.6!Width-0.4"));
    let (doc, report) = drawing.read(Form::Item);
    assert_eq!(frame(member(&doc, 1)), in_numbers());
    assert_eq!(member(&doc, 1).master_shape, Some(7));
    assert_eq!(frame(member(&doc, 0)), inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]));
    assert_eq!(warned(&report), (1, 0), "{:?}", report.warnings);
    drawing.master =
        two_members::master(&(two_members::seventh("Sheet.6!Width-0.3").replace(r#"V="1.7""#, r#"V="9""#) + &two_members::cell("FlipX", "0", "0")));
    let (doc, report) = drawing.read(Form::Item);
    assert_eq!(frame(member(&doc, 1)), inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]));
    assert_eq!(warned(&report), (0, 0), "{:?}", report.warnings);
}

/// An item that is not good, on a shape that another program made wider as well: a pin in the middle stays in the middle, and one outside it where it was in the shape.
#[test]
fn a_stale_item_is_judged_as_numbers_are() {
    let mut drawing = TwoMembers::new().with(0, |m| m.at[2] = 7.62).with(1, |m| (m.at[0], m.at[2]) = (14.097, 0.762));
    drawing.master = String::new();
    let (doc, _) = drawing.read(Form::Item);
    let ten = frame(member(&doc, 0));
    assert_eq!((ten.first(), ten.get(4)), (Some(&("PinX", Slot::Number, 1.5)), Some(&("Width", Slot::Number, 3.0))));
    assert_eq!(ten.get(2), Some(&("LocPinX", Slot::Own("Width*0.5".to_owned()), 1.5)));
    let eleven = frame(member(&doc, 1));
    assert_eq!((eleven.first(), eleven.get(4)), (Some(&("PinX", Slot::Number, 2.55)), Some(&("Width", Slot::Number, 0.3))));
    assert_eq!(eleven.get(2), Some(&("LocPinX", Slot::Number, 0.0)));
}

/// A flat drawing has no masters, so an item in one is not good.
#[test]
fn an_item_in_a_flat_drawing_gives_numbers() {
    let drawing = TwoMembers::new().drawing(Form::Item);
    let flat = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document {} office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.graphics"><office:automatic-styles>{}{}</office:automatic-styles><office:master-styles>{}</office:master-styles><office:body><office:drawing>{}</office:drawing></office:body></office:document>"#,
        drawing.ns, drawing.styles_auto, drawing.auto, drawing.masters, drawing.pages
    );
    let (doc, report) = diacraft_odg::read(flat.as_bytes(), &diacraft_odg::Limits::default()).unwrap();
    assert_eq!(frame(member(&doc, 1)), in_numbers());
    assert!(warned(&report).0 >= 2, "{:?}", report.warnings);
}

/// The formulas that a resize elsewhere leaves are worked out on the shape: they are the master's still.
#[test]
fn a_formula_that_stays_is_still_the_masters() {
    let (doc, _) = read_in_both(&TwoMembers::new().with(1, |m| m.at[0] = 10.668));
    assert_eq!(formula(&doc, 1, "Width"), "GUARD(0.2)");
    assert_eq!(formula(&doc, 1, "PinX"), "", "the place is a number");
    assert_eq!(member(&doc, 1).master_shape, Some(7));
    assert!(PATH_AS_WRITTEN.ends_with('N'));
}
