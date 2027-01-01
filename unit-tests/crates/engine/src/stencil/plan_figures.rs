//! The figures of the furniture and plan shapes whose connection points stand where their stencil pages have them:
//! each point on what the shape draws, each corner and line end the words name, and no ink in the corners that a figure leaves empty. Every place is one of the master's own frame, as shares of
//! its width and height from the lower left corner.

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{ParamCurve as _, ParamCurveNearest as _, PathSeg, Point};

use super::points_on_drawing::{drawn, placed, reached_from_outside};
use crate::draw::Reader;
use crate::stencil::{Units, all_masters, ensure_master_in};

const PLAIN: Figure = Figure { master: "", units: Units::Metric, corners: &[], ink: &[], empty: &[], points: &[], off: false, flip_x: false };

const BASE_CORNER: Figure = Figure {
    corners: &[
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 0.666_667),
        (0.666_667, 1.0),
        (0.0, 1.0),
        (0.069_4, 0.069_4),
        (0.930_6, 0.069_4),
        (0.930_6, 0.644_1),
        (0.644_1, 0.930_6),
        (0.069_4, 0.930_6),
        (0.723_2, 0.961_1),
        (0.705_6, 0.978_8),
        (0.687_9, 0.961_1),
        (0.705_6, 0.943_4),
    ],
    empty: &[(0.9, 0.9)],
    points: &[(0.333, 1.0), (1.0, 0.333)],
    ..PLAIN
};

const OLD_CORNER: Figure =
    Figure { corners: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0), (0.5, 0.5), (0.0, 0.5)], points: &[(0.333, 0.5), (1.0, 0.333)], ..PLAIN };

const WALL_CORNER: Figure = Figure {
    corners: &[(0.0, 0.0), (1.0, 0.0), (1.0, 0.292_893), (0.292_893, 1.0), (0.0, 1.0), (1.0, 0.228), (0.228, 1.0)],
    ink: &[(0.360_7, 0.947_7), (0.345_2, 0.963_2)],
    empty: &[(0.7, 0.7)],
    points: &[(0.14, 1.0), (1.0, 0.14)],
    ..PLAIN
};

/// The older Wall corner is cut at the lower right, with a thin line just inside the cut.
const OLD_WALL_CORNER: Figure = Figure {
    corners: &[(0.0, 0.0), (0.5, 0.0), (1.0, 0.5), (1.0, 1.0), (0.0, 1.0), (0.435_1, 0.0), (1.0, 0.564_9)],
    empty: &[(0.9, 0.1)],
    points: &[(1.0, 0.75), (0.25, 0.0)],
    ..PLAIN
};

const TRACK: Figure = Figure {
    corners: &[
        (0.723_555, 0.0),
        (1.0, 0.0),
        (1.0, 0.667_396),
        (0.667_396, 1.0),
        (0.0, 1.0),
        (0.0, 0.723_555),
        (0.111_2, 1.0),
        (0.111_2, 0.769_6),
        (0.769_6, 0.111_2),
        (1.0, 0.111_2),
        (0.333_7, 1.0),
        (0.333_7, 0.861_8),
        (0.861_8, 0.333_7),
        (1.0, 0.333_7),
        (0.556_2, 1.0),
        (0.556_2, 0.953_9),
        (0.953_9, 0.556_2),
        (1.0, 0.556_2),
    ],
    empty: &[(0.1, 0.1), (0.9, 0.9)],
    points: &[(1.0, 0.333), (0.333, 1.0)],
    flip_x: true,
    ..PLAIN
};

const TRACK_US: Figure = Figure {
    corners: &[
        (0.723_858, 0.0),
        (1.0, 0.0),
        (1.0, 0.666_667),
        (0.666_667, 1.0),
        (0.0, 1.0),
        (0.0, 0.723_858),
        (0.111_1, 1.0),
        (0.111_1, 0.769_9),
        (0.769_9, 0.111_1),
        (1.0, 0.111_1),
        (0.333_3, 1.0),
        (0.333_3, 0.861_9),
        (0.861_9, 0.333_3),
        (1.0, 0.333_3),
        (0.555_6, 1.0),
        (0.555_6, 0.954),
        (0.954, 0.555_6),
        (1.0, 0.555_6),
    ],
    ..TRACK
};

