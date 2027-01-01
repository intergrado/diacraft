//! The figures of the ducts of HVAC Ductwork on which their connection points stand ("The outlines of these
//! masters"): the Junction, the Y and Tee junctions, the Offset transition and the VAV box as corners and arcs in shares of the box, both forms,
//! the seams inside them, and the Miter bend dropped flipped top to bottom. The places of the points on a US page that are not those of a metric
//! one are in [`US_PLACES`].

use std::sync::Arc;

use diacraft_doc::{Cell, Section, Shape, Value};

use crate::stencil::maths::SameMaths;
use crate::stencil::{Factor, Flag, MAX_ROWS, MasterSpec, Seg, Units, fh, fw, path_section, put};

/// The places of a US page where they are not those of a metric one.
const US_PLACES: [Moved; 4] = [
    ("hvac-ductwork.offset-transition", &[(1, 1.0, 0.292)]),
    ("hvac-ductwork.tee-junction", &[(1, 2.0, 1.25), (2, 1.5, -0.125)]),
    ("hvac-ductwork.vav-box", &[(0, 0.0, 0.586), (1, 1.0, 0.414)]),
    ("hvac-ductwork.y-junction", &[(1, 1.118, -0.384), (3, 1.118, 1.384)]),
];

/// The duct and one branch as wide as it, whose middle line leaves the middle of the lower side at 45 degrees, half as long as the duct.
const JUNCTION: Corners =
    &[(0.0, 0.0), (0.217157, 0.0), (0.712132, -1.237437), (0.994975, -0.53033), (0.782843, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];

/// The duct and two branches as wide as it, at 45 degrees up and down from the middle of its right side, 400 mm long.
const Y_METRIC: Corners = &[
    (0.0, 0.0),
    (0.390524, 0.0),
    (0.842865, -0.678511),
    (1.31427, 0.028595),
    (1.0, 0.5),
    (1.31427, 0.971405),
    (0.842865, 1.678511),
    (0.390524, 1.0),
    (0.0, 1.0),
];

/// The same with branches 18 in long.
const Y_US: Corners = &[
    (0.0, 0.0),
    (0.390524, 0.0),
    (0.882149, -0.737437),
    (1.353553, -0.03033),
    (1.0, 0.5),
    (1.353553, 1.03033),
    (0.882149, 1.737437),
    (0.390524, 1.0),
    (0.0, 1.0),
];

/// The height of the right end of the Offset transition as a share, metric and US.
const OFFSET_END: (f64, f64) = (2.0 / 3.0, 7.0 / 12.0);

/// The middle of the VAV box.
const VAV_MIDDLE: Corners = &[(0.1, 0.1), (0.9, 0.1), (0.9, 1.0), (0.1, 1.0)];

/// The two feet below it, both down to the lower side of the box: a stepped one and a rectangle.
const VAV_FEET: [Corners; 2] =
    [&[(0.0, 0.0), (0.5, 0.0), (0.5, 0.1), (0.1, 0.1), (0.1, 0.2), (0.0, 0.2)], &[(0.6, 0.0), (1.0, 0.0), (1.0, 0.1), (0.6, 0.1)]];

/// The upper edges of the left and right mouths, where the handles `Resize Duct` stand, metric and US. Their lower edges are at 0.3 and 0.2.
const VAV_TOPS: [(f64, f64); 2] = [(0.845455, 0.563636), (0.871429, 0.628571)];

/// One path of a figure: whether it takes the fill, its rows, and whether a rectangular duct hides it.
struct Stroke {
    fill: bool,
    segs: Vec<Seg>,
    round_only: bool,
}

/// A bend of the Tee: the centre's height and the radius, both as shares of the height. The centre lies on the right side of the box.
#[derive(Clone, Copy)]
struct Bend {
    centre: f64,
    radius: f64,
}

/// Shares of the box, from its lower left corner.
type Corners = &'static [(f64, f64)];

/// A master and, for each of its points that a US page has elsewhere, its number from 0 and its shares of the box.
type Moved = (&'static str, &'static [(usize, f64, f64)]);

impl Bend {
    /// The place at `angle` radians round the centre, `tall` the height of the box over its width.
    fn at(self, angle: f64, tall: f64) -> (f64, f64) {
        let (sin, cos) = angle.same_sin_cos();
        (1.0 + tall * self.radius * cos, self.centre + self.radius * sin)
    }

    /// The arc of the circle on the drop from the angle `from` to the angle `to`.
    fn arc(self, from: f64, to: f64, tall: f64) -> Seg {
        let (end, via) = (self.at(to, tall), self.at((from + to) / 2.0, tall));
        Seg::Half { to: (fw(end.0), fh(end.1)), via: (fw(via.0), fh(via.1)), rx: fw(tall * self.radius), ry: fh(self.radius) }
    }
}

/// Lines from the first place to each of the others in turn.
fn rows(places: &[(f64, f64)]) -> Vec<Seg> {
    places.iter().enumerate().map(|(i, &(x, y))| if i == 0 { Seg::Move(fw(x), fh(y)) } else { Seg::Line(fw(x), fh(y)) }).collect()
}

/// A filled figure through `corners` and back to the first.
fn closed(corners: &[(f64, f64)]) -> Stroke {
    let mut segs = rows(corners);
    segs.extend(corners.first().map(|&(x, y)| Seg::Line(fw(x), fh(y))));
    Stroke { fill: true, segs, round_only: false }
}

/// Moves the points of the master `spec` to the places of a US page where `units` asks, draws its figure and, for the Miter bend, drops it
/// flipped.
pub(super) fn draw(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let size = spec.size_in(units);
    if units == Units::Us {
        move_points(spec, size, shape);
    }
    if spec.id == "hvac-ductwork.miter-bend" {
        let flipped = Cell::constant(Value::from_text("1")).with_unit("BOOL");
        put(&mut Arc::make_mut(&mut shape.sheet).cells, "FlipY", flipped);
    }
    let strokes = strokes(spec.id, units, size.1 / size.0);
    if !strokes.is_empty() {
        add(strokes, size, shape);
    }
}

fn us_places(id: &str) -> &'static [(usize, f64, f64)] {
    US_PLACES.iter().find(|(master, _)| *master == id).map_or(&[], |(_, places)| places)
}

