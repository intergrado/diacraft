//! The shapes of the classes of a diagram: each class an instance of its master with its text and, after it, an instance for each member and the separator
//! between its attributes and methods, all tied to it as a drop ties them. They stand on the page as they are made, at no place yet: [`Boxes::stand`] puts them there.

mod maker;

use std::sync::Arc;

use diacraft_calc::{Budget, EvalResult, Value as Calc, evaluate_text_with};
use diacraft_doc::{Document, Owner, ShapeList, ShapeRef, SheetRef};
use diacraft_mermaid::ClassDiagram;

use maker::Maker;

use super::sizes::{Lengths, MEMBER_HEIGHT};
use crate::draw::page_mut;
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::Ruler;
use crate::graphpage::node::Place;
use crate::graphpage::{Meter, NoMemory};
use crate::stencil::length;

/// The most steps the evaluator takes for one measurement.
const MEASURE_STEPS: u64 = 100_000;

/// The classes that are made: their shapes stand on the page, each followed by its items.
pub(super) struct Boxes {
    pub(super) classes: Vec<Boxed>,
}

/// A class that is made.
pub(super) struct Boxed {
    pub(super) id: u32,
    /// The place of its shape among the page's shapes. Its items follow it.
    place: usize,
    /// How large it is, known once it is measured.
    pub(super) size: (f64, f64),
    /// The height of its header.
    header: f64,
    lengths: Lengths,
    is_keyword_shown: bool,
    /// Whether its name may take more than a line.
    may_wrap: bool,
    items: Vec<Item>,
}

/// A member or the separator of a class.
#[derive(Clone, Copy)]
struct Item {
    height: f64,
    /// Whether it is a member whose text may take more than a line.
    may_wrap: bool,
    is_separator: bool,
}

impl Boxes {
    /// The middle of each class and its size, at the lower left corners `corners`.
    pub(super) fn places(&self, corners: &[(f64, f64)]) -> Vec<Place> {
        let place = |(class, &(left, bottom)): (&Boxed, &(f64, f64))| {
            let size = class.size;
            Place { centre: (left + size.0 / 2.0, bottom + size.1 / 2.0), size }
        };
        self.classes.iter().zip(corners).map(place).collect()
    }

    /// Puts each class with its lower left corner at its place of `corners`, its items stacked under its header.
    pub(super) fn stand(&self, doc: &mut Document, page: u32, corners: &[(f64, f64)]) -> Result<(), NoMemory> {
        let held = &mut page_mut(doc, page).ok_or(NoMemory)?.shapes;
        for (class, &(left, bottom)) in self.classes.iter().zip(corners) {
            let shape = held.get_mut(class.place).ok_or(NoMemory)?;
            let sheet = Arc::make_mut(&mut Arc::make_mut(shape).sheet);
            put(sheet, "PinX", length(left));
            put(sheet, "PinY", length(bottom));
            put(sheet, "Height", length(class.size.1));
            let middle = left + class.size.0 / 2.0;
            let mut top = bottom + class.size.1 - class.header - class.lengths.margin;
            for (at, item) in (class.place.saturating_add(1)..).zip(&class.items) {
                let sheet = Arc::make_mut(&mut Arc::make_mut(held.get_mut(at).ok_or(NoMemory)?).sheet);
                put(sheet, "PinX", length(middle));
                put(sheet, "PinY", length(top - item.height / 2.0));
                top -= item.height;
            }
        }
        Ok(())
    }
}

/// Makes the classes of `diagram` on the page `page`, which holds nothing, and works out their sizes.
pub(super) fn make(
    doc: &mut Document,
    page: u32,
    diagram: &ClassDiagram,
    given: &mut Instances,
    ruler: &mut Ruler,
    meter: &mut Meter,
) -> Result<Boxes, Unmade> {
    let mut maker = Maker::new(page, given, meter, ruler);
    let mut classes = Vec::with_capacity(diagram.classes.len());
    for class in &diagram.classes {
        classes.push(maker.class(doc, class)?);
    }
    let shapes = maker.into_shapes();
    page_mut(doc, page).ok_or(NoMemory)?.shapes = ShapeList::from_vec(shapes);
    let mut boxes = Boxes { classes };
    measure(doc, page, &mut boxes);
    Ok(boxes)
}

/// Works out how high the texts are that may take more than a line, and from that how high each class is.
fn measure(doc: &Document, page: u32, boxes: &mut Boxes) {
    for class in &mut boxes.classes {
        let mut items = 0.0;
        for (at, item) in (class.place.saturating_add(1)..).zip(&mut class.items) {
            if item.may_wrap && !item.is_separator {
                item.height = text_height(doc, page, at).map_or(MEMBER_HEIGHT, |need| need.max(MEMBER_HEIGHT));
            }
            items += item.height;
        }
        let name = if class.may_wrap { text_height(doc, page, class.place).unwrap_or(0.0) } else { 0.0 };
        class.header = class.lengths.header(class.is_keyword_shown, name);
        class.size.1 = class.lengths.height(class.header, items);
    }
}

/// The height the text of the shape at `place` of the page needs at its width, in inches.
fn text_height(doc: &Document, page: u32, place: usize) -> Option<f64> {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page), u32::try_from(place).ok()?));
    let options = crate::measure::eval_options();
    let done = evaluate_text_with(doc, &sheet, None, "TEXTHEIGHT(TheText,Width)", &options, &Budget::with_steps(MEASURE_STEPS));
    let EvalResult::Value(Calc::Number(need)) = done.result else { return None };
    need.stored.is_finite().then_some(need.stored)
}