/// The older Track 45 deg. is 0.677333 wide where the current one is 0.667396, with its rails at a sixth, a half and five sixths of that.
const TRACK_CLASSIC: Figure = Figure {
    corners: &[
        (0.719_439, 0.0),
        (1.0, 0.0),
        (1.0, 0.677_333),
        (0.677_333, 1.0),
        (0.0, 1.0),
        (0.0, 0.719_439),
        (0.112_889, 1.0),
        (0.112_889, 0.766_2),
        (0.766_2, 0.112_889),
        (1.0, 0.112_889),
        (0.338_666, 1.0),
        (0.338_666, 0.859_72),
        (0.859_72, 0.338_666),
        (1.0, 0.338_666),
        (0.564_444, 1.0),
        (0.564_444, 0.953_24),
        (0.953_24, 0.564_444),
        (1.0, 0.564_444),
    ],
    ..TRACK
};

const PANEL: Figure = Figure {
    corners: &[(-0.039_37, 1.0), (0.039_37, 1.0), (1.0, -0.039_37), (1.0, 0.039_37)],
    ink: &[(0.265_06, 0.265_06), (0.320_73, 0.320_73)],
    empty: &[(0.5, 0.5), (0.05, 0.05)],
    points: &[(0.0, 1.0), (1.0, 0.0)],
    ..PLAIN
};

/// The older Curved panel is as thick as the current one in a box of 700 mm: 50 mm, half on each side of the quarter circle whose radius is the side of the box.
const PANEL_CLASSIC: Figure = Figure {
    corners: &[(-0.035_714, 1.0), (0.035_714, 1.0), (1.0, -0.035_714), (1.0, 0.035_714)],
    ink: &[(0.267_64, 0.267_64), (0.318_15, 0.318_15)],
    ..PANEL
};

const OFFICE_SURFACE: Figure = Figure {
    corners: &[
        (0.522_597, 0.0),
        (1.0, 0.0),
        (1.0, 0.499_129),
        (0.836_657, 0.499_129),
        (0.497_834, 0.838_832),
        (0.497_834, 1.0),
        (0.0, 1.0),
        (0.0, 0.523_956),
    ],
    ink: &[(0.153_07, 0.153_46)],
    empty: &[(0.05, 0.05), (0.75, 0.75)],
    points: &[(1.0, 0.25), (0.249, 1.0)],
    ..PLAIN
};

const CLASSIC_SURFACE: Figure = surface(
    &[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (0.794_628, 0.5), (0.5, 0.794_628), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)],
    &[(1.0, 0.25), (0.25, 1.0)],
);

const CLASSIC_SURFACE_US: Figure = surface(
    &[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (0.765_165, 0.5), (0.5, 0.765_165), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)],
    &[(1.0, 0.25), (0.25, 1.0)],
);

const OFFICE_CLASSIC_SURFACE: Figure = surface(
    &[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (0.833_333, 0.5), (0.5, 0.833_333), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)],
    &[(1.0, 0.25), (0.249, 1.0)],
);

const OFFICE_CLASSIC_SURFACE_US: Figure = surface(
    &[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (0.765_165, 0.5), (0.5, 0.765_165), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)],
    &[(1.0, 0.25), (0.249, 1.0)],
);

const CUBICLES_SURFACE: Figure =
    surface(&[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (0.765, 0.5), (0.5, 0.765), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)], &[(1.0, 0.25), (0.25, 1.0)]);

const CUBICLES_SURFACE_US: Figure =
    surface(&[(0.5, 0.0), (1.0, 0.0), (1.0, 0.5), (0.75, 0.5), (0.5, 0.75), (0.5, 1.0), (0.0, 1.0), (0.0, 0.5)], &[(1.0, 0.25), (0.25, 1.0)]);

const SOFA: Figure = Figure {
    corners: &[(0.067, 1.0), (1.0, 0.663), (1.0, 0.337), (0.067, 0.0), (0.302, 0.915), (0.302, 0.085), (0.343_66, 0.9), (0.343_66, 0.1)],
    ink: &[(0.978, 0.5), (0.0, 0.5), (0.249, 0.5), (0.29, 0.5)],
    empty: &[(0.02, 0.97), (0.9, 0.97), (0.995, 0.5)],
    points: &[(0.344, 0.9), (0.344, 0.1)],
    ..PLAIN
};

/// The outdoor crime scene's Intersection: the main road along the bottom, two thirds of the box high, and the crossing street above it, a third of the box wide.
const CROSSING: &[(f64, f64)] = &[
    (0.0, 0.0),
    (1.0, 0.0),
    (1.0, 0.666_667),
    (0.666_667, 0.666_667),
    (0.666_667, 1.0),
    (0.333_333, 1.0),
    (0.333_333, 0.666_667),
    (0.0, 0.666_667),
    (0.0, 0.333_333),
    (0.333_333, 0.333_333),
    (0.666_667, 0.333_333),
    (1.0, 0.333_333),
    (0.5, 0.666_667),
    (0.5, 1.0),
];

