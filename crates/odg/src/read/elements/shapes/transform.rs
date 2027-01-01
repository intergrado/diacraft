//! Reading a `draw:transform`: its map, and the frame it gives a shape.

use super::Affine;
use crate::read::elements::geometry;
use crate::read::values::units::{self, LenUnit};

/// The most terms one `draw:transform` holds that are read; real ones hold two.
const MOST_TERMS: usize = 64;

/// A `draw:transform` read: the map with no `skewX` or `skewY`, the map with them, the unit of its `translate` (for `PinX`'s unit), and whether it has a skew.
pub(super) struct Transform {
    pub(super) map: Affine,
    pub(super) full: Affine,
    pub(super) translate_unit: Option<LenUnit>,
    pub(super) sheared: bool,
}

/// A shape's frame on the page as R6 reads it.
pub(super) struct Frame {
    pub(super) width: f64,
    pub(super) height: f64,
    /// The image of the frame's centre, page coordinates (y down).
    pub(super) pin: (f64, f64),
    pub(super) angle: f64,
    pub(super) flip_y: bool,
}

/// The frame of a 2-D shape as its attributes give it (what the model writer compares the pose of a shape with, to tell the frame the shape was read with from
/// one an edit changed): the size, the image of the frame's centre on the page (inches, y down), the turn, and whether the map flips the frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FrameRead {
    pub size: (f64, f64),
    pub centre: (f64, f64),
    pub angle: f64,
    pub flipped: bool,
    pub sheared: bool,
    /// The shear that the outline of a path, a polygon or a polyline took into its rows; `None` for one that took none, and for every other element.
    pub outline_shear: Option<geometry::Shear>,
}

/// Whether the reader reads `text` as a `draw:transform`: the question the save asks of what it wrote (the check of the bytes made).
pub(crate) fn transform_reads(text: &str) -> bool {
    read_transform(text, &mut 0).is_some()
}

/// `parse_transform` without the reader's counts: it adds the terms it looked at, the one past the most included, to `terms`.
pub(super) fn read_transform(text: &str, terms: &mut usize) -> Option<Transform> {
    let mut map = Affine::IDENTITY;
    let mut full = Affine::IDENTITY;
    let mut translate_unit = None;
    let mut sheared = false;
    let mut rest = text;
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_ascii_whitespace() || c == ',');
        if rest.is_empty() {
            break;
        }
        *terms += 1;
        if *terms > MOST_TERMS {
            return None;
        }
        let name_end = rest.find(|c: char| !c.is_ascii_alphabetic())?;
        let (name, after) = rest.split_at(name_end);
        let after = after.trim_start().strip_prefix('(')?;
        let close = after.find(')')?;
        let (inside, tail) = after.split_at(close);
        rest = tail.get(1..)?;
        let args: Vec<&str> = inside.split(|c: char| c.is_ascii_whitespace() || c == ',').filter(|s| !s.is_empty()).collect();
        let num = |at: usize| args.get(at).and_then(|a| units::number_any(a));
        // A coordinate of a translation: a length, or a plain number in hundredths of a millimetre, as LibreOffice reads one (`units::translation`).
        let len = |at: usize| args.get(at).and_then(|a| units::translation(a));
        // A skew, which the frame's map leaves out (the outline of a path takes it: `sheared_frame_of`).
        let mut lean = None;
        let term = match (name, args.len()) {
            ("rotate", 1) => {
                let a = num(0)?;
                let (s, c) = a.sin_cos();
                Affine { a: c, b: -s, c: s, d: c, e: 0.0, f: 0.0 }
            }
            ("translate", 1 | 2) => {
                let (tx, unit) = len(0)?;
                let ty = if args.len() == 2 { len(1)?.0 } else { 0.0 };
                translate_unit = unit.or(translate_unit);
                Affine { e: tx, f: ty, ..Affine::IDENTITY }
            }
            ("scale", 1 | 2) => {
                let sx = num(0)?;
                let sy = if args.len() == 2 { num(1)? } else { sx };
                Affine { a: sx, d: sy, ..Affine::IDENTITY }
            }
            ("skewX" | "skewY", 1) => {
                // LibreOffice's direction (measured), the opposite of SVG's, as `rotate`'s is: `skewX` moves the bottom edge left.
                let by = -num(0)?.tan();
                sheared = true;
                lean = Some(if name == "skewX" { Affine { c: by, ..Affine::IDENTITY } } else { Affine { b: by, ..Affine::IDENTITY } });
                Affine::IDENTITY
            }
            ("matrix", 6) => {
                let ((e, unit), (f, _)) = (len(4)?, len(5)?);
                translate_unit = unit.or(translate_unit);
                Affine { a: num(0)?, b: num(1)?, c: num(2)?, d: num(3)?, e, f }
            }
            _ => return None,
        };
        map = map.then(&term);
        full = full.then(lean.as_ref().unwrap_or(&term));
    }
    let finite = |m: &Affine| [m.a, m.b, m.c, m.d, m.e, m.f].iter().all(|n| n.is_finite());
    // A skew past what a number holds is left out with the rest.
    let full = if finite(&full) { full } else { map };
    finite(&map).then_some(Transform { map, full, translate_unit, sheared })
}

