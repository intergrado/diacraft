//! The box of all a shape paints, as LibreOffice takes it for the route of a connector.

use diacraft_doc::{CellAddr, MAX_SHAPE_DEPTH, Shape, ShapeRef, ShapeType, SheetRef, Source, Text, TextPart};
use kurbo::{Point, Rect, Shape as _, Vec2};

use super::super::flatten::Flat;
use crate::draw::{Reader, has_a_line, text_block_in_frame};
use crate::formatting::{LookReader, shadow_of, shadow_offset};
use crate::snap::geometry::{Budget, MAX_BOX_MEMBERS, Purpose, outline_for};

/// What a line of no width takes on every side: 0.001 cm.
const HAIRLINE: f64 = 0.001 / 2.54;

/// How far a text block may be past the outline and still be in it, in paper inches: rounding.
const IN_LINE: f64 = 1.0e-4;

/// The cells that say a shape has a bevel or is turned in space.
const EXTRUDED: [&str; 3] = ["BevelTopType", "BevelBottomType", "RotationType"];

/// Works out the painted boxes of the shapes of one page.
pub(super) struct Painter<'r, 'd, 'c> {
    pub(super) reader: &'r Reader<'d>,
    pub(super) look: &'r LookReader<'d, 'c>,
    /// `None` when no shape asked for has words.
    pub(super) overflow: Option<&'r Overflow<'r>>,
    pub(super) flat: &'r Flat,
    pub(super) page: u32,
    /// The lengths of the drawing to an inch of the paper.
    pub(super) per_inch: f64,
    /// Whether the default style of the file says how wide a line is.
    pub(super) says_width: bool,
    pub(super) budget: Budget,
    /// How many characters may still be laid out.
    pub(super) chars_left: usize,
}

/// Whether the words of a shape are more than its text block holds, at so many lengths of the drawing to an inch of the paper; `None` when it shows none.
pub(super) type Overflow<'r> = dyn Fn(&ShapeRef, f64) -> Option<bool> + 'r;