const INTERSECTION: Figure = Figure {
    corners: CROSSING,
    empty: &[(0.1, 0.85), (0.9, 0.85)],
    points: &[
        (0.67, 0.0),
        (0.669, 0.668),
        (0.67, 0.0),
        (0.669, 0.668),
        (0.67, 0.0),
        (0.669, 0.668),
        (0.67, 0.0),
        (0.669, 0.668),
        (0.67, 0.0),
        (0.669, 0.668),
        (0.67, 0.0),
        (0.669, 0.668),
        (0.501, 0.0),
        (0.5, 0.668),
    ],
    ..PLAIN
};

const INTERSECTION_US: Figure = Figure {
    points: &[
        (0.667, 0.0),
        (0.667, 0.667),
        (0.667, 0.0),
        (0.667, 0.667),
        (0.667, 0.0),
        (0.667, 0.667),
        (0.667, 0.0),
        (0.667, 0.667),
        (0.667, 0.0),
        (0.667, 0.667),
        (0.667, 0.0),
        (0.667, 0.667),
        (0.5, 0.0),
        (0.5, 0.667),
    ],
    ..INTERSECTION
};

/// The outdoor crime scene's Streets: the road with its middle line.
const STREETS: Figure = Figure {
    corners: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.5), (1.0, 0.5)],
    points: &[
        (0.0, 1.0),
        (0.0, 1.0),
        (0.0, 1.0),
        (0.0, 1.0),
        (0.0, 1.0),
        (0.0, 1.0),
        (0.0, 0.5),
        (1.0, 0.5),
        (1.0, 1.0),
        (1.0, 1.0),
        (1.0, 1.0),
        (1.0, 1.0),
        (1.0, 1.0),
        (1.0, 1.0),
        (0.25, 1.0),
        (0.25, 1.0),
        (0.25, 1.0),
        (0.25, 1.0),
        (0.25, 1.0),
        (0.25, 1.0),
        (0.25, 0.5),
        (0.75, 1.0),
        (0.75, 1.0),
        (0.75, 1.0),
        (0.75, 1.0),
        (0.75, 1.0),
        (0.75, 1.0),
        (0.75, 0.5),
    ],
    ..PLAIN
};

const BASIN: Figure = Figure { points: &[(0.5, 1.1)], off: true, ..PLAIN };
const SINK: Figure = Figure { points: &[(0.5, 1.083)], off: true, ..PLAIN };

/// What a figure is held to on a page of one unit.
struct Figure {
    master: &'static str,
    units: Units,
    /// Corners and line ends that the words name: a line or arc of the drawing begins or ends there.
    corners: Places,
    /// Further places on the drawing that no line ends at.
    ink: Places,
    /// Places outside the figure where nothing is drawn.
    empty: Places,
    points: Places,
    /// The points stand off the drawing, as they do where they are read.
    off: bool,
    flip_x: bool,
}

/// The master as built: its lines in its own frame, its connection points as shares, and whether it is mirrored.
struct Built {
    lines: Vec<PathSeg>,
    points: Vec<(f64, f64)>,
    size: (f64, f64),
    flip_x: bool,
}

type Places = &'static [(f64, f64)];

/// The corner surfaces of the other three stencils: a quarter circle over half of each side, and a cut at `cut` of the other two.
const fn surface(corners: Places, points: Places) -> Figure {
    Figure { corners, ink: &[(0.146_45, 0.146_45)], empty: &[(0.05, 0.05), (0.9, 0.9)], points, ..PLAIN }
}

/// The figure `of`, named for `master` on a page of `units`.
fn named(master: &'static str, units: Units, of: &Figure) -> Figure {
    Figure { master, units, ..*of }
}

