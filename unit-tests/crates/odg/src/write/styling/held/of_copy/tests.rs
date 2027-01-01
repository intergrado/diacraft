//! What a copy of a shape holds of what the file said of the shape and of the style sheets above it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Ext, FormulaSlot, OdfStyle, Value as Text};

use super::*;

const TIP: (&str, &str) = ("draw:marker-end", "Tip");
const WIDE: (&str, &str) = ("draw:marker-end-width", "0.3cm");
const CENTRED: (&str, &str) = ("draw:marker-end-center", "true");
const GRADIENT: (&str, &str) = ("draw:fill", "gradient");
const NAMED: (&str, &str) = ("draw:fill-gradient-name", "Slope");
const DASHED: (&str, &str) = ("draw:stroke", "dash");
const DASH: (&str, &str) = ("draw:stroke-dash", "D");
/// The cells of a line with an end, and those of a gradient, as a reader makes them.
const ENDED: [(&str, &str); 2] = [("EndArrow", "13"), ("EndArrowSize", "3")];
const FILLED: [(&str, &str); 3] = [("FillPattern", "1"), ("FillGradientEnabled", "1"), ("FillGradientAngle", "1.0")];

/// What a style says of a group of values.
type Said<'a> = (HeldGroup, &'a [(&'a str, &'a str)]);

/// The cells of a style sheet, and what its style says of a line or a fill.
type Above<'a> = (&'a [(&'a str, &'a str)], &'a [Said<'a>]);

/// A sheet on the style sheet `on` with `cells`.
fn sheet(on: u32, cells: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet { links: Links { line: Some(on), fill: Some(on), text: Some(on) }, ..Sheet::default() };
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Text::from_text(value)));
    }
    sheet
}

/// A value that the reader holds of `attrs` beside the cells `sheet`.
fn held(group: HeldGroup, attrs: &[(&str, &str)], sheet: &Sheet) -> Held {
    let value = Held { group, stamp: None, attrs: RawAttrs::from_pairs(attrs.iter().copied()), kept: Passthrough::new() };
    Held { stamp: value_of(&value).and_then(|is| is.stamp(sheet)), ..value }
}

