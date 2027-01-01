//! Words that can be read on a theme of DiaCraft's own: a text colour of the theme that stands below 4.5 to 1 on what the words stand on gives way to
//! the first of the theme's dark colour, its light one, white and black that reads there. The light colour is white on the five themes, and a pale colour of its own on a colour set.
//!
//! **What the words stand on is what one sees there.** It is the paper for a connector and any other line, for a shape that paints no fill or is smaller than its letters, and for a text block off its
//! shape's box; else the fill, that of a block arrow and of any other shape along a line with a filled body too, a gradient by the colour at its middle, and as much of the paper as the fill lets through. A hatch, a picture of a pattern and a fill that cannot be worked out ask for no other
//! colour.
//!
//! A look (`look.rs`) says what the lists give, once for all its shapes ([`ThemeWords`]). What a shape holds of its own is read on the shape: the four cells of the fill are asked whether they
//! follow the theme, and its sections and its text block are read only where the colour on the paper is another than the colour on the fill.

use std::sync::Arc;

use diacraft_color::{Rgba, colour_between};
use diacraft_doc::{CellAddr, Document, FillEntry, Formula, FormulaSlot, Resolver, RowKey, SectionKey, ShapeType, SheetRef, Theme};

use crate::eval::reading::cells::{CellEval, memo_cost};
use crate::eval::values::value::{Rgb, Value};
use crate::eval::{CellAddress, Env, EvalCtx, Evaluator, OperandMode};
use crate::theme::eval::{Found, Out, QColour, Sel, spent};
use crate::theme::look_answers::names_no_property;
use crate::theme::names::P;

/// The contrast ratio of WCAG 2 from which words read.
pub(super) const READABLE: f64 = 4.5;

/// The paper, which the words beside a shape stand on.
pub(super) const PAPER: Rgb = Rgb { r: 255, g: 255, b: 255 };

pub(super) const BLACK: Rgb = Rgb { r: 0, g: 0, b: 0 };

/// The `FillPattern` of a fill of one colour.
const PLAIN: f64 = 1.0;

/// The numbers of `FillPattern` that are a gradient of the two colours of the fill, and those of them that run from the second colour to the first and back.
const NUMBERED_GRADIENTS: std::ops::RangeInclusive<f64> = 25.0..=40.0;
const THERE_AND_BACK: [f64; 2] = [26.0, 29.0];

/// A text block whose edge is this near to an edge of the box, in inches, lies beside the box and not on it: the specs of the stencils give a block's place in shares of three figures.
const ON_THE_EDGE: f64 = 1.0e-3;

/// The most stops of a gradient that are painted.
const MAX_STOPS: usize = 10;

/// The most rows of a `FillGradient` section, over a shape, its master and its styles, that are looked at.
const MAX_STOP_ROWS: usize = 256;

/// The most `Geometry` sections of a shape that are asked whether they paint its fill: as many as are drawn.
const MAX_SECTIONS: usize = 1_024;

/// The most rows of a `Geometry` section that is asked whether it is closed. A longer one is no body.
const MAX_ROWS: usize = 1_024;

/// How near the two ends of a path come where it is closed, in inches.
const CLOSED: f64 = 1.0e-6;

const GRADIENT: &str = "FillGradient";
const GEOMETRY: &str = "Geometry";

/// The cells of a `Geometry` section that each keep it from painting the fill.
const UNFILLED: [&str; 2] = ["NoFill", "NoShow"];

/// The cells of a stop: its colour, its transparency and its place.
const STOP: [&str; 3] = ["GradientStopColor", "GradientStopColorTrans", "GradientStopPosition"];

/// The cells of the fill and of the box and its text block that the colour of the words is worked out from, beside the rows of [`GRADIENT`], the cells [`UNFILLED`] of each section and the size of
/// the letters.
const GROUND: [&str; 14] = [
    "FillPattern",
    "FillForegnd",
    "FillForegndTrans",
    "FillGradientEnabled",
    "FillBkgnd",
    "FillBkgndTrans",
    "TxtPinX",
    "TxtLocPinX",
    "TxtWidth",
    "TxtPinY",
    "TxtLocPinY",
    "TxtHeight",
    "Width",
    "Height",
];

