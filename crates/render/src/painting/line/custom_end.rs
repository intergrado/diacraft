//! A line end drawn from a master (DD18).
//!
//! A `BeginArrow` or `EndArrow` of 254 whose formula is `USE("<name>")` names a master that is a line end by its `PatternFlags` (bit 2),
//! drawn pointing right. One top shape, a shape or a group, is laid in its own frame with its pin on the line's end point;
//! two or more are laid as they stand on the master's page, whose middle is on the end point ([`laid`]). Its sections are drawn as a shape's own are, in the line's colour and transparency, an outline as wide as its own `LineWeight` or, with none, as the line; its text, gradient fills and line ends are not
//! drawn, and a `USE` among them is not followed. Its size and its turn follow, and a turning end cuts the shaft at the back edge of its box ( `ends::box_share` and `ends::plan`).
//! DiaCraft's own line ends are drawn by their own rows ([`END_ROW`], [`END_PAINT_ROW`]). A master past a
//! cap (`survey`), one that is no line end, one with no geometry and one the line's sizes cannot draw are number 4 with the note, and a
//! `USE` that finds no master draws no end ([`Refusal`]).

mod form;
mod refusal;
mod survey;

pub(crate) use form::{Form, Sizing};
pub(crate) use refusal::Refusal;
pub(crate) use survey::Survey;

use std::sync::Arc;

use diacraft_doc::{CellAddr, FormulaSlot, Master, Owner, RowKey, ShapeRef, ShapeType, SheetRef};
use diacraft_formula::Expr;
use diacraft_geom::{combined_fill, finite_or_zero, kurbo::Size};
use kurbo::{Affine, BezPath};

use crate::cells::geometry;
use crate::cells::read::{Cx, sheet_of};
use crate::cells::style::{FillLook, Looks};
use crate::frames::frame::local_transform;
use crate::frames::limits::{MAX_END_DEPTH, MAX_END_ROWS, MAX_END_SECTIONS, MAX_END_SHAPES};
use crate::painting::fill::custom_pattern::{held_tops, laid_box, positive};
use crate::painting::line::ends::{Course, EndPart, Tips, classify, lines, segments};

/// The `PatternFlags` bit that makes a master a line end.
const IS_END: u32 = 2;
/// The bit that keeps the end upright (`0x100`).
const UPRIGHT: u32 = 256;
/// The bit that makes the end scaled (`0x400`).
const SCALED: u32 = 1024;

/// The name of the `User` row of the top shape of a line-end master of DiaCraft's own (the 30 designs of `diacraft_engine::line_styles`):
/// its `Value` is the design's id. The box of such a master is one line weight high at Medium and reaches from its tip back to where
/// its figures stop the line, never less than its height; each shape is drawn with its own width: its outline is as wide as its
/// `LineWeight`, a length of the master scaled with the drawing, and a `LineWeight` of 0 is the box's height, the line's weight. A
/// stroke of another width is written as a filled band, and an older master whose strokes hold their old lengths is still drawn as
/// before. A program that knows no such rows draws the whole figure in the line's colour, each outline at its own weight on paper and
/// one of 0 pt at the line's.
pub const END_ROW: &str = "DiaCraftLineEnd";
/// The name of the `User` row of a shape of such a master that keeps its own fill and line colours, under the line's transparency; every
/// other shape takes the line's colour, as any custom end does.
pub const END_PAINT_ROW: &str = "DiaCraftEndPaint";
/// What [`END_PAINT_ROW`] holds for a shape that keeps its own colours.
pub const END_PAINT_OWN: &str = "own";

/// A line end's caps.
pub(crate) const END_CAPS: Caps = Caps { sections: MAX_END_SECTIONS, rows: MAX_END_ROWS, shapes: MAX_END_SHAPES, depth: MAX_END_DEPTH };

/// The caps a master drawn as a pattern is counted against before anything of it is built: a line end's or a fill or line pattern's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Caps {
    pub sections: usize,
    pub rows: usize,
    pub shapes: usize,
    pub depth: usize,
}

/// What a master holds, counted against [`Caps`] before it is built.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Count {
    /// Shapes of the master, a group's members counted.
    pub shapes: usize,
    /// Rows of geometry over all of them.
    pub rows: usize,
}

