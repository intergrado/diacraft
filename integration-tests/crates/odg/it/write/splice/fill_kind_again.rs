//! **What DiaCraft's data says of a fill's pattern and of the switch of its gradient stays true when the edit of another cell, or another theme, writes the kind of the fill**:
//! the data holds a pattern that no attribute says, and says a switch gone that the markup gives. Each is judged by the markup it was written beside, so a save that writes `draw:fill` anew says what the
//! markup gives of them from then on.

use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Value};
use diacraft_odg::{OriginalPackage, ShapeIndex, ShownEffects, ShownGradient, ShownLooks, WriteError, WriteOptions, write_with};
use diacraft_testkit_base::parts::Part;

use crate::support::drawing::Drawing;
use crate::write::model::document::model_write::blank;
use crate::write::model::plan::model_safe::rect;
use crate::write::plan::write_core::{Open, open_bytes, shape_mut};

const PATTERN: &str = "FillPattern";
const SWITCH: &str = "FillGradientEnabled";
const STOPS: &str = "FillGradient";

/// Whose the stops of a gradient are: nobody's, those of what the shape follows, or the shape's own.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Stops {
    None,
    Above,
    Own,
}

/// What a shape holds of its fill, and whose the stops are that it has.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Fill {
    pattern: Option<f64>,
    switch: Option<f64>,
    stops: Stops,
}

impl Fill {
    /// Every fill of these tests: no pattern, none, a solid one, a hatch and a gradient, each with no switch, one that is off and one that is on. A gradient that is switched on may have stops of the shape's own.
    fn all() -> Vec<Fill> {
        let mut fills = Vec::new();
        for pattern in [None, Some(0.0), Some(1.0), Some(10.0), Some(33.0)] {
            for switch in [None, Some(0.0), Some(1.0)] {
                fills.extend([Stops::None, Stops::Above].map(|stops| Fill { pattern, switch, stops }));
            }
            fills.extend((pattern != Some(0.0)).then_some(Fill { pattern, switch: Some(1.0), stops: Stops::Own }));
        }
        fills
    }

    /// Whether the shape shows a gradient: a pattern of 25 to 40 is one, and any other but none has the one it follows unless its switch is off.
    fn is_gradient(self) -> bool {
        match (self.pattern, self.switch) {
            (Some(0.0), _) | (Some(1.0 | 10.0) | None, Some(0.0)) => false,
            (Some(33.0), _) | (_, Some(_)) => true,
            (_, None) => self.stops == Stops::Above,
        }
    }

    /// Gives the cells of the fill to the shape `id`, and takes out those the fill has not.
    fn give(self, doc: &mut Document, id: u32) {
        let sheet = Arc::make_mut(&mut shape_mut(doc, 0, id).sheet);
        for (name, value) in [(PATTERN, self.pattern), (SWITCH, self.switch)] {
            match value {
                Some(number) => drop(sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(number).unwrap()))),
                None => drop(sheet.cells.remove(name)),
            }
        }
        sheet.sections.retain(|section| section.name.as_str() != STOPS);
        if self.stops == Stops::Own {
            sheet.sections.push(Arc::new(red_to_blue()));
        }
    }

    /// What the caller of a save says that the shape `at` shows.
    fn shown(self, at: (u32, u32)) -> ShownEffects {
        let gradient =
            ShownGradient { dir: 0, angle: FRAC_PI_2, stops: vec![(0x00A4_AAB4, 0.0), (0x006F_7C90, 1.0)], see_through: None, outline: None };
        Arc::new(ShownLooks { gradients: self.is_gradient().then_some((at, gradient)).into_iter().collect(), ..ShownLooks::default() })
    }

    /// What is wrong of the fill that `shape` holds, if it is not this one. A shape with no pattern paints a solid one, and one with no switch has the switch `above` of what it follows: a read makes no cell where
    /// the style above gives the same, and makes both of a solid fill.
    fn miss(self, shape: &Shape, above: f64, what: &str) -> Option<String> {
        let said = [self.pattern.unwrap_or(1.0), self.switch.unwrap_or(above)];
        let number = |name: &str| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number());
        let held = [number(PATTERN).unwrap_or(1.0), number(SWITCH).unwrap_or(above)];
        let rows = shape.sheet.sections.iter().filter(|section| section.name.as_str() == STOPS).map(|section| section.rows.len()).sum::<usize>();
        let wanted = if self.stops == Stops::Own { 2 } else { 0 };
        (held != said || rows != wanted).then(|| format!("{what}: read as {held:?} with {rows} stops for {said:?} with {wanted}"))
    }
}

