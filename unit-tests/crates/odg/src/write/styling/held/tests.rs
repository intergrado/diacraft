//! Which held values of the look say what the cells of their shape say.

use diacraft_doc::{Cell, CellName, FormulaSlot, Held, HeldGroup, Passthrough, RawAttrs, Shape, Sheet, Value};

use super::{graphic_ops_of, graphic_ops_said, held_of_copy, is_dashed, is_followed_shadow, shows_another_pattern};
use crate::read::HeldValue;
use crate::read::values::names::Ns;
use crate::write::elements::shapes::native_style_as;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

/// The shadow a file said: visible, gray, 0.1 in to the right and 0.2 in down.
const SHADOW: [(&str, &str); 4] =
    [("draw:shadow", "visible"), ("draw:shadow-color", "#808080"), ("draw:shadow-offset-x", "0.1in"), ("draw:shadow-offset-y", "0.2in")];

/// The cells the reader makes of it.
const CELLS: [(&str, &str); 5] =
    [("ShdwPattern", "1"), ("ShapeShdwType", "1"), ("ShdwForegnd", "#808080"), ("ShapeShdwOffsetX", "0.1"), ("ShapeShdwOffsetY", "-0.2")];

fn held(group: HeldGroup, attrs: &[(&str, &str)]) -> Held {
    Held { group, stamp: None, attrs: RawAttrs::from_pairs(attrs.iter().copied()), kept: Passthrough::new() }
}

fn sheet(cells: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet::default();
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    sheet
}

/// A shape that holds the cells of its file's shadow has a shadow of its own, and one that holds none, or another colour, or the page's type, does not say what the file said.
#[test]
fn a_held_shadow_is_the_shape_s_own_while_its_cells_say_it() {
    let said = held(HeldGroup::Shadow, &SHADOW);
    assert!(!is_followed_shadow(&said, &sheet(&CELLS)), "the cells of the shape say it");
    assert!(is_followed_shadow(&said, &Sheet::default()), "a shape that holds no shadow cell takes it from another sheet");
    for (name, value) in [("ShdwForegnd", "#aa0000"), ("ShapeShdwType", "0"), ("ShapeShdwOffsetX", "0.3")] {
        let changed: Vec<_> = CELLS.iter().map(|(cell, was)| (*cell, if *cell == name { value } else { *was })).collect();
        assert!(is_followed_shadow(&said, &sheet(&changed)), "{name}");
    }
}

/// A held value that is no shadow is none that a shape follows.
#[test]
fn a_held_value_of_another_group_is_no_shadow() {
    assert!(!is_followed_shadow(&held(HeldGroup::Fill, &[("draw:fill", "solid")]), &Sheet::default()));
    assert!(!is_followed_shadow(&held(HeldGroup::Line, &[("draw:stroke-linejoin", "round")]), &Sheet::default()));
}

/// A sheet whose line has the pattern `number`, its own or its master's.
fn patterned(number: &str, formula: FormulaSlot) -> Sheet {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("LinePattern"), Cell { formula, ..Cell::constant(Value::from_text(number)) });
    sheet
}

/// **A pattern that the master gives is judged by its value**, which its stamp does not say: by the number in the name of a dash of DiaCraft's, and by whether there is a dash at all for any other.
#[test]
fn a_dash_is_not_the_one_held_once_the_master_gives_another_pattern() {
    let of = |name: &str| [held(HeldGroup::Line, &[("draw:stroke", "dash")]), held(HeldGroup::Line, &[("draw:stroke-dash", name)])];
    let (own, flat, foreign) = (of("DiaCraft_20_dash_20_23"), of("DiaCraft_20_dash_20_23_20_flat"), of("Dash_20_4"));
    for (number, of_ours, of_another) in [("23", false, false), ("10", true, false), ("1", true, true), ("0", true, true)] {
        let sheet = patterned(number, FormulaSlot::Inherit);
        assert_eq!(shows_another_pattern(&sheet, &own), of_ours, "{number}");
        assert_eq!(shows_another_pattern(&sheet, &flat), of_ours, "{number}");
        assert_eq!(shows_another_pattern(&sheet, &foreign), of_another, "{number}");
        assert!(!shows_another_pattern(&patterned(number, FormulaSlot::Absent), &own), "the stamp of a pattern of the shape's own says its value");
    }
    assert!(!shows_another_pattern(&Sheet::default(), &own));
}