fn shape(sheet: &Sheet, said: &[Said<'_>]) -> Shape {
    let mut shape = Shape { sheet: Arc::new(sheet.clone()), ..Shape::default() };
    shape.ext.make_mut().odf.held = said.iter().map(|(group, attrs)| held(*group, attrs, sheet)).collect();
    shape
}

/// The style sheets 1, 2 and so on, each on the one after it, the last on the root: their cells and what they say.
fn styles(said: &[Above<'_>]) -> Vec<Style> {
    let last = said.len();
    let made = said.iter().enumerate().map(|(at, (cells, said))| {
        let id = u32::try_from(at + 1).unwrap();
        let sheet = sheet(if at + 1 == last { 0 } else { id + 1 }, cells);
        let mut ext: Ext<OdfStyle> = Ext::default();
        ext.make_mut().odf.held = said.iter().map(|(group, attrs)| held(*group, attrs, &sheet)).collect();
        Style { id, sheet: Arc::new(sheet), ext, ..Style::default() }
    });
    made.collect()
}

/// What the new element of `shape`, with the cells `copy`, holds under `styles`: the attributes of each value, `None` for the shape's own values.
fn whole(shape: &Shape, copy: &Sheet, styles: &[Style]) -> Option<Vec<Vec<(String, String)>>> {
    let mut steps = 0;
    let found = held_of_copy(shape, copy, |id| styles.iter().find(|style| style.id == id), &mut steps);
    assert!(steps <= 20 * 64, "{steps}");
    let held = found?;
    for value in &held {
        assert_eq!(value.stamp, value_of(value).unwrap().stamp(copy), "the value stands beside the cells of the new element");
    }
    let pairs = |value: &Held| value.attrs.iter().map(|(name, value)| (name.to_owned(), value.to_owned())).collect();
    Some(held.iter().map(pairs).collect())
}

fn pairs(said: &[(&str, &str)]) -> Vec<(String, String)> {
    said.iter().map(|(name, value)| ((*name).to_owned(), (*value).to_owned())).collect()
}

#[test]
fn a_marker_takes_its_width_and_its_place_from_the_nearest_style_that_says_them() {
    let line = shape(&sheet(1, &ENDED), &[(HeldGroup::LineEnds, &[TIP])]);
    let far: Said<'_> = (HeldGroup::LineEnds, &[("draw:marker-end-width", "0.8cm"), CENTRED, ("draw:marker-start-width", "0.5cm")]);
    let above = styles(&[(&[], &[]), (&[], &[(HeldGroup::LineEnds, &[WIDE])]), (&[], &[far])]);
    assert_eq!(whole(&line, &sheet(0, &ENDED), &above), Some(vec![pairs(&[TIP, WIDE, CENTRED])]));
}

#[test]
fn a_marker_that_is_whole_or_no_more_the_shape_s_or_under_no_style_stays_as_it_is() {
    let above = styles(&[(&[], &[(HeldGroup::LineEnds, &[("draw:marker-end-width", "0.8cm")])])]);
    let copy = sheet(0, &ENDED);
    let own = shape(&sheet(1, &ENDED), &[(HeldGroup::LineEnds, &[TIP, WIDE])]);
    assert_eq!(whole(&own, &copy, &above), None, "the shape says its width");
    let mut changed = shape(&sheet(1, &ENDED), &[(HeldGroup::LineEnds, &[TIP])]);
    assert!(whole(&changed, &copy, &above).is_some());
    assert_eq!(whole(&changed, &copy, &[]), None, "no style says one");
    Arc::make_mut(&mut changed.sheet).cells.insert(CellName::new("EndArrow"), Cell::constant(Text::from_text("4")));
    assert_eq!(whole(&changed, &copy, &above), None, "the arrowhead was changed since the file was read");
}

/// The stroke and the name of the dash are the copy's both or neither: another program draws a stroke whose dash nobody names with the dash of the file's default style, or with none.
#[test]
fn a_dashed_stroke_takes_the_name_of_the_dash_or_is_left_to_the_cells() {
    let cells = [("LinePattern", "9")];
    let above = styles(&[(&[], &[(HeldGroup::Line, &[DASH])])]);
    let line = shape(&sheet(1, &cells), &[(HeldGroup::Line, &[DASHED])]);
    assert_eq!(whole(&line, &sheet(0, &cells), &above), Some(vec![pairs(&[DASHED]), pairs(&[DASH])]));
    let named = shape(&sheet(1, &cells), &[(HeldGroup::Line, &[DASHED]), (HeldGroup::Line, &[("draw:stroke-dash", "E")])]);
    assert_eq!(whole(&named, &sheet(0, &cells), &above), None, "a line that names its dash");
    let ours = styles(&[(&[], &[(HeldGroup::Line, &[("draw:stroke-dash", "DiaCraft_20_dash_20_9")])])]);
    for (what, above) in
        [("no style names one", &styles(&[(&[], &[])])), ("the copy keeps its link", &Vec::new()), ("the cells say a dash of DiaCraft's own", &ours)]
    {
        assert_eq!(whole(&line, &sheet(0, &cells), above), Some(vec![]), "{what}");
    }
}

/// The pattern of a line can be the one of the style above it, and the cell of its copy is another one that shows the same.
#[test]
fn a_dash_of_the_style_above_is_the_shape_s_own_in_a_copy() {
    let of = |formula: FormulaSlot, number: &str| {
        let mut sheet = sheet(1, &[]);
        sheet.cells.insert(CellName::new("LinePattern"), Cell { formula, ..Cell::constant(Text::from_text(number)) });
        sheet
    };
    let copy = of(FormulaSlot::Absent, "9");
    let above = styles(&[(&[], &[(HeldGroup::Line, &[DASH])])]);
    let line = shape(&of(FormulaSlot::Inherit, "9"), &[(HeldGroup::Line, &[DASHED])]);
    assert_ne!(Value::DashStroke.stamp(&line.sheet), Value::DashStroke.stamp(&copy));
    assert_eq!(whole(&line, &copy, &above), Some(vec![pairs(&[DASHED]), pairs(&[DASH])]), "both stand beside the cells of the copy");
    let mut plain = line;
    plain.sheet = Arc::new(of(FormulaSlot::Inherit, "1"));
    let copy = of(FormulaSlot::Absent, "1");
    let held = held_of_copy(&plain, &copy, |id| above.iter().find(|style| style.id == id), &mut 0)
        .unwrap_or_else(|| plain.ext.get().unwrap().odf.held.clone());
    let mut ops = Vec::new();
    super::super::graphic_ops_of(&copy, &held, &mut ops, &mut Vec::new());
    assert!(ops.is_empty(), "the line is drawn whole now, and neither is written: {ops:?}");
}

/// A line whose own style says only a colour takes the whole dash, stroke and name, from the named style above it in a copy.
#[test]
fn a_dash_that_is_all_the_style_above_s_is_the_copy_s() {
    let colour = [("LineColor", "#000000")];
    let line = shape(&sheet(1, &colour), &[]);
    let copy = sheet(0, &[("LineColor", "#000000"), ("LinePattern", "9")]);
    // (A reader holds the stroke and the name of the dash as two values.)
    let above = styles(&[(&[("LinePattern", "9")], &[(HeldGroup::Line, &[DASHED]), (HeldGroup::Line, &[DASH])])]);
    let found = whole(&line, &copy, &above).unwrap_or_else(|| panic!("the copy holds no dash"));
    let mut found = found;
    found.sort();
    let mut wanted = vec![pairs(&[DASHED]), pairs(&[DASH])];
    wanted.sort();
    assert_eq!(found, wanted);
}

/// A nearer style that says a solid line stands between the line and a dashed style above it: the line is solid, and its copy takes no dash of the farther style.
#[test]
fn a_solid_style_between_keeps_a_farther_dash_off_the_copy() {
    let line = shape(&sheet(1, &[("LineColor", "#000000")]), &[]);
    let copy = sheet(0, &[("LineColor", "#000000"), ("LinePattern", "1")]);
    let farther: Above<'_> = (&[("LinePattern", "9")], &[(HeldGroup::Line, &[DASHED]), (HeldGroup::Line, &[DASH])]);
    let above = styles(&[(&[("LinePattern", "1")], &[]), farther]);
    assert_eq!(whole(&line, &copy, &above), None);
}

#[test]
fn a_gradient_takes_its_kind_and_its_name_from_the_nearest_styles_that_say_them() {
    let copy = sheet(0, &FILLED);
    let both: Vec<_> = [
        // The name of its own, the kind above; the other way about; both above; and each in a style of its own.
        (vec![NAMED], styles(&[(&FILLED, &[(HeldGroup::Fill, &[GRADIENT, ("draw:fill-gradient-name", "Other")])])])),
        (vec![GRADIENT], styles(&[(&[], &[(HeldGroup::Fill, &[NAMED])])])),
        (vec![], styles(&[(&[], &[]), (&FILLED, &[(HeldGroup::Fill, &[GRADIENT, NAMED])])])),
        (vec![], styles(&[(&[], &[(HeldGroup::Fill, &[NAMED])]), (&FILLED, &[(HeldGroup::Fill, &[GRADIENT])])])),
    ]
    .into_iter()
    .map(|(own, above)| {
        let said: Vec<Said<'_>> = if own.is_empty() { Vec::new() } else { vec![(HeldGroup::Fill, own.as_slice())] };
        let mut found = whole(&shape(&sheet(1, &[]), &said), &copy, &above).unwrap();
        found[0].sort();
        found
    })
    .collect();
    assert_eq!(both, vec![vec![pairs(&[GRADIENT, NAMED])]; 4]);
}

#[test]
fn a_fill_that_a_nearer_style_or_the_person_set_is_no_gradient_of_the_file() {
    let above = styles(&[(&FILLED, &[(HeldGroup::Fill, &[GRADIENT, NAMED])])]);
    let copy = sheet(0, &FILLED);
    let set = |cells: &[(&str, &str)]| whole(&shape(&sheet(1, cells), &[]), &copy, &above);
    assert!(set(&[("FillForegnd", "#cc0000")]).is_some(), "a colour alone leaves the gradient");
    assert_eq!(set(&[("FillPattern", "1")]), None);
    assert_eq!(set(&[("FillGradientAngle", "0.5")]), None);
    let solid = styles(&[(&[("FillPattern", "1")], &[]), (&FILLED, &[(HeldGroup::Fill, &[GRADIENT, NAMED])])]);
    assert_eq!(whole(&shape(&sheet(1, &[]), &[(HeldGroup::Fill, &[NAMED])]), &copy, &solid), None, "the style above it is solid");
    let mut instance = shape(&sheet(1, &[]), &[]);
    instance.master = Some(3);
    assert_eq!(whole(&instance, &copy, &above), None, "the fill of an instance is its master's first");
}

#[test]
fn a_hatch_and_a_picture_are_the_file_s_while_the_shape_has_no_colour_of_its_own() {
    for (kind, name) in [("hatch", "draw:fill-hatch-name"), ("bitmap", "draw:fill-image-name")] {
        let cells = [("FillPattern", "2"), ("FillForegnd", "#3465a4")];
        let above = styles(&[(&cells, &[(HeldGroup::Fill, &[("draw:fill", kind), (name, "It")])])]);
        let of = |own: &[(&str, &str)]| whole(&shape(&sheet(1, own), &[]), &sheet(0, &cells), &above);
        assert_eq!(of(&[]), Some(vec![pairs(&[("draw:fill", kind), (name, "It")])]), "{kind}");
        assert_eq!(of(&[("FillForegnd", "#cc0000")]), None, "{kind}: in a colour of the shape's");
    }
}

/// A solid hatch holds its ground: where no style of the chain says a colour for it, the copy's `FillBkgnd` does, as the file written from the cells says it.
#[test]
fn a_solid_hatch_holds_the_colour_of_its_ground() {
    let cells = [("FillPattern", "2"), ("FillForegnd", "#3465a4"), ("FillBkgnd", "#FFFF00")];
    let hatch: [(&str, &str); 3] = [("draw:fill", "hatch"), ("draw:fill-hatch-name", "It"), ("draw:fill-hatch-solid", "true")];
    let above = styles(&[(&cells, &[(HeldGroup::Fill, &hatch)])]);
    let mut wanted = pairs(&hatch);
    wanted.push(("draw:fill-color".to_owned(), "#ffff00".to_owned()));
    assert_eq!(whole(&shape(&sheet(1, &[]), &[]), &sheet(0, &cells), &above), Some(vec![wanted]));
}

#[test]
fn a_chain_of_style_sheets_that_comes_back_to_itself_ends() {
    let mut above = styles(&[(&[], &[]), (&[], &[])]);
    Arc::make_mut(&mut above[1].sheet).links = Links { line: Some(1), fill: Some(1), text: Some(1) };
    assert_eq!(whole(&shape(&sheet(1, &ENDED), &[(HeldGroup::LineEnds, &[TIP])]), &sheet(0, &ENDED), &above), None);
}

/// A reader makes a dozen values of a style, one of a kind. A file of DiaCraft's own can say any number, and the work for a shape grows with the shape's values alone, and not with each of them times
/// each of the style's.
#[test]
fn many_values_of_a_shape_and_of_its_styles_are_not_looked_at_each_by_each() {
    const MANY: usize = 5_000;
    let markers: Vec<Said<'_>> = vec![(HeldGroup::LineEnds, &[TIP]); MANY];
    let line = shape(&sheet(1, &ENDED), &markers);
    let above = styles(&[(&[], &markers), (&[], &[(HeldGroup::LineEnds, &[WIDE])])]);
    let mut steps = 0;
    let found = held_of_copy(&line, &sheet(0, &ENDED), |id| above.iter().find(|style| style.id == id), &mut steps);
    let held = found.unwrap();
    assert_eq!((held.len(), held[0].attrs.len(), held[1].attrs.len()), (MANY, 2, 1), "the first marker of an end is the line's");
    let (own, a_sheet) = (2 * MANY as u64, 2 * MOST_VALUES as u64 + 1);
    assert!(steps >= own && steps <= LOOKS * own + 8 * MOST_SHEETS as u64 * a_sheet, "{steps}");
}

/// The same of the attributes of one value: they are steps, and the names of a fill are gathered once each.
#[test]
fn many_attributes_of_a_fill_are_steps_and_are_not_looked_at_each_by_each() {
    const MANY: usize = 20_000;
    let steps_of = |own: &[(&str, &str)], above: &[(&str, &str)]| {
        let filled = shape(&sheet(1, &[]), &[(HeldGroup::Fill, own)]);
        let above = styles(&[(&FILLED, &[(HeldGroup::Fill, above)])]);
        let mut steps = 0;
        let found = held_of_copy(&filled, &sheet(0, &FILLED), |id| above.iter().find(|style| style.id == id), &mut steps);
        (found.map(|held| held[0].attrs.len()), steps)
    };
    let many = vec![("draw:fill-gradient-name", "Slope"); MANY];
    let (found, steps) = steps_of(&many, &[GRADIENT]);
    assert_eq!(found, None, "no reader makes such a value, and the cells say the fill");
    assert!(steps >= MANY as u64 && steps <= 2 * LOOKS * MANY as u64, "{steps}");
    let (found, steps) = steps_of(&[NAMED], &many);
    assert_eq!(found, None, "nor one of a style");
    assert!(steps >= MANY as u64 && steps <= 2 * LOOKS * MANY as u64, "{steps}");
    let mut repeated = vec![("draw:fill-hatch-name", "Lines"); MOST_ATTRS - 1];
    repeated.push(GRADIENT);
    assert_eq!(steps_of(&[NAMED], &repeated).0, Some(3), "each name once");
}

/// A kind of fill that the shape says is the copy's with its name alone. Where a style above says the name and a nearer one another fill, the cells of the copy say what the shape shows.
#[test]
fn a_kind_of_fill_whose_name_is_not_taken_is_not_the_copy_s() {
    let kind = |above: &[Above<'_>]| {
        let filled = shape(&sheet(1, &[]), &[(HeldGroup::Fill, &[GRADIENT])]);
        let copy = sheet(0, &FILLED);
        let above = styles(above);
        let held = held_of_copy(&filled, &copy, |id| above.iter().find(|style| style.id == id), &mut 0);
        held.is_some_and(|held| held[0].stamp == Value::FillStyle.stamp(&copy))
    };
    let named: Above<'_> = (&[], &[(HeldGroup::Fill, &[NAMED])]);
    assert!(kind(&[named]), "with the name of the style above it");
    assert!(!kind(&[(&[("FillPattern", "1")], &[]), named]), "the style between them is solid");
    assert!(kind(&[(&[], &[])]), "nobody names one, and the shape says no more in its own file");
}