/// The top shapes of a line end's master that are drawn, and the box that the end goes by: one shape's, or the page of two or more.
struct Standing {
    /// The shapes, the first one last (a guide counts as one and is not drawn), each with what takes its frame to the end's, whose origin stands on the line's end point.
    tops: Vec<(ShapeRef, Affine)>,
    /// The height of the box, which an unscaled end is sized by, and its width.
    height: f64,
    width: f64,
    /// How far behind the origin the back edge of the box is, never less than 0: where a turning end cuts the line.
    back: f64,
}

impl Caps {
    /// The most rows a build of a master within the caps counts: its rows, and one for each section it lists (`geometry::build`).
    pub(crate) const fn built_rows(&self) -> usize {
        self.rows.saturating_add(self.sections)
    }
}

/// The name a cell's `USE` holds, when its formula is one (`USE("Name")` or `USE({GUID})`): found through inheritance, so a connector that inherits the end from its master has it.
pub(crate) fn used_name(cx: &Cx<'_, '_>, at: &SheetRef, cell: &str) -> Option<Arc<str>> {
    let found = cx.res.resolve(at, &CellAddr::direct(cell))?;
    let FormulaSlot::Local(formula) = &found.formula.cell?.formula else { return None };
    match formula.ast.as_ref().ok()? {
        Expr::Call(call) if call.is("USE") => match call.args.first() {
            Some(Some(Expr::Str(name) | Expr::Guid(name))) => Some(Arc::clone(name)),
            _ => None,
        },
        _ => None,
    }
}

/// Counts what `master` holds against `caps`: `Err(PastCaps)` past one, `Err(NoGeometry)` for a master with no top shape or no section in any
/// shape. A look at each layer of each shape, not at each row, so a master of a million rows costs what a master of ten does; nothing is built. **The one count** a line end and a pattern share.
pub(crate) fn count(cx: &Cx<'_, '_>, master: &Master, caps: &Caps) -> Result<Count, Refusal> {
    let owner = Owner::Master(master.id);
    let tops = cx.res.shapes(owner).map_or(0, |tops| tops.len());
    if tops == 0 {
        return Err(Refusal::NoGeometry);
    }
    // The tops are held to the cap of shapes before any is listed.
    if tops > caps.shapes {
        return Err(Refusal::PastCaps);
    }
    let (mut shapes, mut sections, mut rows) = (0usize, 0usize, 0usize);
    let mut stack: Vec<(ShapeRef, usize)> =
        (0..tops).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| (ShapeRef::top(owner, i), 0usize)).collect();
    while let Some((at, depth)) = stack.pop() {
        let Some(shape) = cx.res.shape(&at) else { return Err(Refusal::NoGeometry) };
        if shape.del {
            continue;
        }
        shapes = shapes.saturating_add(1);
        // The shapes counted, and the ones waiting, are held to the cap before any member is listed: a group of a million members is refused at once.
        let pending = shapes.saturating_add(stack.len()).saturating_add(shape.children.len());
        if depth >= caps.depth || pending > caps.shapes {
            return Err(Refusal::PastCaps);
        }
        let sheet = sheet_of(&at);
        match cx.res.effective_sections_within(&sheet, "Geometry", caps.sections.saturating_sub(sections)) {
            Some(Ok(keys)) => {
                sections = sections.saturating_add(keys.len());
                for key in &keys {
                    rows = rows.saturating_add(cx.res.rows_held(&sheet, key).unwrap_or(0));
                    if rows > caps.rows {
                        return Err(Refusal::PastCaps);
                    }
                }
            }
            Some(Err(_)) => return Err(Refusal::PastCaps),
            None => {}
        }
        for i in (0..shape.children.len()).rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push((at.child(i), depth + 1));
            }
        }
    }
    // A master with no section in any shape has nothing to draw, and is refused before any work is charged.
    if sections == 0 {
        return Err(Refusal::NoGeometry);
    }
    Ok(Count { shapes, rows })
}

/// Counts what `master` holds, and refuses it when it is no line end or is past a cap, by [`count`] with [`END_CAPS`].
/// The frame charges the counted rows as work before the master is built, so a page of lines that name one master is counted.
pub(crate) fn survey(cx: &Cx<'_, '_>, master: &Master) -> Result<Survey, Refusal> {
    let flags = master.pattern_flags.unwrap_or(0);
    if flags & IS_END == 0 {
        return Err(Refusal::NotAnEnd);
    }
    let Count { shapes, rows } = count(cx, master, &END_CAPS)?;
    Ok(Survey { shapes, rows, flags, master: master.id })
}