/// Writes the places of a US page into the `Connection` rows.
fn move_points(spec: &MasterSpec, (w, h): (f64, f64), shape: &mut Shape) {
    let moved = us_places(spec.id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Connection") {
        for (number, row) in Arc::make_mut(section).rows.iter_mut().enumerate() {
            let Some(&(_, x, y)) = moved.iter().find(|(at, ..)| *at == number) else { continue };
            let cells = &mut Arc::make_mut(row).cells;
            put(cells, "X", fw(x).cell(w, h, Factor::Shape));
            put(cells, "Y", fh(y).cell(w, h, Factor::Shape));
        }
    }
}

/// The paths of the figure of `id`, `tall` the height of the box over its width.
fn strokes(id: &str, units: Units, tall: f64) -> Vec<Stroke> {
    let us = units == Units::Us;
    match id {
        "hvac-ductwork.junction" => vec![closed(JUNCTION)],
        "hvac-ductwork.y-junction" => vec![closed(if us { Y_US } else { Y_METRIC })],
        "hvac-ductwork.tee-junction" => tee(tall),
        "hvac-ductwork.offset-transition" => offset(if us { OFFSET_END.1 } else { OFFSET_END.0 }, if us { 0.292 } else { 0.333 }),
        "hvac-ductwork.vav-box" => vav(VAV_TOPS[usize::from(us)]),
        _ => Vec::new(),
    }
}

/// The body of the Offset transition, its right end `end` high, and the centre line that a round duct shows, to the point at `point`.
fn offset(end: f64, point: f64) -> Vec<Stroke> {
    let body = closed(&[(0.0, 0.0), (1.0, 0.0), (1.0, end), (0.0, 1.0)]);
    vec![body, Stroke { fill: false, segs: rows(&[(0.0, 0.5), (1.0, point)]), round_only: true }]
}

/// The box of the VAV box with a mouth on each side, as high as `tops`, and its two feet.
fn vav((left, right): (f64, f64)) -> Vec<Stroke> {
    // The feet first: the middle rectangle covers a part of their upper edges.
    let mut strokes: Vec<Stroke> = VAV_FEET.iter().map(|foot| closed(foot)).collect();
    strokes.push(closed(VAV_MIDDLE));
    strokes.push(closed(&[(0.1, 0.3), (0.0, 0.3), (0.0, left), (0.1, left)]));
    strokes.push(closed(&[(0.9, 0.2), (1.0, 0.2), (1.0, right), (0.9, right)]));
    strokes
}

/// The duct that parts into two bends, quarter circles: the upper one turns up from the whole end, the lower one down from its lower half, and
/// the seams where they part.
fn tee(tall: f64) -> Vec<Stroke> {
    use std::f64::consts::FRAC_PI_2;
    let (upper, lower) = (1.25, -0.125);
    let [inner_up, outer_up] = [0.25, 1.25].map(|radius| Bend { centre: upper, radius });
    let [inner_low, outer_low] = [0.125, 0.625].map(|radius| Bend { centre: lower, radius });
    // The height at which the two outer arcs meet, and how far right of the box's side they do, as a share of the height.
    let meet = 3.0 / 22.0;
    let across = (outer_low.radius * outer_low.radius - (meet - lower) * (meet - lower)).sqrt();
    let low = (meet - lower).same_atan2(across);
    let high = (meet - upper).same_atan2(across);
    let line = |(x, y): (f64, f64)| Seg::Line(fw(x), fh(y));
    let body = vec![
        Seg::Move(fw(0.0), fh(0.0)),
        line((1.0, 0.0)),
        inner_low.arc(FRAC_PI_2, 0.0, tall),
        line(outer_low.at(0.0, tall)),
        outer_low.arc(0.0, low, tall),
        outer_up.arc(high, 0.0, tall),
        line(inner_up.at(0.0, tall)),
        inner_up.arc(0.0, -FRAC_PI_2, tall),
        line((0.0, 1.0)),
        line((0.0, 0.0)),
    ];
    let parting = (1.0 + tall * across, meet);
    let seams = rows(&[parting, (1.0, 0.0), (1.0, 1.0), parting]);
    vec![Stroke { fill: true, segs: body, round_only: false }, Stroke { fill: false, segs: seams, round_only: false }]
}

/// Puts the paths on the shape as `Geometry` sections under those it has: numbered from 0 and standing before them, so that the list is in the order of the numbers.
fn add(strokes: Vec<Stroke>, size: (f64, f64), shape: &mut Shape) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap_or(sheet.sections.len());
    let added = u32::try_from(strokes.len()).unwrap_or(u32::MAX);
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "Geometry") {
        let section: &mut Section = Arc::make_mut(section);
        section.ix = Some(section.ix.unwrap_or_default().saturating_add(added));
    }
    let mut rows_left = MAX_ROWS;
    for (place, (n, stroke)) in (0..).zip(strokes).enumerate() {
        let hidden = if stroke.round_only { Flag::Formula("User.DuctShape=0") } else { Flag::Off };
        let section = path_section(n, (stroke.fill, &stroke.segs, &hidden, &Flag::Off), size, Factor::Shape, &mut rows_left);
        sheet.insert_section(at.saturating_add(place), Arc::new(section));
    }
}