/// The frame (`x`, `y`, `w`, `h`, inches) under `transform`.
pub(super) fn frame_of(x: f64, y: f64, w: f64, h: f64, transform: Option<&Transform>) -> (Frame, bool) {
    let map = transform.map_or(Affine::IDENTITY, |t| t.map);
    let (a, b, c, d) = (map.a, map.b, map.c, map.d);
    let col1 = a.hypot(b);
    let col2 = c.hypot(d);
    let det = a * d - b * c;
    let sheared = col1 > 0.0 && col2 > 0.0 && (a * c + b * d).abs() > 1e-9 * col1 * col2;
    let angle = if col1 > 0.0 { (-b).atan2(a) } else { 0.0 };
    let height_scale = if sheared && col1 > 0.0 { det.abs() / col1 } else { col2 };
    let pin = map.apply(x + w / 2.0, y + h / 2.0);
    let frame = Frame { width: col1 * w, height: height_scale * h, pin, angle: if angle == 0.0 { 0.0 } else { angle }, flip_y: det < 0.0 };
    (frame, sheared || transform.is_some_and(|t| t.sheared))
}

/// The frame of the outline of a path, a polygon or a polyline whose transform shears it, and what takes its rows there: the box of the sheared frame, in the axes of the turn of its first column.
/// `None` for one that is not sheared (the frame then), and for figures that make no box.
pub(super) fn sheared_frame_of(x: f64, y: f64, w: f64, h: f64, transform: &Transform) -> Option<(Frame, geometry::Shear)> {
    let m = transform.full;
    let (col1, col2) = (m.a.hypot(m.b), m.c.hypot(m.d));
    let leans = m != transform.map || (m.a * m.c + m.b * m.d).abs() > 1e-9 * col1 * col2;
    if !leans || col1 <= 0.0 {
        return None;
    }
    let angle = (-m.b).atan2(m.a);
    let det = m.a * m.d - m.b * m.c;
    let (shear, boxed) = geometry::Shear::of((w, h), col1, ((m.a * m.c + m.b * m.d) / col1, det / col1))?;
    let corner = m.apply(x, y);
    let (sin, cos) = angle.sin_cos();
    let (mx, my) = boxed.middle;
    let pin = (corner.0 + cos * mx + sin * my, corner.1 - sin * mx + cos * my);
    let frame = Frame { width: boxed.width, height: boxed.height, pin, angle: if angle == 0.0 { 0.0 } else { angle }, flip_y: det < 0.0 };
    Some((frame, shear))
}

/// Whether the `draw:transform` text `transform` shears an outline it stands on.
pub(crate) fn transform_shears(transform: &str) -> bool {
    read_transform(transform, &mut 0).is_some_and(|read| sheared_frame_of(0.0, 0.0, 1.0, 1.0, &read).is_some())
}

/// [`frame_read`] for a path, a polygon or a polyline, whose frame is the box of the sheared one where its transform shears it: nothing is left out there, so `sheared` is false.
pub(crate) fn outline_frame_read(x: f64, y: f64, w: f64, h: f64, transform: Option<&str>) -> Option<FrameRead> {
    if let Some(read) = transform.and_then(|text| read_transform(text, &mut 0))
        && let Some((frame, shear)) = sheared_frame_of(x, y, w.max(0.0), h.max(0.0), &read)
    {
        let (size, centre, angle, flipped) = ((frame.width, frame.height), frame.pin, frame.angle, frame.flip_y);
        return Some(FrameRead { size, centre, angle, flipped, sheared: false, outline_shear: Some(shear) });
    }
    frame_read(x, y, w, h, transform)
}

/// The frame of `x`, `y`, `w` and `h` (inches) under the `draw:transform` text `transform`, as the reader reads it; `None` for a list it cannot read.
pub(crate) fn frame_read(x: f64, y: f64, w: f64, h: f64, transform: Option<&str>) -> Option<FrameRead> {
    let transform = match transform {
        Some(text) => Some(read_transform(text, &mut 0)?),
        None => None,
    };
    let (frame, sheared) = frame_of(x, y, w.max(0.0), h.max(0.0), transform.as_ref());
    Some(FrameRead { size: (frame.width, frame.height), centre: frame.pin, angle: frame.angle, flipped: frame.flip_y, sheared, outline_shear: None })
}

/// The map of a `draw:transform` text as the reader reads it (the identity for none); `None` for a list it cannot read.
pub(crate) fn transform_map(transform: Option<&str>) -> Option<Affine> {
    match transform {
        Some(text) => Some(read_transform(text, &mut 0)?.map),
        None => Some(Affine::IDENTITY),
    }
}