/// What the lists of a theme of DiaCraft's say of the words of every shape of one look.
#[derive(Debug)]
pub(crate) struct ThemeWords {
    /// The colour the lists give the words.
    pub(super) own: Rgb,
    /// The theme's dark colour (`dk1`).
    dark: Option<Rgb>,
    /// The colour that the lists give words on a dark fill ([`Evaluator::light_words`]).
    light: Option<Rgb>,
    /// The colour of the words on the paper.
    beside: Rgb,
    /// Whether the lists of connectors answer for the shapes: the words of one stand on the paper, but for one with a filled body.
    connector: bool,
    fill: ThemeFill,
}

/// The fill that the lists give every shape of one look. What the theme does not answer is `None`.
#[derive(Debug, Default)]
struct ThemeFill {
    pattern: Option<f64>,
    colour: Option<Rgb>,
    transparency: f64,
    /// The stops of a gradient in their own order, each with its place; none for any other fill.
    stops: Vec<(f64, Rgba)>,
}

impl ThemeWords {
    /// The colour of the words on `ground`: their own where it reads there, else the first of the theme's dark colour, its light one, white and black that does. One of the two last does on any colour.
    fn on(&self, ground: Rgb) -> Rgb {
        let reads = |words: &Rgb| rgba(*words, 0.0).contrast(rgba(ground, 0.0)) >= READABLE;
        [Some(self.own), self.dark, self.light, Some(PAPER), Some(BLACK)].into_iter().flatten().find(reads).unwrap_or(self.own)
    }
}

