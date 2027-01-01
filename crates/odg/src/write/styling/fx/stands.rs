//! How a shape stands on its page, for the gradient of its fill: LibreOffice lays a gradient out in the upright box round the shape, in the directions of the page,
//! and turns and flips none with its shape. So a gradient that turns with its shape is written turned, and one that does
//! not is laid out in that box.

use diacraft_doc::Sheet;

use super::{Fill, GradientKey, Laid, box_layout};
use crate::write::elements::own::PageTurn;
use crate::write::styling::shown_looks::OutlineBoxes;

/// The origins of the radial layouts and of the rectangular ones, each as its place in halves from the centre of the box, x to the right and y up.
const RADIAL: [(u8, (i8, i8)); 7] = [(1, (1, -1)), (2, (-1, -1)), (3, (0, 0)), (4, (0, 1)), (5, (0, -1)), (6, (1, 1)), (7, (-1, 1))];
const RECTANGULAR: [(u8, (i8, i8)); 5] = [(8, (1, -1)), (9, (-1, -1)), (10, (0, 0)), (11, (1, 1)), (12, (-1, 1))];

/// How a shape stands on its page, and whether its gradient turns and flips with it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Stands {
    pub turn: PageTurn,
    pub turns: bool,
    /// The filled outline is the frame itself, so that its boxes are known without being told.
    pub rectangle: bool,
    /// The boxes of the filled outline, where the caller has them.
    pub outline: Option<OutlineBoxes>,
}

impl Stands {
    /// Neither turned nor flipped.
    pub(crate) const UPRIGHT: Stands = Stands { turn: PageTurn::NONE, turns: true, rectangle: false, outline: None };

    /// The shape of `sheet` whose turn and flips on the page are `turn` (none where a cell gives no number). `held` gives a cell that the sheet holds none of.
    pub(crate) fn of(turn: Option<PageTurn>, sheet: &Sheet, mut held: impl FnMut(&str) -> Option<f64>) -> Stands {
        let mut number = |name: &str| sheet.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).or_else(|| held(name));
        // (The gradient of a fill pattern turns with its shape whatever the cell says, which is of the gradient that the switch turns on.)
        let turns = number("FillGradientEnabled").is_none_or(|on| on == 0.0) || number("RotateGradientWithShape").is_none_or(|turns| turns != 0.0);
        Stands { turn: turn.unwrap_or(PageTurn::NONE), turns, rectangle: is_the_frame(sheet), outline: None }
    }

    /// The same, with the boxes of the filled outline where they are told.
    pub(crate) fn with_outline(self, outline: Option<OutlineBoxes>) -> Stands {
        Stands { outline, ..self }
    }

    /// Where a linear gradient of `FillGradientAngle` `angle` is written for the shape of the frame `(w, h)`. Between the quarter turns, a gradient that turns with its shape is laid out by the
    /// boxes of the filled outline; without them a plain rectangle takes its frame's, and any other shape keeps its stops where they are.
    pub(crate) fn lay(self, angle: f64, frame: (f64, f64)) -> Laid {
        let (w, h) = self.box_of(frame);
        let (bands, squeeze) = box_layout(angle, w, h);
        let of_the_shape = Laid { bands, squeeze, longer: 1.0, shift: 0.0 };
        if !self.turns || is_quarter(self.turn.angle) {
            return Laid { longer: self.stretch(bands, (w, h)), ..of_the_shape };
        }
        let of_the_frame = || self.rectangle.then(|| OutlineBoxes { own: frame, upright: self.upright_box(frame), shift: (0.0, 0.0) });
        self.outline.or_else(of_the_frame).and_then(|boxes| self.by_the_boxes(angle, boxes)).unwrap_or(of_the_shape)
    }

    /// [`Stands::lay`] by the two boxes of the outline; `None` for boxes that have no length along the gradient.
    fn by_the_boxes(self, angle: f64, boxes: OutlineBoxes) -> Option<Laid> {
        let (bands, squeeze) = box_layout(angle, boxes.own.0, boxes.own.1);
        let (x, y) = self.on_the_page(bands);
        let length = boxes.upright.0 * x.abs() + boxes.upright.1 * y.abs();
        let longer = length / (boxes.own.0 * bands.cos().abs() + boxes.own.1 * bands.sin().abs());
        let shift = (boxes.shift.0 * x + boxes.shift.1 * y) / length;
        (longer.is_finite() && longer > 0.0 && shift.is_finite()).then_some(Laid { bands, squeeze, longer, shift })
    }

    /// The direction of a gradient whose bands run at `bands` radians in the shape's own frame, as it points on the page: y up, mirrored by the flips and turned.
    fn on_the_page(self, bands: f64) -> (f64, f64) {
        let (bands_sin, bands_cos) = bands.sin_cos();
        let (x, y) = (self.turn.flips.0 * bands_cos, -self.turn.flips.1 * bands_sin);
        let (sin, cos) = self.turn.angle.sin_cos();
        (x * cos - y * sin, x * sin + y * cos)
    }

    /// The width and the height of the box that a gradient is laid out in: the shape's frame `(w, h)` for one that turns with the shape, else the upright box round the turned shape.
    pub(crate) fn box_of(self, frame: (f64, f64)) -> (f64, f64) {
        if self.turns { frame } else { self.upright_box(frame) }
    }

    /// The upright box round the turned frame `(w, h)`.
    fn upright_box(self, (w, h): (f64, f64)) -> (f64, f64) {
        let (sin, cos) = self.turn.angle.sin_cos();
        (w * cos.abs() + h * sin.abs(), w * sin.abs() + h * cos.abs())
    }

    /// How much longer than the shape's own a linear gradient that turns with it is in the upright box round the turned frame `(w, h)`, whose bands run at `bands` radians in the
    /// shape's own frame (clockwise from the right): the places of its stops move toward the middle by that. 1 at a quarter turn, and for a gradient that does not turn.
    pub(crate) fn stretch(self, bands: f64, frame: (f64, f64)) -> f64 {
        if !self.turns {
            return 1.0;
        }
        let (bands_sin, bands_cos) = bands.sin_cos();
        let (page_x, page_y) = self.on_the_page(bands);
        let (width, height) = self.upright_box(frame);
        let longer = (width * page_x.abs() + height * page_y.abs()) / (frame.0 * bands_cos.abs() + frame.1 * bands_sin.abs());
        if longer.is_finite() && longer > 1.0 { longer } else { 1.0 }
    }

    /// `fill` as it is written for the shape: a gradient that turns with it has its angle, or its origin, mirrored and turned as the shape is.
    pub(crate) fn fill(self, fill: Fill) -> Fill {
        match fill {
            Fill::Gradient(key) if self.turns => Fill::Gradient(self.turned(key)),
            other => other,
        }
    }

    fn turned(self, mut key: GradientKey) -> GradientKey {
        if key.dir == 0 {
            key.angle = turned_angle(key.angle, self.turn);
        } else {
            key.dir = turned_origin(key.dir, self.turn);
        }
        key
    }
}