impl Painter<'_, '_, '_> {
    /// The box of all the shape at `at` and its members paint, in paper inches, y up. `None` when it is not known: a text that sticks out, an arrowhead, a figure in space, a line whose width no
    /// style says, a shadow of another size than its shape, a shape that paints nothing, and one too long to work out.
    pub(super) fn painted(&mut self, at: &ShapeRef) -> Option<Rect> {
        let mut stack = vec![at.clone()];
        let mut whole: Option<Rect> = None;
        let mut seen = 0_usize;
        while let Some(at) = stack.pop() {
            seen = seen.saturating_add(1);
            let shape = self.reader.doc().shape(&at)?;
            if seen > MAX_BOX_MEMBERS || at.path.len() > MAX_SHAPE_DEPTH {
                return None;
            }
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            for place in 0..shape.children.len() {
                stack.push(at.child(u32::try_from(place).ok()?));
            }
            if let Some(own) = self.of_one(&at, shape)? {
                whole = Some(whole.map_or(own, |whole| whole.union(own)));
            }
        }
        whole.filter(|whole| whole.is_finite())
    }

    /// What the shape itself paints, its members apart: `Some(None)` for nothing.
    fn of_one(&mut self, at: &ShapeRef, shape: &Shape) -> Option<Option<Rect>> {
        let sheet = SheetRef::Shape(at.clone());
        let is_extruded = EXTRUDED.iter().any(|cell| self.reader.number(&sheet, cell) != 0.0);
        if is_extruded || self.flat.shown_effects.of((self.page, shape.id)).0.is_some() {
            return None;
        }
        let outline = self.outline(at, shape)?;
        if !self.keeps_its_text(at, shape, outline)? {
            return None;
        }
        let Some(outline) = outline else { return Some(None) };
        let line = self.line(&sheet, shape)?;
        let drawn = outline.inflate(line.unwrap_or(0.0), line.unwrap_or(0.0));
        let shadow = shadow_of(self.look, &sheet, self.page).filter(|shadow| shadow.kind != 3);
        let Some(shadow) = shadow else { return Some(Some(drawn)) };
        let is_painted = line.is_some() || self.reader.number(&sheet, "FillPattern") != 0.0;
        if !is_painted || shape.has_members() || (shadow.size - 100.0).abs() > 1.0e-6 {
            return None;
        }
        let blur = shadow.blur / 72.0;
        let offset = Vec2::from(shadow_offset(shadow.distance, shadow.angle));
        Some(Some(drawn.union((outline + offset).inflate(blur, blur))))
    }

    /// The box round what the shape draws, with no line. `Some(None)` when it draws nothing.
    fn outline(&mut self, at: &ShapeRef, shape: &Shape) -> Option<Option<Rect>> {
        let round =
            |points: &[Point]| points.iter().skip(1).fold(points.first().map(|p| Rect::from_points(*p, *p)), |r, p| r.map(|r| r.union_pt(*p)));
        if shape.kind == ShapeType::Foreign {
            let corners = self.reader.corners(at).map(|p| Point::new(p.0 / self.per_inch, p.1 / self.per_inch));
            return Some(round(&corners));
        }
        let outline = outline_for(self.reader, at, self.per_inch, &mut self.budget, Purpose::Box);
        let boxes = outline.paths.iter().map(|path| path.bounding_box());
        (outline.too_big == 0).then(|| boxes.reduce(|a, b| a.union(b)))
    }

    /// Half the width of the line round the shape, in inches. `Some(None)` for no line.
    fn line(&self, sheet: &SheetRef, shape: &Shape) -> Option<Option<f64>> {
        let number = |cell: &str| self.reader.number(sheet, cell);
        if number("LinePattern").round() == 0.0 {
            return Some(None);
        }
        if shape.kind == ShapeType::Foreign || number("BeginArrow") != 0.0 || number("EndArrow") != 0.0 {
            return None;
        }
        if !has_a_line(self.reader, sheet) {
            return Some(None);
        }
        let found = self.reader.resolver().resolve_or_root(sheet, &CellAddr::direct("LineWeight"))?.value;
        let width = found.cell?.value.as_ref()?.number().filter(|width| width.is_finite() && *width >= 0.0)?;
        if matches!(found.source, Source::Style { id: 0, .. }) && !self.says_width {
            return None;
        }
        Some(Some((width / 2.0).max(HAIRLINE)))
    }

    /// Whether the words of the shape stand in `outline`, the box of what it draws; `None` when that is not known.
    fn keeps_its_text(&mut self, at: &ShapeRef, shape: &Shape, outline: Option<Rect>) -> Option<bool> {
        if !holds_words(shape) || self.flat.hidden_text.contains(&(self.page, shape.id)) {
            return Some(true);
        }
        let chars = shape.text.as_ref().map_or(0, |text| length(text));
        self.chars_left = self.chars_left.checked_sub(chars)?;
        let Some(overflows) = self.overflow?(at, self.per_inch) else { return Some(true) };
        let Some(outline) = outline.filter(|_| !overflows) else { return Some(false) };
        let room = outline.inflate(IN_LINE, IN_LINE);
        let sheet = SheetRef::Shape(at.clone());
        let (reader, pose) = (self.reader, self.reader.pose(&sheet));
        let block = text_block_in_frame(reader.resolver(), reader.worked(), &sheet, &pose, reader.group_flips(at));
        Some(block.iter().all(|corner| {
            let (x, y) = reader.to_page(at, *corner);
            let (x, y) = (x / self.per_inch, y / self.per_inch);
            room.x0 <= x && x <= room.x1 && room.y0 <= y && y <= room.y1
        }))
    }
}

/// Whether the shape has words of its own or may show those of its master.
pub(super) fn holds_words(shape: &Shape) -> bool {
    shape.text.is_some() || shape.master.is_some() || shape.master_shape.is_some()
}

/// The length of the words of `text`, in bytes.
fn length(text: &Text) -> usize {
    text.parts.iter().fold(0_usize, |sum, part| match part {
        TextPart::Chars(chars) => sum.saturating_add(chars.len()),
        TextPart::Fld { text, .. } => sum.saturating_add(text.len()),
        _ => sum,
    })
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/route_ends/painted/tests.rs"]
mod tests;
