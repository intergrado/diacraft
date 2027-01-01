//! What the shapes of a drawing show of the cells an `.odg` extrusion is made from that they do not hold themselves: a bevel or a 3-D turn
//! from a theme, a master or a style sheet; and **the gradient each fill is** ([`gradient_shown`]). The writer reads the model's cells as they are, so the engine works them out as the renderer does
//! ([`LookReader`]) and hands the answers over beside the drawing (`diacraft_odg::WriteOptions::shown_effects`). **Nothing goes into a shape**: it keeps following its theme, its master and its style.
//!
//! A shape that shows no bevel, no turn and no gradient costs the five cells that say whether there is one. A deleted-member marker is skipped, as the writer skips it. Every shape visited and every cell read is a step of an allowance of its own.
//!
//! **Each sheet is charged by what it holds** against the memory the save has left, as every other copy a save makes is: a cell that holds a text is copied whole for each shape,
//! so a small file could ask for any amount.

mod gradient_shown;

use std::mem::size_of;
use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Reading, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Value};
use diacraft_odg::ShownLooks;
use gradient_shown::{Outlines, gradient_shown};

use super::{MAX_SHAPE_DEPTH, Work};
use crate::formatting::{LookReader, LookVal, lighting_angle, look_eval_ctx};

/// The most steps one walk takes: a drawing of a million shapes that all show a bevel is inside it.
const MOST_STEPS: u64 = 48_000_000;

/// What a shape's place in the map costs besides its sheet: the entry, in a table that may be half empty.
const ENTRY: u64 = 2 * size_of::<((u32, u32), Arc<Sheet>)>() as u64;

/// What the shapes of `doc` show of the effect cells that they do not hold, and the gradients their fills are, by the `ID` of the page and of the shape. Every page, at every depth; a group, a line
/// and a guide have no extrusion, and a group and a guide no fill of their own.
/// `room` is the memory the sheets may take; the bytes they hold are given with them, for the caller to take from what is left.
pub(crate) fn shown_effects(doc: &Document, room: u64) -> Result<(diacraft_odg::ShownEffects, u64), String> {
    let mut eval = look_eval_ctx();
    shown_by(&LookReader::new(doc, &mut eval), doc, room)
}

/// [`shown_effects`] by a reader of the caller's, which holds no answer for the shapes when it ends.
pub(crate) fn shown_by(look: &LookReader<'_, '_>, doc: &Document, room: u64) -> Result<(diacraft_odg::ShownEffects, u64), String> {
    let starved = || "there is not enough memory to save the bevels and the gradients the shapes show".to_owned();
    let too_much = || "the bevels, 3-D turns and gradients the shapes show would hold more memory than a save may".to_owned();
    let mut work = Work::new(MOST_STEPS, room);
    // A deleted-member marker is no shape of the drawing: the writer takes it out before it writes and gives it no element, so it is skipped below and
    // the reader resolves no member for it.
    let mut out = ShownLooks::default();
    let mut outlines = Outlines::new(doc);
    for page in &doc.pages {
        let mut stack: Vec<(ShapeRef, &Arc<Shape>)> = Vec::new();
        stack.try_reserve(page.shapes.len()).map_err(|_| starved())?;
        for (pos, shape) in page.shapes.iter().enumerate() {
            let pos = u32::try_from(pos).map_err(|_| "a page has too many shapes".to_owned())?;
            stack.push((ShapeRef::top(Owner::Page(page.id), pos), shape));
        }
        while let Some((at, shape)) = stack.pop() {
            work.tick(1)?;
            if shape.del {
                continue;
            }
            // A shape whose members are all markers is no group: it is written as the shape it is, with its markers in its data.
            if shape.has_members() {
                // The figure a group draws itself has a fill of its own, and a gradient: an organization chart card is one.
                let gradient = gradient_shown(look, &mut outlines, &at, &mut work)?;
                look.forget();
                if let Some(gradient) = gradient {
                    work.charge(0, gradient_shown::bytes(&gradient)).map_err(|_| too_much())?;
                    out.figures.try_reserve(1).map_err(|_| starved())?;
                    out.figures.insert((page.id, shape.id), gradient);
                }
                if at.path.len() <= MAX_SHAPE_DEPTH {
                    stack.try_reserve(shape.children.len()).map_err(|_| starved())?;
                    for (place, member) in shape.children.iter().enumerate() {
                        let place = u32::try_from(place).map_err(|_| "a group has too many members".to_owned())?;
                        stack.push((at.child(place), member));
                    }
                }
            } else if shape.kind != ShapeType::Guide {
                let gradient = gradient_shown(look, &mut outlines, &at, &mut work)?;
                let at = SheetRef::Shape(at);
                let shown = if !shape.sheet.cells.has_end("BeginX") { shown_of(look, &at, shape, &mut work)? } else { None };
                // The reader keeps an answer for each cell that follows the theme, and none is asked again past its shape.
                look.forget();
                if let Some(shown) = shown {
                    let bytes = work.sizer.sheet(&shown).saturating_add(ENTRY);
                    work.charge(0, bytes).map_err(|_| too_much())?;
                    out.effects.try_reserve(1).map_err(|_| starved())?;
                    out.effects.insert((page.id, shape.id), Arc::new(shown));
                }
                if let Some(gradient) = gradient {
                    work.charge(0, gradient_shown::bytes(&gradient)).map_err(|_| too_much())?;
                    out.gradients.try_reserve(1).map_err(|_| starved())?;
                    out.gradients.insert((page.id, shape.id), gradient);
                }
            }
        }
    }
    Ok((Arc::new(out), work.charged))
}