/// A copy says for itself what the shape has from its style: the dash and the fill that the file said of the shape are the copy's while the shape has them, and a dash that the file does not name is not.
#[test]
fn a_copy_has_the_dash_and_the_fill_that_the_file_said_of_the_shape() {
    let read = patterned("9", FormulaSlot::Inherit);
    let flat = patterned("9", FormulaSlot::Absent);
    let dashed = |of: &Sheet, named: bool| {
        let stroke = Held { stamp: HeldValue::DashStroke.stamp(of), ..held(HeldGroup::Line, &[("draw:stroke", "dash")]) };
        let mut shape = Shape::new(1);
        shape.ext.make_mut().odf.held = vec![stroke];
        shape.ext.make_mut().odf.held.extend(named.then(|| held(HeldGroup::Line, &[("draw:stroke-dash", "Dash_20_4")])));
        shape
    };
    // (No style sheet stands above these shapes.)
    let held_by_copy =
        |shape: &Shape, copy: &Sheet| held_of_copy(shape, copy, |_| None, &mut 0).unwrap_or_else(|| shape.ext.get().unwrap().odf.held.clone());
    let is_held = |held: &[Held], of: &Sheet| {
        held.iter().any(|value| value.attrs.get("draw:stroke").is_some() && value.stamp == HeldValue::DashStroke.stamp(of))
    };
    let copied = |sheet: &Sheet, copy: &Sheet, named: bool| {
        let shape = Shape { sheet: std::sync::Arc::new(sheet.clone()), ..dashed(&read, named) };
        assert!(!is_held(&shape.ext.get().unwrap().odf.held, copy));
        is_held(&held_by_copy(&shape, copy), copy)
    };
    assert!(copied(&read, &flat, true));
    assert!(!copied(&read, &flat, false), "the style above the shape names the dash");
    assert!(!copied(&patterned("1", FormulaSlot::Inherit), &patterned("1", FormulaSlot::Absent), true), "the master draws the line whole now");
    assert!(!copied(&patterned("3", FormulaSlot::Absent), &patterned("3", FormulaSlot::Absent), true), "the shape has another dash now");

    let below = |formula: FormulaSlot| {
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("FillPattern"), Cell { formula, ..Cell::constant(Value::from_text("2")) });
        sheet
    };
    let (read, flat) = (below(FormulaSlot::Inherit), below(FormulaSlot::Absent));
    for (attrs, stays) in
        [(&[("draw:fill", "hatch"), ("draw:fill-hatch-name", "Lines")][..], true), (&[("draw:fill-hatch-name", "Lines")][..], false)]
    {
        let value = if stays { HeldValue::HatchFill } else { HeldValue::FillStyle };
        let mut shape = Shape { sheet: std::sync::Arc::new(read.clone()), ..Shape::new(1) };
        shape.ext.make_mut().odf.held = vec![Held { stamp: value.stamp(&read), ..held(HeldGroup::Fill, attrs) }];
        assert_ne!(value.stamp(&read), value.stamp(&flat));
        assert_eq!(held_by_copy(&shape, &flat)[0].stamp == value.stamp(&flat), stays, "{attrs:?}");
    }
}