/// The stops of a gradient from red to blue.
fn red_to_blue() -> Section {
    let mut section = Section::new(STOPS, None);
    for (ix, (color, place)) in (0u32..).zip([("#ff0000", 0.0), ("#0000ff", 1.0)]) {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("GradientStopColor"), Cell::constant(Value::from_text(color)));
        row.cells.insert(CellName::new("GradientStopColorTrans"), Cell::constant(Value::from_text("0")));
        row.cells.insert(CellName::new("GradientStopPosition"), Cell::constant(Value::from_number(place).unwrap()));
        section.rows.push(Arc::new(row));
    }
    section
}

/// The `ID`s of the page and of its one shape.
fn place(doc: &Document) -> (u32, u32) {
    let page = doc.pages.get(0).unwrap();
    (page.id, page.shapes.iter().next().unwrap().id)
}

fn shape_of(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.iter().next().unwrap()
}

/// A drawing of one shape with the fill `fill`, as a new file of it is read. `colored` says whether the shape holds the colors of its fill, with which a hatch is one of the format's.
fn a_file_with(fill: Fill, colored: bool) -> Open {
    let mut doc = blank(1);
    let at = place(&doc);
    let sheet = Arc::make_mut(&mut shape_mut(&mut doc, 0, at.1).sheet);
    for (name, color) in [("FillForegnd", "#202020"), ("FillBkgnd", "#ffff00")] {
        match colored {
            true => drop(sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(color)))),
            false => drop(sheet.cells.remove(name)),
        }
    }
    fill.give(&mut doc, at.1);
    let options = WriteOptions { shown_effects: fill.shown(at), ..WriteOptions::default() };
    open_bytes(write_with(&doc, None, &options).unwrap_or_else(|e| panic!("{fill:?}, a new file: {e}")).bytes)
}

/// A drawing of another program: a rectangle that follows a style with a gradient, and says nothing of its fill.
fn a_file_under_a_gradient() -> Open {
    let common = concat!(
        r##"<draw:gradient draw:name="G1" draw:style="linear" draw:start-color="#ff0000" draw:end-color="#0000ff" draw:angle="0"/>"##,
        r##"<style:style style:name="Std" style:family="graphic"><style:graphic-properties draw:fill="gradient" draw:fill-gradient-name="G1"/></style:style>"##,
    );
    let auto = r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Std"><style:graphic-properties svg:stroke-width="0.1cm"/></style:style>"#;
    open_bytes(Drawing::a4().common(common).auto(auto).page(&rect("gr1", "2cm")).bytes())
}

/// Gives the shape of `file` the fill `now` in the place of `was`, saves it into its file and reads that.
fn saved_with(file: &Open, was: Fill, now: Fill) -> Result<Open, WriteError> {
    let (mut doc, at) = (file.doc.clone(), place(&file.doc));
    now.give(&mut doc, at.1);
    let index: &ShapeIndex = &file.index;
    let options = WriteOptions { shown_effects: now.shown(at), shown_effects_before: was.shown(at), ..WriteOptions::default() };
    Ok(open_bytes(write_with(&doc, Some(&OriginalPackage { bytes: &file.bytes, index }), &options)?.bytes))
}