/// Every figure that is held, on a page of each unit.
fn figures() -> Vec<Figure> {
    let pair = |master: &'static str, metric: &Figure, us: &Figure| [named(master, Units::Metric, metric), named(master, Units::Us, us)];
    let same = |master: &'static str, of: &Figure| pair(master, of, of);
    [
        same("bath-kitchen-classic.basin", &BASIN),
        same("crime-scene-indoor.sink-1", &SINK),
        same("cabinets.base-corner", &BASE_CORNER),
        pair("cabinets-classic.base-corner", &OLD_CORNER, &BASE_CORNER),
        same("cabinets.wall-corner", &WALL_CORNER),
        same("cabinets-classic.wall-corner", &OLD_WALL_CORNER),
        pair("cabinets.track-45-deg", &TRACK, &TRACK_US),
        pair("cabinets-classic.track-45-deg", &TRACK_CLASSIC, &TRACK_US),
        same("cubicles.curved-panel", &PANEL),
        pair("cubicles-classic.curved-panel", &PANEL_CLASSIC, &PANEL),
        pair("cubicles.corner-surface", &CUBICLES_SURFACE, &CUBICLES_SURFACE_US),
        pair("cubicles-classic.corner-surface", &CLASSIC_SURFACE, &CLASSIC_SURFACE_US),
        same("office-furniture.corner-surface", &OFFICE_SURFACE),
        pair("office-furniture-classic.corner-surface", &OFFICE_CLASSIC_SURFACE, &OFFICE_CLASSIC_SURFACE_US),
        same("office-furniture.sofa-connectors-inwards", &SOFA),
        pair("crime-scene-outdoor.intersection", &INTERSECTION, &INTERSECTION_US),
        same("crime-scene-outdoor.streets", &STREETS),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn built(figure: &Figure) -> Built {
    let spec = all_masters().find(|spec| spec.id == figure.master).unwrap_or_else(|| panic!("no master {}", figure.master));
    let mut doc = Document::new_blank();
    let master = ensure_master_in(&mut doc, spec, figure.units).unwrap();
    let reader = Reader::new(&doc);
    let at = ShapeRef::top(Owner::Master(master), 0);
    let sheet = SheetRef::Shape(at.clone());
    let number = |name: &str| reader.addr_number(&sheet, &CellAddr::direct(name));
    let size = (number("Width"), number("Height"));
    let back = placed(&reader, &at).inverse();
    let mut lines = Vec::new();
    drawn(&doc, &reader, &at, 0, &mut lines);
    let points = reader
        .connection_points(&at)
        .iter()
        .map(|point| {
            let own = back * Point::new(point.x, point.y);
            (own.x / size.0, own.y / size.1)
        })
        .collect();
    Built { lines: lines.into_iter().map(|line| back * line).collect(), points, size, flip_x: number("FlipX") != 0.0 }
}

/// What the figure does not hold, in words; empty when it holds all.
fn faults(figure: &Figure) -> Vec<String> {
    let made = built(figure);
    let (w, h) = made.size;
    let near = w.max(h) * 1.0e-3;
    let place = |(x, y): (f64, f64)| Point::new(x * w, y * h);
    let on_ink = |p: Point| made.lines.iter().any(|line| line.nearest(p, 1.0e-9).distance_sq <= near * near);
    let at_end = |p: Point| made.lines.iter().any(|line| line.start().distance(p) <= near || line.end().distance(p) <= near);
    let mut found = Vec::new();
    for &corner in figure.corners {
        if !at_end(place(corner)) {
            found.push(format!("no corner or line end at {corner:?}"));
        }
    }
    for &ink in figure.ink {
        if !on_ink(place(ink)) {
            found.push(format!("nothing drawn at {ink:?}"));
        }
    }
    for &empty in figure.empty {
        if !reached_from_outside(&made.lines, place(empty)) || on_ink(place(empty)) {
            found.push(format!("ink at {empty:?}, which the figure leaves empty"));
        }
    }
    if made.points.len() != figure.points.len() {
        found.push(format!("{} points, want {}", made.points.len(), figure.points.len()));
    }
    for (got, &want) in made.points.iter().zip(figure.points) {
        if (got.0 - want.0).abs() > 6.0e-4 || (got.1 - want.1).abs() > 6.0e-4 {
            found.push(format!("a point at ({:.4}, {:.4}), want {want:?}", got.0, got.1));
        } else if !figure.off && !on_ink(place(want)) {
            found.push(format!("the point {want:?} stands off the drawing"));
        }
    }
    if made.flip_x != figure.flip_x {
        found.push(format!("mirrored: {}, want {}", made.flip_x, figure.flip_x));
    }
    found
}

#[test]
fn the_figures_of_the_plan_shapes_hold_their_points() {
    let wrong: Vec<String> = figures()
        .iter()
        .flat_map(|figure| faults(figure).into_iter().map(move |fault| format!("{} ({:?}): {fault}", figure.master, figure.units)))
        .collect();
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_classic_track_is_four_and_a_half_millimetres_on_the_paper() {
    let made = built(&named("cabinets-classic.track-45-deg", Units::Metric, &TRACK_CLASSIC));
    // The master's sizes are lengths of the drawing, and the stencil's metric scale is 1:100.
    let mm = (made.size.0 * 25.4 / 100.0, made.size.1 * 25.4 / 100.0);
    assert!((mm.0 - 4.5).abs() < 1.0e-6 && (mm.1 - 4.5).abs() < 1.0e-6, "{mm:?}");
}