impl<'d> Evaluator<'d, '_> {
    /// The property `p` that the lists give as `own`: the words of a theme of DiaCraft's take the colour that reads on what they stand on, and any other property and theme is as the lists say.
    pub(super) fn readable(&mut self, sel: &Sel<'d>, p: P, own: Value) -> Out<Value> {
        if p != P::TextColour || !ours(sel) {
            return Ok(own);
        }
        if self.ctx.plain_words {
            self.ctx.words_asked = true;
            return Ok(own);
        }
        // Matrix 0 gives the root style's cell, which may hold a number of the palette.
        let Ok(Some(words)) = self.read_color(&own, &Env::new(sel.sheet.clone(), None)) else { return Ok(own) };
        let look = self.theme_words(sel, words);
        let shown = self.words_on(&sel.sheet, &look);
        if self.exhausted() {
            return Err(spent());
        }
        Ok(if shown == words { own } else { Value::Color(shown) })
    }

    /// What the lists say of the words of every shape of the look of `sel`, whose own colour is `own`.
    pub(super) fn theme_words(&mut self, sel: &Sel<'d>, own: Rgb) -> ThemeWords {
        let dark = self.property(sel, P::Slot(0)).ok().and_then(colour_of);
        let light = self.light_words(sel);
        let mut look = ThemeWords { own, dark, light, beside: own, connector: sel.connector, fill: self.theme_fill(sel) };
        look.beside = look.on(PAPER);
        look
    }

    fn theme_fill(&mut self, sel: &Sel<'d>) -> ThemeFill {
        ThemeFill {
            pattern: self.property(sel, P::FillPattern).ok().and_then(|v| number_of(&v)),
            colour: self.property(sel, P::FillColour).ok().and_then(colour_of),
            transparency: self.property(sel, P::FillTrans).ok().and_then(|v| number_of(&v)).unwrap_or(0.0),
            stops: self.theme_stops(sel),
        }
    }

    fn theme_stops(&mut self, sel: &Sel<'d>) -> Vec<(f64, Rgba)> {
        let Ok(Found::Entry(FillEntry::Gradient(gradient), _)) = self.fill_entry(sel) else { return Vec::new() };
        let mut stops = Vec::new();
        for stop in gradient.stops.iter().take(MAX_STOPS) {
            let Ok((colour, alpha)) = self.resolve(sel, &stop.colour, QColour::Fill) else { return Vec::new() };
            stops.push((stop.pos, rgba(colour, 1.0 - alpha)));
        }
        stops
    }

    /// The colour of the words of `sheet`, which has the look that `look` was found for.
    pub(super) fn words_on(&mut self, sheet: &SheetRef, look: &ThemeWords) -> Rgb {
        let inside = self.ground(sheet, &look.fill).map_or(look.own, |ground| look.on(ground));
        // The sections, the letters and the text block are read only where they decide.
        let off_the_fill = |ev: &mut Self| {
            // The box of a shape along a line says nothing of its body, whichever lists answer for it.
            let along_a_line = look.connector || ev.is_one_dimensional(sheet);
            if let Some(body) = along_a_line.then(|| ev.body_of(sheet)).flatten() {
                return !ev.stands_on(sheet, body);
            }
            look.connector || ev.paints_no_fill(sheet) || ev.is_smaller_than_its_letters(sheet) || ev.block_lies_beside(sheet)
        };
        if inside != look.beside && off_the_fill(self) { look.beside } else { inside }
    }

    /// The light colour of the lists for words of `sheet` that are shown in pure white: it does not read on their fill, or they would be shown in it, but it is better there than the lists' own colour. `None`
    /// for words of another colour, and where it is no better.
    pub(super) fn light_for_white(&mut self, sheet: &SheetRef, look: &ThemeWords, shown: Rgb) -> Option<Rgb> {
        let light = look.light.filter(|_| shown == PAPER)?;
        let ground = rgba(self.ground(sheet, &look.fill)?, 0.0);
        let stands_out = |words: Rgb| rgba(words, 0.0).contrast(ground);
        (stands_out(light) > stands_out(look.own)).then_some(light)
    }

    // ---- the fill ----------------------------------------------------------------------------------------------------------

    /// The colour of the fill of `sheet` as it is seen on the paper, at its middle for a gradient: the paper for no fill, and `None` for a pattern and for a fill that has no answer.
    /// `theme` is the fill of the shapes that hold none of their own.
    fn ground(&mut self, sheet: &SheetRef, theme: &ThemeFill) -> Option<Rgb> {
        let pattern = if self.follows(sheet, &direct("FillPattern")) { theme.pattern } else { self.number_seen(sheet, "FillPattern") }?;
        if pattern == 0.0 {
            return Some(PAPER);
        }
        let gradient = if self.follows(sheet, &direct("FillGradientEnabled")) {
            !theme.stops.is_empty() && !self.has_a_fixed_fill(sheet)
        } else {
            self.number_seen(sheet, "FillGradientEnabled").is_some_and(|flag| flag != 0.0)
        };
        if gradient {
            return self.middle(sheet, theme).map(on_the_paper);
        }
        let fore = |ev: &mut Self| {
            let colour = if ev.follows(sheet, &direct("FillForegnd")) { theme.colour } else { ev.colour_seen(sheet, "FillForegnd", PAPER) }?;
            let transparency = if ev.follows(sheet, &direct("FillForegndTrans")) {
                theme.transparency
            } else {
                ev.number_seen(sheet, "FillForegndTrans").unwrap_or(0.0)
            };
            Some(rgba(colour, transparency))
        };
        if pattern == PLAIN || THERE_AND_BACK.contains(&pattern) {
            return fore(self).map(on_the_paper);
        }
        if !NUMBERED_GRADIENTS.contains(&pattern) || pattern.fract() != 0.0 {
            return None;
        }
        let back = rgba(self.colour_seen(sheet, "FillBkgnd", BLACK)?, self.number_seen(sheet, "FillBkgndTrans").unwrap_or(0.0));
        Some(on_the_paper(fore(self)?.lerp(back, 0.5)))
    }

    /// The colour of the gradient of `sheet` at its middle. The stops are the theme's where the rows of each follow it, and else the rows as they are painted: a cell that follows the theme gives
    /// what its stop does, a row with no colour is left out, and no rows at all are the two colours of the fill.
    fn middle(&mut self, sheet: &SheetRef, theme: &ThemeFill) -> Option<Rgba> {
        let rows = (0_u32..).zip(&theme.stops).map(|(ix, _)| RowKey::Ix(ix)).collect::<Vec<_>>();
        let of_the_theme = !rows.is_empty() && rows.iter().all(|row| STOP.iter().all(|cell| self.follows(sheet, &stop_cell(row, cell))));
        let mut stops = if of_the_theme { theme.stops.clone() } else { self.stops_seen(sheet, theme)? };
        if stops.is_empty() {
            for (place, cell, missing) in [(0.0, "FillForegnd", PAPER), (1.0, "FillBkgnd", BLACK)] {
                stops.push((place, rgba(self.colour_seen(sheet, cell, missing)?, 0.0)));
            }
        }
        stops.sort_by(|a, b| a.0.total_cmp(&b.0));
        Some(colour_between(&stops, |stop| *stop, 0.5))
    }

    fn stops_seen(&mut self, sheet: &SheetRef, theme: &ThemeFill) -> Option<Vec<(f64, Rgba)>> {
        let rows = self.res.effective_rows_within(sheet, &SectionKey::new(GRADIENT, None), MAX_STOP_ROWS)?.ok()?;
        if !self.steps(rows.len()) {
            return None;
        }
        let mut stops = Vec::new();
        for row in rows.iter().take(MAX_STOPS) {
            let themed = if let RowKey::Ix(ix) = row.key { theme.stops.get(usize::try_from(ix).ok()?).copied() } else { None };
            let [colour, transparency, place] = STOP.map(|cell| stop_cell(&row.key, cell));
            let colour = if self.follows(sheet, &colour) {
                themed.map(|(_, c)| Rgb { r: c.r, g: c.g, b: c.b })
            } else {
                let read = self.seen(sheet, &colour);
                self.colour_of_cell(sheet, &read, PAPER)
            };
            let Some(colour) = colour else { continue };
            let see_through = if self.follows(sheet, &transparency) {
                themed.map(|(_, c)| c.transparency())
            } else {
                number_of(&self.seen(sheet, &transparency).view)
            };
            let place = if self.follows(sheet, &place) { themed.map(|(place, _)| place) } else { number_of(&self.seen(sheet, &place).view) };
            stops.push((place.unwrap_or(0.0).clamp(0.0, 1.0), rgba(colour, see_through.unwrap_or(0.0))));
        }
        Some(stops)
    }

    // ---- the sections and the text block ----------------------------------------------------------------------------------------------------

    /// Whether the shape has `Geometry` sections and none of them paints the fill, whatever the cells of the fill say. A group's words lie on its members, whose fills its own cells speak for.
    fn paints_no_fill(&mut self, sheet: &SheetRef) -> bool {
        let SheetRef::Shape(at) = sheet else { return false };
        if !self.steps(1) || self.res.shape(at).is_some_and(|shape| shape.kind == ShapeType::Group || !shape.children.is_empty()) {
            return false;
        }
        let Some(Ok(sections)) = self.res.effective_sections_within(sheet, GEOMETRY, MAX_SECTIONS) else { return false };
        let unfilled = |ev: &mut Self, section: &SectionKey| {
            UNFILLED.iter().any(|cell| ev.number_placed(sheet, &CellAddr::in_section(GEOMETRY, section.ix, cell)).is_some_and(|flag| flag != 0.0))
        };
        !sections.is_empty() && sections.iter().all(|section| unfilled(self, section))
    }

    /// Whether the words of a shape along a line stand on its `body`: the box round it is no smaller than the letters, and the text block does not lie beside it. The shape's own box does not tell, for
    /// most have no height.
    fn stands_on(&mut self, sheet: &SheetRef, body: [(f64, f64); 2]) -> bool {
        let letters = self.number_placed(sheet, &letters()).unwrap_or(0.0);
        let axes = [["Width", "TxtWidth", "TxtPinX", "TxtLocPinX"], ["Height", "TxtHeight", "TxtPinY", "TxtLocPinY"]];
        body.into_iter().zip(axes).all(|((low, high), [whole, size, pin, place])| {
            let mut length = |cell: &str| self.number_placed(sheet, &direct(cell));
            // With no cell of a text block the box is the block.
            let whole = length(whole).unwrap_or(0.0);
            let size = length(size).unwrap_or(whole);
            let from = length(pin).unwrap_or(whole / 2.0) - length(place).unwrap_or(size / 2.0);
            high - low >= letters && from + size > low + ON_THE_EDGE && from < high - ON_THE_EDGE
        })
    }

    /// The box round the bodies of a shape along a line, from the lowest to the highest place on each axis: the paths that paint the fill and come back to where they began. `None` for a line, which
    /// paints next to nothing under its words where it is filled all the same.
    fn body_of(&mut self, sheet: &SheetRef) -> Option<[(f64, f64); 2]> {
        let sections = self.res.effective_sections_within(sheet, GEOMETRY, MAX_SECTIONS)?.ok()?;
        let mut body: Option<[(f64, f64); 2]> = None;
        for section in &sections {
            let is_set = |ev: &mut Self, cell: &str| {
                ev.number_placed(sheet, &CellAddr::in_section(GEOMETRY, section.ix, cell)).is_some_and(|flag| flag != 0.0)
            };
            if UNFILLED.iter().any(|cell| is_set(self, cell)) {
                continue;
            }
            for (x, y) in self.closed_path(sheet, section).unwrap_or_default() {
                let [across, up] = body.unwrap_or([(x, x), (y, y)]);
                body = Some([(across.0.min(x), across.1.max(x)), (up.0.min(y), up.1.max(y))]);
            }
        }
        body
    }

    /// The places that the rows of a section name, in the shape's frame, where its path comes back to where it began: the four ends of an ellipse, and else where each row ends.
    fn closed_path(&mut self, sheet: &SheetRef, section: &SectionKey) -> Option<Vec<(f64, f64)>> {
        let rows = self.res.effective_rows_within(sheet, section, MAX_ROWS)?.ok()?;
        if !self.steps(rows.len()) {
            return None;
        }
        let mut places = Vec::with_capacity(rows.len());
        for row in &rows {
            let mut read = |cell: &str| self.number_placed(sheet, &CellAddr::in_row(GEOMETRY, section.ix, row.key.clone(), cell));
            let (x, y) = (read("X")?, read("Y")?);
            let kind = row.row_type.as_deref().unwrap_or_default();
            if kind == "Ellipse" {
                let (right, top) = (read("A")?, read("D")?);
                return Some(vec![(right, y), (2.0 * x - right, y), (x, top), (x, 2.0 * y - top)]);
            }
            let shares = kind.starts_with("Rel");
            let mut whole = |cell: &str| if shares { self.number_placed(sheet, &direct(cell)) } else { Some(1.0) };
            places.push((x * whole("Width")?, y * whole("Height")?));
        }
        let (first, last) = (places.first()?, places.last()?);
        let closed = places.len() > 2 && (first.0 - last.0).abs() < CLOSED && (first.1 - last.1).abs() < CLOSED;
        closed.then_some(places)
    }

    /// Whether the shape is narrower or lower than its letters are tall, so that they reach past its fill on both sides.
    fn is_smaller_than_its_letters(&mut self, sheet: &SheetRef) -> bool {
        let Some(size) = self.number_placed(sheet, &letters()) else { return false };
        ["Width", "Height"].iter().any(|cell| self.number_placed(sheet, &direct(cell)).is_some_and(|length| length < size))
    }

    /// Whether the text block of `sheet` lies wholly beside the shape's box: to the left or right of it, above it or below it. A shape with no cell of a text block has the box itself for one.
    fn block_lies_beside(&mut self, sheet: &SheetRef) -> bool {
        self.lies_beside_along(sheet, ["TxtPinX", "TxtLocPinX", "TxtWidth", "Width"])
            || self.lies_beside_along(sheet, ["TxtPinY", "TxtLocPinY", "TxtHeight", "Height"])
    }

    /// [`Evaluator::block_lies_beside`] along one axis, by the cells of the block's pin, of the pin's place in the block, of the block's size and of the box's. The block of most shapes is pinned by its
    /// middle to the middle of the box, whatever the sizes: that is told by the formulas alone.
    fn lies_beside_along(&mut self, sheet: &SheetRef, [pin, place, size, whole]: [&str; 4]) -> bool {
        let by_its_middle = self.is_half_of(sheet, place, size);
        if by_its_middle && self.is_half_of(sheet, pin, whole) {
            return false;
        }
        // A length that a shape has none of is not a number, which answers no to each.
        let mut length = |cell: &str| self.number_placed(sheet, &direct(cell)).unwrap_or(f64::NAN);
        let [pin, size, whole] = [pin, size, whole].map(&mut length);
        let from = pin - if by_its_middle { size / 2.0 } else { length(place) };
        from + size <= ON_THE_EDGE || from >= whole - ON_THE_EDGE
    }

    /// Whether the formula of the cell is half of the cell `of`, as it is where nothing holds a formula for it.
    fn is_half_of(&mut self, sheet: &SheetRef, cell: &str, of: &str) -> bool {
        if !self.steps(1) {
            return false;
        }
        let Some(found) = self.res.resolve(sheet, &direct(cell)) else { return false };
        match found.formula.cell.map(|held| &held.formula) {
            Some(FormulaSlot::Local(formula)) => formula.source.trim().strip_prefix(of).is_some_and(|rest| rest == "*0.5"),
            Some(_) => false,
            None => found.value.cell.is_none(),
        }
    }

    /// The number of a cell of the box, of the text block, of a section or of the letters. A picture takes the one that was saved, wherever it was found, unless the cell is worked out on its shape
    /// ([`Evaluator::needs_working_out`]). A recalculation works such a cell out once, for the words as for every cell that reads it.
    fn number_placed(&mut self, sheet: &SheetRef, addr: &CellAddr) -> Option<f64> {
        if !self.reads_as_drawn() {
            self.prewarm(sheet, addr);
            return number_of(&self.read_cell(sheet, addr).view);
        }
        if !self.steps(1) {
            return None;
        }
        let found = self.res.resolve(sheet, addr)?;
        let saved = found.value.cell.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).filter(|n| n.is_finite());
        if saved.is_some() && !self.needs_working_out(&CellAddress::new(sheet.clone(), addr.clone()), &found) {
            return saved;
        }
        number_of(&self.seen(sheet, addr).view)
    }

    // ---- a cell as it is seen ----------------------------------------------------------------------------------------------

    /// Whether the evaluation reads the cells as a picture does, as they were saved, and not worked out as a recalculation does.
    fn reads_as_drawn(&self) -> bool {
        self.ctx.held_reads || self.ctx.opts.operands == OperandMode::Cached
    }

    /// Whether the cell shows what the theme gives and nothing of the shape's own: its formula is the theme's call alone, and a picture finds no other value saved beside it.
    fn follows(&mut self, sheet: &SheetRef, addr: &CellAddr) -> bool {
        if !self.steps(1) {
            return false;
        }
        let Some(found) = self.res.resolve(sheet, addr) else { return false };
        names_no_property(&found) && (!self.reads_as_drawn() || found.reads_theme() || found.needs_working_out())
    }

    fn number_seen(&mut self, sheet: &SheetRef, cell: &str) -> Option<f64> {
        number_of(&self.seen(sheet, &direct(cell)).view)
    }

    /// The colour that the cell `cell` of the fill shows, `missing` where it is found nowhere.
    fn colour_seen(&mut self, sheet: &SheetRef, cell: &str, missing: Rgb) -> Option<Rgb> {
        let read = self.seen(sheet, &direct(cell));
        self.colour_of_cell(sheet, &read, missing)
    }

    fn colour_of_cell(&mut self, sheet: &SheetRef, read: &CellEval, missing: Rgb) -> Option<Rgb> {
        if read.found { self.read_color(&read.view, &Env::new(sheet.clone(), None)).ok().flatten() } else { Some(missing) }
    }

    /// The cell as the evaluation reads it, **with the words of every shape as the lists give them**: a fill may take the colour of the words, and the words then ask for the fill. That is no cycle, so
    /// the cell is worked out beside the evaluation, and neither remembers what the other works out.
    fn seen(&mut self, sheet: &SheetRef, addr: &CellAddr) -> Arc<CellEval> {
        let as_drawn = self.reads_as_drawn();
        self.read_beside(sheet, addr, as_drawn)
    }

    /// Whether the fill of `sheet` takes the colour of words, as its formulas say it, whatever a file saved beside them. Another colour of the lists would then give another fill.
    pub(super) fn fill_asks_for_words(&mut self, sheet: &SheetRef) -> bool {
        ["FillForegnd", "FillBkgnd"].iter().any(|name| {
            let addr = direct(name);
            let Some(found) = self.res.resolve(sheet, &addr) else { return false };
            let has_a_formula = found.formula.cell.is_some_and(|cell| matches!(cell.formula, FormulaSlot::Local(_)));
            if !has_a_formula || names_no_property(&found) {
                return false;
            }
            self.ctx.words_asked = false;
            self.read_beside(sheet, &addr, false);
            self.ctx.words_asked
        })
    }

    /// The cell worked out beside the evaluation ([`Evaluator::seen`]): from the cells as they were saved when `as_drawn`, and else from their formulas.
    fn read_beside(&mut self, sheet: &SheetRef, addr: &CellAddr, as_drawn: bool) -> Arc<CellEval> {
        let ctx: &mut EvalCtx = &mut self.ctx;
        let operands = std::mem::replace(&mut ctx.opts.operands, OperandMode::Live);
        let held_reads = std::mem::replace(&mut ctx.held_reads, as_drawn);
        let plain_words = std::mem::replace(&mut ctx.plain_words, true);
        let memo = std::mem::take(&mut ctx.memo);
        let in_progress = std::mem::take(&mut ctx.in_progress);
        if !as_drawn || self.read_as_worked(sheet, addr) {
            self.prewarm(sheet, addr);
        }
        let read = self.read_cell(sheet, addr);
        let ctx: &mut EvalCtx = &mut self.ctx;
        ctx.in_progress = in_progress;
        let beside = std::mem::replace(&mut ctx.memo, memo);
        ctx.plain_words = plain_words;
        ctx.held_reads = held_reads;
        ctx.opts.operands = operands;
        ctx.release_bytes(beside.values().map(|cell| memo_cost(cell)).sum());
        read
    }
}