/// **Every fill of `fills` in the place of every other**: the save into the file that `file_with` makes of the first is made, and the file read again has the second; so is the save that puts the first fill back.
/// `above` is the switch of the gradient that the shape follows.
fn each_fill_in_the_place_of_each_other(part: Part, fills: &[Fill], above: f64, file_with: impl Fn(Fill) -> Open) {
    let (mut saves, mut misses) = (0, Vec::new());
    for was in part.of(fills.iter().copied()) {
        let file = file_with(was);
        misses.extend(was.miss(shape_of(&file.doc), above, &format!("{was:?}, a new file")));
        for now in fills.iter().copied().filter(|now| *now != was) {
            let mut before = None;
            for (from, to, way) in [(was, now, "there"), (now, was, "and back")] {
                let what = format!("{was:?}, {now:?}, {way}");
                let saved = saved_with(before.as_ref().unwrap_or(&file), from, to);
                saves += 1;
                match saved {
                    Ok(saved) => {
                        misses.extend(to.miss(shape_of(&saved.doc), above, &what));
                        before = Some(saved);
                    }
                    Err(e) => {
                        misses.push(format!("{what}: {e}"));
                        break;
                    }
                }
            }
        }
    }
    assert!(misses.is_empty(), "{} of {saves} saves:\n{}", misses.len(), misses.join("\n"));
}

fn a_fill_of_no_color_changes_to_any_other(part: Part) {
    each_fill_in_the_place_of_each_other(part, &Fill::all(), 0.0, |fill| a_file_with(fill, false));
}
diacraft_testkit_base::in_parts!(a_fill_of_no_color_changes_to_any_other: part_1, part_2, part_3, part_4);

fn a_fill_with_its_colors_changes_to_any_other(part: Part) {
    each_fill_in_the_place_of_each_other(part, &Fill::all(), 0.0, |fill| a_file_with(fill, true));
}
diacraft_testkit_base::in_parts!(a_fill_with_its_colors_changes_to_any_other: part_1, part_2, part_3, part_4);

/// A read makes no cell of a value that the style above gives as well, so that a pattern of 1 and a switch that is on are none of the shape's own here.
fn a_fill_under_a_style_with_a_gradient_changes_to_any_other(part: Part) {
    let fills: Vec<Fill> = Fill::all().into_iter().filter(|fill| fill.stops != Stops::None).collect();
    let bare = Fill { pattern: None, switch: None, stops: Stops::Above };
    let file_with = |fill: Fill| match fill == bare {
        true => a_file_under_a_gradient(),
        false => saved_with(&a_file_under_a_gradient(), bare, fill).unwrap_or_else(|e| panic!("{fill:?} for the gradient of the style: {e}")),
    };
    each_fill_in_the_place_of_each_other(part, &fills, 1.0, file_with);
}
diacraft_testkit_base::in_parts!(a_fill_under_a_style_with_a_gradient_changes_to_any_other: part_1, part_2, part_3, part_4);

/// A shape that follows a theme and holds nothing of a fill goes from a theme with a gradient to one without and to one with a gradient again: it holds nothing still.
#[test]
fn a_shape_that_follows_its_theme_holds_no_switch_after_a_second_gradient() {
    let [gradient, solid] = [Stops::Above, Stops::None].map(|stops| Fill { pattern: Some(1.0), switch: None, stops });
    let first = a_file_with(gradient, false);
    let plain = saved_with(&first, gradient, solid).unwrap();
    let again = saved_with(&plain, solid, gradient).unwrap_or_else(|e| panic!("the second gradient: {e}"));
    for (what, file) in [("the first gradient", &first), ("no gradient", &plain), ("the second gradient", &again)] {
        assert!(shape_of(&file.doc).sheet.cell(SWITCH).is_none(), "{what}: {:?}", shape_of(&file.doc).sheet.cell(SWITCH));
    }
}
