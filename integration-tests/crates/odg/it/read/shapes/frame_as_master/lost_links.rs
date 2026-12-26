//! A member whose link to the master goes with an outline that another program changed, V216: it and each formula that names what it stood for are the shapes' own from then on.

use super::two_members::{self, Form, PATH_AS_WRITTEN, TwoMembers, member};
use super::{Slot, formula, frame, inherited, warned, with};

/// The outline with one number changed.
fn changed() -> String {
    PATH_AS_WRITTEN.replacen("21600", "21000", 1)
}

fn own(text: &str) -> Slot {
    Slot::Own(text.to_owned())
}

/// 10 loses its link.
#[test]
fn a_member_that_lost_its_link_has_the_formulas_and_so_has_what_names_it() {
    let (doc, report) = TwoMembers::new().with(0, |m| m.path = changed()).read(Form::Item);
    let ten = member(&doc, 0);
    assert_eq!((ten.id, ten.master, ten.master_shape), (10, None, None));
    let texts = ["Sheet.9!Width*0.5", "Sheet.9!Height*0.5", "Width*0.5", "Height*0.5", "Sheet.9!Width*1", "Sheet.9!Height*1"];
    let values = [1.0, 0.5, 1.0, 0.5, 2.0, 1.0];
    let cells = ["PinX", "PinY", "LocPinX", "LocPinY", "Width", "Height"].into_iter().zip(texts).zip(values);
    assert_eq!(frame(ten), cells.map(|((name, text), value)| (name, own(text), value)).collect::<Vec<_>>());
    let eleven = member(&doc, 1);
    assert_eq!(eleven.master_shape, Some(7));
    assert_eq!(frame(eleven), with(inherited([1.7, 0.7, 0.0, 0.0, 0.2, 0.2]), &["PinX"], &own("Sheet.10!Width-0.3")));
    assert_eq!(formula(&doc, 1, "PinY"), "Sheet.5!Height-0.3", "the group stands for the shape that it names");
    assert_eq!(warned(&report).1, 0, "{:?}", report.warnings);
}

/// 11 loses its link, which no formula of 10 names. The place that another program changed as well is a number.
#[test]
fn a_lost_link_that_no_formula_names_is_the_members_own_matter() {
    let (doc, _) = TwoMembers::new().with(1, |m| (m.path, m.at[0]) = (changed(), 10.668)).read(Form::Item);
    assert_eq!(frame(member(&doc, 0)), inherited([1.0, 0.5, 1.0, 0.5, 2.0, 1.0]));
    let eleven = frame(member(&doc, 1));
    assert_eq!(member(&doc, 1).master_shape, None);
    assert_eq!(eleven.first(), Some(&("PinX", Slot::Number, 1.2)));
    assert_eq!(eleven.get(1), Some(&("PinY", own("Sheet.9!Height-0.3"), 0.7)));
    assert_eq!(eleven.get(4), Some(&("Width", own("GUARD(0.2)"), 0.2)));
}

/// The last: a formula of 1,024 bytes is copied, and one byte more is not. Nor is one that asks the theme.
#[test]
fn a_long_formula_is_not_copied() {
    let of = |formula: &str| {
        let mut drawing = TwoMembers::new().with(0, |m| m.path = changed());
        drawing.master = two_members::master(&two_members::seventh(formula));
        let stamp = {
            let (doc, _) = drawing.read(Form::Item);
            let seven = doc.masters.get(0).unwrap().shapes.get(0).unwrap().children.get(1).unwrap();
            diacraft_odg::test_support::stamps::master_frame(seven)
        };
        let drawing = drawing.with(1, |m| m.item = m.item.replace(two_members::SEVEN, &stamp));
        let (doc, _) = drawing.read(Form::Item);
        frame(member(&doc, 1)).first().cloned()
    };
    let long = |bytes: usize| {
        let head = "Sheet.6!Width-0.3+0";
        format!("{head}{}", "*0".repeat(bytes / 2).chars().take(bytes - head.len()).collect::<String>())
    };
    let named = |text: &str| text.replace("Sheet.6!", "Sheet.10!");
    assert_eq!(of(&long(1_023)), Some(("PinX", own(&named(&long(1_023))), 1.7)));
    assert_eq!(of(&long(1_025)), Some(("PinX", Slot::Number, 1.7)));
    assert_eq!(of("Sheet.6!Width*THEMEVAL()"), Some(("PinX", Slot::Number, 1.7)));
    // A shape that nothing on the page stands for.
    assert_eq!(of("Sheet.6!Width-Sheet.8!Width"), Some(("PinX", Slot::Number, 1.7)));
}

/// An instance at the top level of the page that loses its link has the formulas of its master's one shape.
#[test]
fn an_instance_that_lost_its_link_has_its_masters_formulas() {
    let one = [two_members::cell("LocPinX", "2", "Width*1"), two_members::cell("LocPinY", "0", "Sheet.5!Height*0")].concat();
    let mut drawing = TwoMembers::new();
    drawing.members.truncate(1);
    drawing.master = format!(
        r#"<diacraft:master id="1" name="Box"><diacraft:shape id="5" type="Shape"><diacraft:sheet>{one}</diacraft:sheet></diacraft:shape></diacraft:master>"#
    );
    let stamp = {
        let (doc, _) = drawing.read(Form::Item);
        diacraft_odg::test_support::stamps::master_frame(doc.masters.get(0).unwrap().shapes.get(0).unwrap())
    };
    let drawing = drawing.with(0, |m| {
        m.link = r#"diacraft:master="1""#.to_owned();
        m.item = format!("1 m.{stamp} c.LocPinX=2 c.LocPinY=0");
        m.path = changed();
    });
    let mut file = drawing.drawing(Form::Item);
    file.pages = file.pages.replace(r#"<draw:g draw:name="Box">"#, "").replace("</draw:g>", "");
    let (doc, _) = file.read();
    let shape = crate::support::drawing::shape(&doc, 0, 0);
    assert_eq!((shape.id, shape.master), (10, None));
    let held = frame(shape);
    assert_eq!((held.get(2), held.get(3)), (Some(&("LocPinX", own("Width*1"), 2.0)), Some(&("LocPinY", own("Sheet.10!Height*0"), 0.0))));
}