/// What the shape at `at` shows of the effect cells, `None` when it shows no bevel and no turn, or its own cells say all of what it shows (the writer then reads them as they are).
fn shown_of(look: &LookReader<'_, '_>, at: &SheetRef, shape: &Shape, work: &mut Work) -> Result<Option<Sheet>, String> {
    // A type is a whole number, rounded as the writer rounds it.
    let kind = |name: &str, work: &mut Work| -> Result<f64, String> {
        work.tick(1)?;
        Ok(look.num(at, &CellAddr::direct(name), 0.0).round())
    };
    let turn = kind("RotationType", work)?;
    if turn == 0.0 && kind("BevelTopType", work)? == 0.0 && kind("BevelBottomType", work)? == 0.0 {
        return Ok(None);
    }
    let mut shown = Sheet::default();
    let mut follows_another = false;
    for name in &diacraft_odg::EXTRUSION_CELLS {
        work.tick(1)?;
        let Some(cell) = value_of(look, at, name) else { continue };
        let own = shape.sheet.cell(name);
        // The shape says it itself only where its cell holds a value that is no theme marker.
        if own.is_none_or(|own| own.value.as_ref().is_none_or(|v| matches!(v.reading(), Reading::Themed))) {
            // A cell the shape takes from elsewhere counts while it says something: a zero says what no cell does.
            if own.is_none() && cell.value.as_ref().and_then(Value::number) == Some(0.0) {
                continue;
            }
            follows_another = true;
        }
        // (A sheet made here holds no unknown node: the cell goes in as any cell of a model does.)
        shown.set_cell(&CellAddr::direct(name), cell).map_err(|e| e.to_string())?;
    }
    Ok(follows_another.then_some(shown))
}

/// The cell `name` of `at` shows: a colour as `#rrggbb`, the lighting angle in radians with the unit `DEG`, any other number as the model holds it.
fn value_of(look: &LookReader<'_, '_>, at: &SheetRef, name: &str) -> Option<Cell> {
    let addr = CellAddr::direct(name);
    match name {
        "BevelDepthColor" => look.colour(at, &addr).map(|colour| Cell::constant(Value::from_text(&colour.hex()))),
        "BevelLightingAngle" => match look.val(at, &addr) {
            LookVal::Missing => None,
            _ => Value::from_number(lighting_angle(look, at).to_radians()).map(|value| Cell::constant(value).with_unit("DEG")),
        },
        _ => match look.val(at, &addr) {
            LookVal::Num(n) => Value::from_number(n).map(Cell::constant),
            LookVal::Colour(colour) => Some(Cell::constant(Value::from_text(&colour.hex()))),
            LookVal::Text(text) => Some(Cell::constant(Value::from_text(&text))),
            LookVal::Missing => None,
        },
    }
}