/// How many copies of an end a line of this `path` takes at each of its ends: one for every open line of it, or for every one of its `tips`, which is
/// what `ends::plan` puts a mark on.
pub(crate) fn copies_on(path: &BezPath, jump_gaps: bool, tips: Option<&Tips>) -> usize {
    let takes = |course: Course| match course {
        Course::Open(open) => tips.is_none_or(|t| t.takes(&open)),
        Course::Closed | Course::Directionless => false,
    };
    lines(path, jump_gaps).iter().filter(|line| takes(classify(&segments(line)))).count()
}

/// The text of the `Value` of the `User` row `name` of the shape at `at`.
fn user_text(cx: &Cx<'_, '_>, at: &SheetRef, name: &str) -> Option<Arc<str>> {
    cx.text_at(at, &CellAddr::in_row("User", None, RowKey::name(name), "Value"))
}

/// The shapes of the master `id` and their box. **One** shape is laid in its own frame with its pin on the origin: its own turn, its flips and its place on the page do not count. **Two or more** are
/// laid as they stand on the master's page, whose middle is the origin, or the middle of the box round them all where the page has no size.
fn laid(cx: &Cx<'_, '_>, id: u32) -> Standing {
    let number = |at: &SheetRef, name: &str| finite_or_zero(cx.num(at, name));
    let tops = held_tops(cx, Owner::Master(id));
    let count = tops.len();
    if let [only] = tops.as_slice() {
        let sheet = sheet_of(only);
        let (pin, height, width) = (number(&sheet, "LocPinX"), number(&sheet, "Height"), number(&sheet, "Width"));
        let to_pin = Affine::translate((-pin, -number(&sheet, "LocPinY")));
        // The box runs from `-pin` to `width - pin` along the end: its back is the lower of the two.
        let back = pin.max(pin - width).max(0.0);
        return Standing { tops: vec![(only.clone(), to_pin)], height, width, back };
    }
    let shown = tops.into_iter().rev().filter(|top| cx.res.shape(top).is_some_and(|shape| shape.kind != ShapeType::Guide));
    let placed: Vec<(ShapeRef, Affine)> = shown.map(|top| (top.clone(), local_transform(cx, &sheet_of(&top)))).collect();
    let boxes = placed.iter().map(|(top, on_the_page)| {
        let sheet = sheet_of(top);
        on_the_page.transform_rect_bbox(Size::new(number(&sheet, "Width"), number(&sheet, "Height")).to_rect())
    });
    let shapes = boxes.reduce(|all, held| all.union(held)).unwrap_or_default();
    let page = laid_box(shapes, count, (positive(cx, id, "PageWidth"), positive(cx, id, "PageHeight")));
    let to_middle = Affine::translate(-page.center().to_vec2());
    let tops = placed.into_iter().map(|(top, on_the_page)| (top, to_middle * on_the_page)).collect();
    Standing { tops, height: page.height(), width: page.width(), back: (page.width() / 2.0).max(0.0) }
}