/// `draw:angle`, in tenths of a degree counterclockwise from a start at the top, mirrored by the flips of `turn` and turned by its angle.
#[expect(clippy::cast_possible_truncation, reason = "a finite angle in tenths, brought into 0 to 3599")]
fn turned_angle(tenths: u16, turn: PageTurn) -> u16 {
    let angle = i64::from(tenths);
    let mirrored = match (turn.flips.0 < 0.0, turn.flips.1 < 0.0) {
        (false, false) => angle,
        (true, false) => -angle,
        (false, true) => 1800 - angle,
        (true, true) => angle + 1800,
    };
    (mirrored + (turn.angle.to_degrees() * 10.0).round() as i64).rem_euclid(3600) as u16
}

/// The layout from the origin that `dir`'s goes to, mirrored by the flips of `turn` and turned by its angle at a quarter turn: `dir` itself between the quarter turns for
/// the turn, and where DiaCraft has no layout from there (the middle of a left or right side).
#[expect(clippy::cast_possible_truncation, reason = "a finite number of quarter turns")]
fn turned_origin(dir: u8, turn: PageTurn) -> u8 {
    let family = if dir <= 7 { &RADIAL[..] } else { &RECTANGULAR[..] };
    let Some(&(_, (x, y))) = family.iter().find(|(layout, _)| *layout == dir) else { return dir };
    let (mut x, mut y) = (if turn.flips.0 < 0.0 { -x } else { x }, if turn.flips.1 < 0.0 { -y } else { y });
    let quarters = turn.angle / std::f64::consts::FRAC_PI_2;
    if is_quarter(turn.angle) {
        for _ in 0..(quarters.round() as i64).rem_euclid(4) {
            (x, y) = (-y, x);
        }
    }
    family.iter().find(|(_, at)| *at == (x, y)).map_or(dir, |(layout, _)| *layout)
}

/// Whether `angle`, in radians, is a number of quarter turns.
fn is_quarter(angle: f64) -> bool {
    let quarters = angle / std::f64::consts::FRAC_PI_2;
    (quarters - quarters.round()).abs() < 1e-6
}

/// Whether the outline of `sheet` is its frame itself: one section of four straight sides from corner to corner.
fn is_the_frame(sheet: &Sheet) -> bool {
    let size = |name: &str| sheet.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
    let (Some(w), Some(h)) = (size("Width"), size("Height")) else { return false };
    let mut sections = sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry" && !section.del);
    let (Some(section), None) = (sections.next(), sections.next()) else { return false };
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * w.abs().max(h.abs()).max(1.0);
    let mut corners = Vec::new();
    for row in section.rows.iter().filter(|row| !row.del) {
        let number = |name: &str| row.cells.get(name).and_then(|cell| cell.value.as_ref()?.number());
        let (Some(x), Some(y)) = (number("X"), number("Y")) else { return false };
        let relative = match (row.row_type.as_deref(), corners.is_empty()) {
            (Some("MoveTo"), true) | (Some("LineTo"), false) => (1.0, 1.0),
            (Some("RelMoveTo"), true) | (Some("RelLineTo"), false) => (w, h),
            _ => return false,
        };
        corners.push((x * relative.0, y * relative.1));
    }
    // Back at the start after four sides, each level or upright, through four different corners of the frame.
    corners.len() == 5
        && corners.iter().all(|&(x, y)| (near(x, 0.0) || near(x, w)) && (near(y, 0.0) || near(y, h)))
        && corners.windows(2).all(|side| near(side[0].0, side[1].0) != near(side[0].1, side[1].1))
        && corners.first().zip(corners.last()).is_some_and(|(a, b)| near(a.0, b.0) && near(a.1, b.1))
        && corners.iter().take(4).enumerate().all(|(at, a)| corners.iter().take(at).all(|b| !(near(a.0, b.0) && near(a.1, b.1))))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/styling/fx/stands/tests.rs"]
mod tests;
