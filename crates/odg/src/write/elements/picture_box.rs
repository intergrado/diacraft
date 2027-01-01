//! What a picture's box says as `fo:clip` on its own automatic graphic style (item 7), and which of its cells that attribute gives back.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Media, Sheet};

use crate::package::picturetype::crop::{Clip, Crop};
use crate::package::picturetype::own_size::own_size;
use crate::read::values::names::Ns;
use crate::read::values::units::LenUnit;
use crate::write::changes::compare::NewShape;
use crate::write::elements::frame::Editor;
use crate::write::elements::own::Tier2Edit;
use crate::write::markup::lengths::length_text;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};

/// The four cells of a picture's box, in the order of the shares [`Crop`] gives.
const CELLS: [&str; 4] = ["ImgWidth", "ImgOffsetX", "ImgHeight", "ImgOffsetY"];

/// The box of a picture that fills its frame.
const WHOLE: [f64; 4] = [1.0, 0.0, 1.0, 0.0];

/// How far the box a clip says may be from the model's for the clip to say it, in inches: a hundredth of a millimeter.
const NEAR: f64 = 0.01 / 25.4;

/// How far a number the file gives back may be from the model's for its cell to be left out of DiaCraft's data, in inches. It is no more than the check after a
/// save allows.
const SAME: f64 = 1e-8;

/// What a save does to the attribute, and the cells of the box that the file gives back without DiaCraft's data.
#[derive(Default)]
pub(in crate::write) struct BoxSaid {
    /// What is written to the style; `None` leaves the attribute as it is.
    pub op: Option<Op>,
    pub given: Vec<&'static str>,
}

impl Editor<'_, '_> {
    /// The own size of the picture `media` holds, read once for each picture of a package.
    pub(in crate::write) fn picture_size(&mut self, media: &Media) -> Option<[u32; 2]> {
        let Some(book) = self.pictures.as_deref_mut() else { return own_size(&media.bytes) };
        let at = (media.bytes.as_ptr() as usize, media.bytes.len());
        book.sizes.entry(at).or_insert_with(|| (Arc::clone(&media.bytes), own_size(&media.bytes))).1
    }
}

/// What the box of a picture with the cells of `sheet` says, where its own style says `held` as `fo:clip` in the file. `size` reads the picture's own size, and `unit`
/// is the unit the lengths are written in.
pub(in crate::write) fn box_said(sheet: &Sheet, held: Option<&str>, size: impl FnOnce() -> Option<[u32; 2]>, unit: LenUnit) -> BoxSaid {
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number());
    let (Some(width), Some(height)) = (number("Width").filter(|w| *w > 0.0), number("Height").filter(|h| *h > 0.0)) else {
        return BoxSaid::default();
    };
    let frame = [width, width, height, height];
    let model: [f64; 4] = std::array::from_fn(|at| number(CELLS[at]).map_or(WHOLE[at], |v| v / frame[at]));
    let near = |a: [f64; 4], b: [f64; 4]| (0..4).all(|at| ((a[at] - b[at]) * frame[at]).abs() <= NEAR);
    if held.is_none() && near(model, WHOLE) {
        return BoxSaid::default();
    }
    let Some(size) = size() else { return BoxSaid::default() };
    // What a read of the attribute gives: the shares to six places, as the reader writes them.
    let read = |said: &str| match Crop::parse(said) {
        Clip::Cut(crop) => crop.shares(size).map(|shares| shares.map(|s| (s * 1e6).round() / 1e6)),
        Clip::Nothing | Clip::Unreadable => None,
    };
    let in_file = held.and_then(read);
    let given = |shares: [f64; 4]| given_back(sheet, shares, frame);
    if near(model, in_file.unwrap_or(WHOLE)) {
        return BoxSaid { op: None, given: in_file.map(given).unwrap_or_default() };
    }
    let removed = in_file.map(|_| clip_op(Val::Remove));
    if near(model, WHOLE) {
        return BoxSaid { op: removed, given: in_file.map(|_| given(WHOLE)).unwrap_or_default() };
    }
    let written = Crop::of_shares(model, size).and_then(|crop| text(crop, unit));
    match written.as_deref().and_then(read).filter(|&back| near(model, back)) {
        Some(back) => BoxSaid { op: written.map(|said| clip_op(Val::Text(said))), given: given(back) },
        None => BoxSaid { op: removed, given: Vec::new() },
    }
}

/// The new shape to carry from, without the cells `given` back; `said` when there is none to leave out.
pub(in crate::write) fn without(said: Option<NewShape>, n: &NewShape, given: &[&str]) -> Option<NewShape> {
    if given.is_empty() {
        return said;
    }
    let mut copy = said.unwrap_or_else(|| n.clone());
    let sheet = Arc::make_mut(&mut Arc::make_mut(&mut copy.shape).sheet);
    for name in given {
        sheet.remove_cell(&CellAddr::direct(name));
    }
    Some(copy)
}

/// The edit of DiaCraft's data without the cells `given` back: they are neither set nor said to be gone, and what the style carried of them is let go.
pub(in crate::write) fn not_carried(edit: &Tier2Edit, given: &[&'static str]) -> Tier2Edit {
    let mut edit = edit.clone();
    edit.rebuilt.extend_from_slice(given);
    edit
}

fn clip_op(val: Val) -> Op {
    Op { prop: GRAPHIC, ns: Ns::Fo, local: "clip", val }
}

/// The cells of the sheet that reading `shares` gives back as they are: those whose number is within [`SAME`] of what is read and that hold no formula, or a share
/// of the frame as their formula.
fn given_back(sheet: &Sheet, shares: [f64; 4], frame: [f64; 4]) -> Vec<&'static str> {
    let as_it_is = |at: usize, name: &str| {
        let Some(cell) = sheet.cell(name) else { return false };
        let same = cell.value.as_ref().and_then(diacraft_doc::Value::number).is_some_and(|v| (v - shares[at] * frame[at]).abs() <= SAME);
        same && cell.formula.text().is_none_or(|formula| is_share(formula, if at < 2 { "Width" } else { "Height" }))
    };
    CELLS.into_iter().enumerate().filter(|&(at, name)| as_it_is(at, name)).map(|(_, name)| name).collect()
}

/// Whether `formula` is `of` times a number: `Width`, `Width*1.25`, `-Width*0.1`.
fn is_share(formula: &str, of: &str) -> bool {
    let formula = formula.strip_prefix('-').unwrap_or(formula);
    formula.strip_prefix(of).is_some_and(|rest| rest.is_empty() || rest.strip_prefix('*').is_some_and(|n| n.parse::<f64>().is_ok()))
}

/// The attribute's text: the four lengths to the micrometre, with commas.
fn text(crop: Crop, unit: LenUnit) -> Option<String> {
    let length = |micrometres: f64| {
        let whole = micrometres.round();
        length_text(if whole == 0.0 { 0.0 } else { whole / 25_400.0 }, unit)
    };
    let [top, right, bottom, left] = [length(crop.top)?, length(crop.right)?, length(crop.bottom)?, length(crop.left)?];
    Some(format!("rect({top}, {right}, {bottom}, {left})"))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/picture_box/tests.rs"]
mod tests;