/// Builds the master `survey` counted: the sections of each shape as a shape draws them, moved to where the master stands on the line's end point ([`laid`]). `rows_left` is what the frame may still build. The caps the
/// survey held the rows to hold them again by the paths they make.
pub(crate) fn build(cx: &Cx<'_, '_>, survey: &Survey, rows_left: usize) -> Result<Form, Refusal> {
    let rows_left = rows_left.min(END_CAPS.built_rows());
    let who = || "a line end's master".to_owned();
    let (mut fill, mut stroke) = (BezPath::new(), BezPath::new());
    let (mut parts, mut weighted): (Vec<EndPart>, Vec<EndPart>) = (Vec::new(), Vec::new());
    let mut rows = 0usize;
    let Standing { tops, height: box_height, width: box_width, back } = laid(cx, survey.master);
    let styled = tops.last().and_then(|(first, _)| user_text(cx, &sheet_of(first), END_ROW)).is_some_and(|id| !id.is_empty());
    // An older end of DiaCraft's own, whose box is square, is cut at the back of its figure, and so is any other end in a drawing of an OpenDocument file.
    let older = styled && (box_width - box_height).abs() <= box_height.abs() * 1.0e-9;
    let figure = older || (!styled && cx.doc.line_measure.is_font());
    let box_back = (!figure).then_some(back);
    let mut stack: Vec<(ShapeRef, Affine, usize)> = tops.into_iter().map(|(top, to_end)| (top, to_end, 0)).collect();
    while let Some((at, parent, depth)) = stack.pop() {
        let Some(shape) = cx.res.shape(&at) else { continue };
        if shape.del || shape.kind == ShapeType::Guide || depth >= MAX_END_DEPTH {
            continue;
        }
        let sheet = sheet_of(&at);
        let affine = if depth == 0 { parent } else { parent * local_transform(cx, &sheet) };
        let size = Size::new(finite_or_zero(cx.num(&sheet, "Width")), finite_or_zero(cx.num(&sheet, "Height")));
        let Some(geom) = geometry::build(cx, &sheet, size, rows_left.saturating_sub(rows), &who) else { return Err(Refusal::PastCaps) };
        rows = rows.saturating_add(geom.rows);
        // The shape's own look says whether it fills and whether it outlines (a fill pattern or a line pattern of 0 paints none of its sections).
        let no_fill = matches!(Looks::fill(cx, &sheet, None, &who), FillLook::None);
        let outlined = Looks::line(cx, &sheet, None, &who).is_some();
        let filled = combined_fill(geom.sections.iter().filter(|s| s.flags.paint(no_fill).fill).map(|s| (&s.fill, s.flags)));
        let mut outline = BezPath::new();
        if outlined {
            for section in geom.sections.iter().filter(|s| s.flags.paint(false).stroke) {
                outline.extend((affine * section.stroke.clone()).elements().iter().copied());
            }
        }
        if styled {
            let own = user_text(cx, &sheet, END_PAINT_ROW).is_some_and(|word| &*word == END_PAINT_OWN);
            let colour = |name: &str| own.then(|| cx.colour(&sheet, name)).flatten();
            let held = finite_or_zero(cx.num(&sheet, "LineWeight")).max(0.0);
            let part = EndPart {
                fill: affine * filled,
                stroke: outline,
                fill_color: colour("FillForegnd"),
                stroke_color: colour("LineColor"),
                width: if held == 0.0 { box_height } else { held },
                cap: finite_or_zero(cx.num(&sheet, "LineCap")).clamp(0.0, 2.0) as u8,
                thinnest: false,
            };
            if !(part.fill.is_empty() && part.stroke.is_empty()) {
                parts.push(part);
            }
        } else {
            fill.extend((affine * filled).elements().iter().copied());
            // An outline with a weight of its own keeps it on paper; one of none is as wide as the line, and in a scaled end a hairline. No reading says what a scaled end of no
            // weight does: it is drawn as a line pattern's is.
            let weight = finite_or_zero(cx.num(&sheet, "LineWeight")).max(0.0);
            if weight > 0.0 || survey.flags & SCALED != 0 {
                add_weighted(&mut weighted, weight, &outline);
            } else {
                stroke.extend(outline.elements().iter().copied());
            }
        }
        for i in (0..shape.children.len()).rev() {
            if let Ok(i) = u32::try_from(i) {
                stack.push((at.child(i), affine, depth + 1));
            }
        }
    }
    if fill.is_empty() && stroke.is_empty() && parts.is_empty() && weighted.is_empty() {
        return Err(Refusal::NoGeometry);
    }
    if !(fill.is_finite() && stroke.is_finite() && parts.iter().chain(&weighted).all(|p| p.fill.is_finite() && p.stroke.is_finite())) {
        return Err(Refusal::Unusable);
    }
    Ok(Form { fill, stroke, parts, weighted, box_height, box_back, upright: survey.flags & UPRIGHT != 0, scaled: survey.flags & SCALED != 0, rows })
}

/// Adds `outline` to the part of `parts` whose width is `weight` paper inches, or to a new one: the outlines of one weight are one path, so that where two cross, a see-through line is
/// painted once.
fn add_weighted(parts: &mut Vec<EndPart>, weight: f64, outline: &BezPath) {
    if outline.is_empty() {
        return;
    }
    match parts.iter_mut().find(|part| part.width.to_bits() == weight.to_bits()) {
        Some(part) => part.stroke.extend(outline.elements().iter().copied()),
        None => parts.push(EndPart {
            fill: BezPath::new(),
            stroke: outline.clone(),
            fill_color: None,
            stroke_color: None,
            width: weight,
            cap: 0,
            thinnest: weight <= 0.0,
        }),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/line/custom_end/tests.rs"]
mod tests;