/// Whether the lists that `sel` answers from are DiaCraft's own.
pub(super) fn ours(sel: &Sel<'_>) -> bool {
    is_ours(sel.lists, sel.connector)
}

fn is_ours(lists: &Theme, connector: bool) -> bool {
    let id = if connector { &lists.connector_scheme_id } else { &lists.effect_scheme_id };
    id.as_ref().is_some_and(diacraft_doc::SchemeId::is_ours)
}

/// Whether the drawing holds a theme of DiaCraft's own.
pub(super) fn has_ours(doc: &Document) -> bool {
    doc.themes.iter().any(|theme| is_ours(theme, false) || is_ours(theme, true))
}

/// Whether the cell holds the colour of a run of words.
pub(crate) fn is_words(addr: &CellAddr) -> bool {
    addr.cell.as_str() == "Color" && addr.section.as_ref().is_some_and(|section| section.name.as_str() == "Character")
}

/// Whether the formula of the cell `addr` asks for the colour of words in a drawing with a theme of DiaCraft's: it then reads the cells of [`ground_cells`], which it does not name.
pub(crate) fn goes_by_the_ground(doc: &Document, addr: &CellAddr, formula: &Formula) -> bool {
    has_ours(doc) && formula.calls("THEMEVAL") && (is_words(addr) || formula.source.to_ascii_lowercase().contains("textcolor"))
}