/// A shape whose file named no cap has the flat one of the reader. A line and a dash name none again, and a whole outline names it. The form of the corners stays where the file named one.
#[test]
fn a_cap_that_the_file_did_not_name_is_named_for_a_whole_outline_alone() {
    for (pattern, is_line, corners, named) in [
        ("2", false, None, false),
        ("1", true, None, false),
        ("1", false, None, true),
        ("2", false, Some("bevel"), false),
        ("1", false, Some("bevel"), true),
    ] {
        let mut shape = Shape::default();
        let sheet = sheet(&[("LinePattern", pattern), ("LineCap", "1")]);
        let stamp = HeldValue::LineJoin.stamp(&sheet);
        let values = [Some(("svg:stroke-linecap", "")), corners.map(|form| ("draw:stroke-linejoin", form))];
        shape.ext.make_mut().odf.held = values.into_iter().flatten().map(|value| Held { stamp, ..held(HeldGroup::Line, &[value]) }).collect();
        shape.sheet = std::sync::Arc::new(sheet);
        let (_, mut ops, mut said) = native_style_as(&shape.sheet, &[], true, true);
        graphic_ops_said(&shape, is_line, &mut ops, &mut said);
        let written = |local: &str| ops.iter().find(|op| op.local == local).map(|op| op.val.clone());
        let what = format!("{pattern} {is_line} {corners:?}: {ops:?}");
        assert_eq!(is_dashed(&ops), pattern == "2", "{what}");
        assert_eq!(written("stroke-linecap"), named.then(|| Val::Text("butt".to_owned())), "{what}");
        let form = corners.or(named.then_some("miter"));
        assert_eq!(written("stroke-linejoin"), form.map(|form| Val::Text(form.to_owned())), "{what}");
        assert!(said.contains(&"LineCap"), "the reader makes the cell of what is written, or of nothing: {said:?}");
    }
}

/// **The cap of a theme is not the one that the reader gave**, though the file named none and the cell is as it was read. DiaCraft's data has to say it, so it is not among the cells that are said.
#[test]
fn the_cap_of_a_theme_is_left_to_the_data() {
    for (formula, said_by_the_file) in [(FormulaSlot::Absent, true), (FormulaSlot::Inherit, false)] {
        let mut sheet = sheet(&[("LinePattern", "2")]);
        sheet.cells.insert(CellName::new("LineCap"), Cell { formula, ..Cell::constant(Value::from_text("1")) });
        let mut shape = Shape::default();
        let no_cap = held(HeldGroup::Line, &[("svg:stroke-linecap", "")]);
        shape.ext.make_mut().odf.held = vec![Held { stamp: HeldValue::LineJoin.stamp(&sheet), ..no_cap }];
        shape.sheet = std::sync::Arc::new(sheet);
        let (mut ops, mut said) = (Vec::new(), Vec::new());
        graphic_ops_said(&shape, true, &mut ops, &mut said);
        assert_eq!(said.contains(&"LineCap"), said_by_the_file, "{said:?}");
    }
}

/// **A solid hatch that names no colour of its ground keeps the one the cells say**: a copy of a shape has its hatch from the style above its own, and the colour of the ground from its cells. A hatch that is
/// not solid has no ground, and one that names its colour says it itself.
#[test]
fn a_solid_hatch_with_no_colour_of_its_own_keeps_the_ground_the_cells_say() {
    let cells = sheet(&[("FillPattern", "4"), ("FillForegnd", "#3465a4"), ("FillBkgnd", "#ffff00")]);
    let solid: &[(&str, &str)] = &[("draw:fill", "hatch"), ("draw:fill-hatch-name", "Lines"), ("draw:fill-hatch-solid", "true")];
    for (attrs, colour) in
        [(solid, Some("#ffff00")), (&solid[..2], None), (&[solid[0], solid[1], solid[2], ("draw:fill-color", "#00ff00")], Some("#00ff00"))]
    {
        let value = Held { stamp: HeldValue::HatchFill.stamp(&cells), ..held(HeldGroup::Fill, attrs) };
        let op = |local: &'static str, text: &str| Op { prop: GRAPHIC, ns: Ns::Draw, local, val: Val::Text(text.to_owned()) };
        let mut ops = vec![op("fill-color", "#ffff00")];
        graphic_ops_of(&cells, &[value], &mut ops, &mut Vec::new());
        let said = ops.iter().find(|o| o.local == "fill-color").map(|o| o.val.clone());
        assert_eq!(said, colour.map(|c| Val::Text(c.to_owned())), "{attrs:?}");
    }
}