/// The cells of `sheet` that the colour of its words goes by, and the section whose every cell does.
pub(crate) fn ground_cells(res: &Resolver<'_>, sheet: &SheetRef) -> (Vec<CellAddr>, SectionKey) {
    let mut cells: Vec<CellAddr> = GROUND.iter().map(|cell| direct(cell)).collect();
    cells.push(letters());
    for section in res.effective_sections_within(sheet, GEOMETRY, MAX_SECTIONS).and_then(Result::ok).unwrap_or_default() {
        cells.extend(UNFILLED.map(|cell| CellAddr::in_section(GEOMETRY, section.ix, cell)));
    }
    (cells, SectionKey::new(GRADIENT, None))
}

fn direct(cell: &str) -> CellAddr {
    CellAddr::direct(cell)
}

/// The size of the letters of the first run.
fn letters() -> CellAddr {
    CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")
}

fn stop_cell(row: &RowKey, cell: &str) -> CellAddr {
    CellAddr::in_row(GRADIENT, None, row.clone(), cell)
}

fn number_of(value: &Value) -> Option<f64> {
    match value {
        Value::Bool(on) => Some(if *on { 1.0 } else { 0.0 }),
        value => value.quantity().map(|q| q.stored).filter(|n| n.is_finite()),
    }
}

fn colour_of(value: Value) -> Option<Rgb> {
    if let Value::Color(colour) = value { Some(colour) } else { None }
}

/// A colour with a transparency from 0 to 1.
fn rgba(colour: Rgb, transparency: f64) -> Rgba {
    Rgba::rgb(colour.r, colour.g, colour.b).with_alpha(Rgba::from_f64(0.0, 0.0, 0.0, 1.0 - transparency).a)
}

/// The colour one sees where `colour` lies on the paper.
fn on_the_paper(colour: Rgba) -> Rgb {
    let seen = Rgba::WHITE.lerp(colour.with_alpha(255), f64::from(colour.a) / 255.0);
    Rgb { r: seen.r, g: seen.g, b: seen.b }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/calc/src/theme/readable/tests.rs"]
mod tests;
