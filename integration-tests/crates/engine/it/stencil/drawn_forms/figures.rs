//! The instruments of process engineering, the clarifier, the boom loader and the relief valve, drawn as the connection-points page of their stencils says: the outline's corners and arcs,
//! their connection points, the letters of the members, the glue that ends at each point, the files that keep them and the drawings of 0.3.0 that keep their own figure.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Member, Owner, RawAttrs, Resolver, SheetRef, TextPart};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_engine::test_support::former_identities;
use diacraft_geom::kurbo::Point;
use serde_json::json;

use super::reading::{Dropped, Piece};
use crate::run;
use crate::support::native_common::Dir;

/// The far place a line glued to a connection point reaches for.
const AWAY: (f64, f64) = (7.0, 8.0);

/// How far the outline may lie from a corner or a point of the table, as a share of the longer side.
const CORNER: f64 = 0.001;

/// How far a connection point may lie from the outline, as a share of the longer side: the page records its places to three decimals, and a point of the relief valve stands two hundredths
/// from the middle where its two triangles meet.
const POINT: f64 = 0.025;

/// How near a place that the table says holds no line may come to one.
const CLEAR: f64 = 0.002;

/// The place a word of a member's words has for its middle, within which the member's text block is centred.
const WORD_NEAR: f64 = 0.01;

const FIGURES: [Figure; 30] = [
    Figure {
        id: "pe-instruments.computer",
        outline: &[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.0, 0.5),
            (0.3, 1.0),
            (0.7, 1.0),
            (1.0, 0.5),
            (0.7, 0.0),
            (0.3, 0.0),
            (0.25, 0.5),
            (0.75, 0.5),
        ],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.computer-2",
        outline: &[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.0, 0.5),
            (0.3, 1.0),
            (0.7, 1.0),
            (1.0, 0.5),
            (0.7, 0.0),
            (0.3, 0.0),
            (0.25, 0.5),
            (0.75, 0.5),
        ],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-vessels.clarifier",
        outline: &[(0.0, 1.0), (0.0, 0.25), (0.5, 0.0), (1.0, 0.25), (1.0, 1.0), (0.25, 0.125), (0.75, 0.125), (0.5, 1.0)],
        circles: &[],
        clear: &[(0.5, 1.0)],
        words: &[],
        changed: true,
    },
    Figure {
        id: "valves-1.relief-angle",
        outline: &[
            (0.0, 1.0),
            (0.0, 1.0 / 3.0),
            (2.0 / 3.0, 2.0 / 3.0),
            (1.0 / 3.0, 0.0),
            (1.0, 0.0),
            (2.0 / 3.0, 1.467),
            (0.533, 1.067),
            (0.8, 1.133),
            (0.533, 1.2),
            (0.8, 1.266),
            (0.533, 1.333),
            (0.8, 1.399),
            (0.0, 2.0 / 3.0),
            (-0.866_667, 2.0 / 3.0),
            (-0.6, 0.566_667),
            (-0.6, 0.766_667),
        ],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-equipment-general.boom-loader",
        outline: &[
            (0.1, 1.0),
            (0.333_333, 1.0),
            (0.9, 0.5),
            (0.1, 0.5),
            (0.333_333, 0.5),
            (0.866, 0.017),
            (0.962, 1.0),
            (0.985, 0.775),
            (0.922, 0.55),
        ],
        circles: &[(0.1, 0.75, 0.1), (0.9, 0.25, 0.1)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.indicator",
        outline: &[(0.25, 0.5), (0.75, 0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.indicator-2",
        outline: &[(0.25, 0.5), (0.75, 0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[],
        words: &[],
        changed: false,
    },
    Figure {
        id: "pe-instruments.dashed-mid-line",
        outline: &[(0.02, 0.5), (0.26, 0.5), (0.38, 0.5), (0.62, 0.5), (0.74, 0.5), (0.98, 0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[(0.32, 0.5), (0.68, 0.5)],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.steam-traced",
        outline: &[
            (1.05, 0.5),
            (0.888_909, 0.888_909),
            (0.5, 1.05),
            (0.111_091, 0.888_909),
            (-0.05, 0.5),
            (0.111_091, 0.111_091),
            (0.5, -0.05),
            (0.888_909, 0.111_091),
        ],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[(1.008_134, 0.710_476)],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.level-meter",
        outline: &[(0.0, 0.5), (1.0, 0.5), (0.25, 0.5), (0.75, 0.5), (0.5, 1.0), (0.5, 1.5), (1.25, 1.5), (0.5, 0.0), (0.5, -0.5), (1.25, -0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.double",
        outline: &[(0.0, 0.5), (1.0, 0.5), (0.25, 0.5), (0.5, 0.5), (0.75, 0.5)],
        circles: &[(0.25, 0.5, 0.25), (0.75, 0.5, 0.25)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.light",
        outline: &[(0.0, 0.0), (0.1, 0.1), (1.0, 0.0), (0.9, 0.1), (0.0, 1.0), (0.1, 0.9), (1.0, 1.0), (0.9, 0.9), (0.25, 0.5), (0.75, 0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.crt",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.25, 0.5), (0.75, 0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.crt-2",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.25, 0.5), (0.75, 0.5)],
        circles: &[(0.5, 0.5, 0.5)],
        clear: &[],
        words: &[],
        changed: false,
    },
    Figure {
        id: "pe-instruments.plc",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.25, 0.5), (0.75, 0.5)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.plc-2",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.25, 0.5), (0.75, 0.5)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: false,
    },
    Figure {
        id: "pe-instruments.flowmeters",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        circles: &[],
        clear: &[],
        words: &[("F", 0.93, 0.23)],
        changed: true,
    },
    Figure {
        id: "pe-instruments.venturi",
        outline: &[(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0), (0.5, 0.75), (0.5, 0.25), (-0.5, 1.0), (1.5, 1.0), (0.0, 0.75), (1.0, 0.75)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.flowmeter",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        circles: &[(0.3, 0.5, 0.2), (0.7, 0.5, 0.2)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.rotameter",
        outline: &[(0.5, 0.933_013), (0.5, 0.066_987), (1.0, 0.5)],
        circles: &[(1.0 / 3.0, 0.5, 1.0 / 3.0)],
        clear: &[],
        words: &[("FI", 1.0 / 3.0, 0.75)],
        changed: true,
    },
    Figure {
        id: "pe-instruments.vortex-sensor",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.25, 0.25), (0.25, 0.75), (0.75, 0.5)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.propeller-meter",
        outline: &[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 1.0),
            (0.0, 1.0),
            (0.5, 0.95),
            (0.5, 0.05),
            (0.6, 0.725),
            (0.6, 0.275),
            (0.4, 0.725),
            (0.4, 0.275),
            (0.5, 0.5),
        ],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.generic-utility",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: false,
    },
    Figure {
        id: "pe-instruments.converter",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.25, 0.25), (0.75, 0.75)],
        circles: &[],
        clear: &[],
        words: &[("0-100 deg", 0.25, 0.75), ("mV 10-50", 0.75, 0.25)],
        changed: true,
    },
    Figure {
        id: "pe-instruments.operator-box",
        outline: &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.25, 0.25), (0.75, 0.75)],
        circles: &[],
        clear: &[],
        words: &[("A", 0.25, 0.75), ("B", 0.75, 0.25)],
        changed: true,
    },
    Figure {
        id: "pe-instruments.and-gate",
        outline: &[(0.0, 0.0), (0.0, 1.0), (2.0 / 3.0, 1.0), (2.0 / 3.0, 0.0), (0.843, 0.9), (0.843, 0.1), (1.0, 0.5)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.or-gate",
        outline: &[
            (0.0, 0.0),
            (0.0, 1.0),
            (0.125, 0.5),
            (0.53, 1.0),
            (0.53, 0.0),
            (0.712, 0.9),
            (0.825, 0.8),
            (1.0, 0.5),
            (0.825, 0.2),
            (0.712, 0.1),
        ],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.not-gate",
        outline: &[(0.0, 0.0), (0.0, 1.0), (1.0, 0.5), (0.5, 0.25), (0.5, 0.75)],
        circles: &[(1.075, 0.5, 0.075)],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.correcting-element",
        outline: &[(0.0, 1.0), (1.0, 1.0), (0.5, 0.0), (0.25, 0.5), (0.75, 0.5)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: true,
    },
    Figure {
        id: "pe-instruments.diamond",
        outline: &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5), (0.75, 0.25), (0.75, 0.75), (0.25, 0.75), (0.25, 0.25)],
        circles: &[],
        clear: &[],
        words: &[],
        changed: false,
    },
];

/// A drawing that the program of 0.3.0 saved, with every master whose figure changed: `diacraft-cli` of that release wrote it from the steps file beside it.
const RELEASED: &[u8] = include_bytes!("process-figures-saved-by-0.3.0.diacraft");

/// The masters of [`RELEASED`], in the order of its shapes, numbered from 1.
const RELEASED_MASTERS: [&str; 33] = [
    "pe-instruments.computer",
    "pe-instruments.computer-2",
    "pe-vessels.clarifier",
    "valves-1.relief-angle",
    "pe-equipment-general.boom-loader",
    "pe-equipment-general.briquetting-machine",
    "pe-equipment-general.electric-motor",
    "pe-heat-exchangers.extractor-hood",
    "pe-heat-exchangers.oil-burner",
    "pe-instruments.indicator-recorder",
    "pe-instruments.level-meters",
    "pe-instruments.pressure-gauges",
    "pe-instruments.thermometers",
    "pe-instruments.indicator",
    "pe-instruments.dashed-mid-line",
    "pe-instruments.steam-traced",
    "pe-instruments.level-meter",
    "pe-instruments.double",
    "pe-instruments.light",
    "pe-instruments.crt",
    "pe-instruments.plc",
    "pe-instruments.flowmeters",
    "pe-instruments.venturi",
    "pe-instruments.flowmeter",
    "pe-instruments.rotameter",
    "pe-instruments.vortex-sensor",
    "pe-instruments.propeller-meter",
    "pe-instruments.converter",
    "pe-instruments.operator-box",
    "pe-instruments.and-gate",
    "pe-instruments.or-gate",
    "pe-instruments.not-gate",
    "pe-instruments.correcting-element",
];

/// A master of the table, its figure and what its drop must show.
struct Figure {
    id: &'static str,
    /// The corners, ends and points on the arcs of the table, in shares of the box.
    outline: &'static [(f64, f64)],
    /// Circles of the table: the middle in shares of the box and the radius as a share of the width.
    circles: &'static [(f64, f64, f64)],
    /// Places that no line of the figure passes.
    clear: &'static [(f64, f64)],
    /// The members' words and the middle of each, in shares of the box.
    words: &'static [(&'static str, f64, f64)],
    /// Whether the figure differs from 0.3.0's, so that a drawing of 0.3.0 keeps a former identity.
    changed: bool,
}

/// Drops `master` on a new drawing of `units`, its middle at (4, 5) inches.
fn drop_units(master: &str, units: &str) -> Dropped {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({ "units": units }));
    let answer = run(&mut s, "shape.drop", json!({ "master": master, "page": 1, "x": 4.0, "y": 5.0 }));
    let id = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
    Dropped { s, id }
}

/// The width and height of the box and the number of connection points of the shape.
fn frame(d: &Dropped) -> (f64, f64, usize) {
    let doc = d.s.document().unwrap();
    let res = Resolver::new(doc);
    let at = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let sheet = SheetRef::Shape(at);
    let count = res
        .effective_sections(&sheet, "Connection")
        .unwrap_or_default()
        .iter()
        .map(|key| res.effective_rows(&sheet, key).map_or(0, |rows| rows.len()))
        .sum();
    (d.number(None, "Width"), d.number(None, "Height"), count)
}

/// The places of the connection points, as shares of the box.
fn points(d: &Dropped) -> Vec<(f64, f64)> {
    let doc = d.s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let to_box = d.to_page().inverse();
    diacraft_engine::draw::connection_points(doc, page, d.id)
        .into_iter()
        .map(|point| {
            let place = to_box * Point::new(point.x, point.y);
            (place.x, place.y)
        })
        .collect()
}

/// How far `at` lies from a run of `piece`, in drawing units, where the pieces are in shares of a box of `w` by `h`.
fn run_apart(run: &[Point], at: Point, w: f64, h: f64) -> f64 {
    let at_shares = |p: Point| Point::new(p.x * w, p.y * h);
    if run.len() < 2 {
        return run.first().map_or(f64::INFINITY, |p| at_shares(*p).distance(at));
    }
    run.windows(2)
        .map(|pair| {
            let (a, b) = (at_shares(pair[0]), at_shares(pair[1]));
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = dx * dx + dy * dy;
            let t = if len > 0.0 { (((at.x - a.x) * dx + (at.y - a.y) * dy) / len).clamp(0.0, 1.0) } else { 0.0 };
            (at.x - (a.x + t * dx)).hypot(at.y - (a.y + t * dy))
        })
        .fold(f64::INFINITY, f64::min)
}

/// How far `place` lies from `piece`, as a share of the longer side.
fn piece_apart(piece: &Piece, place: (f64, f64), w: f64, h: f64) -> f64 {
    let at = Point::new(place.0 * w, place.1 * h);
    piece.runs.iter().map(|run| run_apart(run, at, w, h)).fold(f64::INFINITY, f64::min) / w.max(h)
}

/// How far `place` lies from the lines of `pieces`, as a share of the longer side.
fn apart(pieces: &[Piece], place: (f64, f64), w: f64, h: f64) -> f64 {
    pieces.iter().map(|piece| piece_apart(piece, place, w, h)).fold(f64::INFINITY, f64::min)
}

/// Whether `(x, y)` lies inside the filled `piece`, in shares of the box.
fn inside(piece: &Piece, (x, y): (f64, f64)) -> bool {
    if !piece.filled {
        return false;
    }
    piece.runs.iter().any(|run| {
        let mut crossings = false;
        let mut walk = |a: Point, b: Point| {
            if (a.y > y) != (b.y > y) {
                let at = a.x + (y - a.y) * (b.x - a.x) / (b.y - a.y);
                if at > x {
                    crossings = !crossings;
                }
            }
        };
        for pair in run.windows(2) {
            walk(pair[0], pair[1]);
        }
        if let (Some(first), Some(last)) = (run.first(), run.last())
            && first != last
        {
            walk(*last, *first);
        }
        crossings
    })
}

/// The words of the members of the shape, as the program shows them (a member with no words of its own shows its master's), and the middle of each text block, in shares of the box.
fn stated_words(d: &Dropped) -> Vec<(String, f64, f64)> {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let top = doc.find_shape(Owner::Page(doc.pages.get(0).unwrap().id), d.id).unwrap();
    let (top_w, top_h) = (d.number(None, "Width"), d.number(None, "Height"));
    let mut found = Vec::new();
    for held in res.effective_members(&top).unwrap_or_default() {
        let (Member::Local(child) | Member::Omitted(child)) = held;
        let Some(shape) = res.shape(&child) else { continue };
        let master = res.master_step(&child).ok().flatten().and_then(|step| res.shape(&step.shape));
        let words: String = shape
            .text
            .as_ref()
            .or_else(|| master.and_then(|master| master.text.as_ref()))
            .map(|text| text.parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect())
            .unwrap_or_default();
        if words.is_empty() {
            continue;
        }
        let sheet = SheetRef::Shape(child);
        let number = |name: &str| worked.number_at(&res, &sheet, &CellAddr::direct(name));
        let w = number("Width").unwrap_or(0.0);
        let h = number("Height").unwrap_or(0.0);
        let pin_x = number("TxtPinX").unwrap_or(w / 2.0);
        let pin_y = number("TxtPinY").unwrap_or(h / 2.0);
        let txt_w = number("TxtWidth").unwrap_or(w);
        let txt_h = number("TxtHeight").unwrap_or(h);
        let loc_x = number("TxtLocPinX").unwrap_or(txt_w / 2.0);
        let loc_y = number("TxtLocPinY").unwrap_or(txt_h / 2.0);
        let angle = number("TxtAngle").unwrap_or(0.0);
        let (sin, cos) = angle.sin_cos();
        let dx = txt_w / 2.0 - loc_x;
        let dy = txt_h / 2.0 - loc_y;
        let middle_x = pin_x + dx * cos - dy * sin;
        let middle_y = pin_y + dx * sin + dy * cos;
        let x = (number("PinX").unwrap_or(0.0) - number("LocPinX").unwrap_or(0.0) + middle_x) / top_w;
        let y = (number("PinY").unwrap_or(0.0) - number("LocPinY").unwrap_or(0.0) + middle_y) / top_h;
        found.push((words, x, y));
    }
    found
}

/// Why `again` is not the same drawing as `made`: its pieces, their flags, runs and bounds, and its members' words.
fn drawing_diff(made: &Dropped, again: &Dropped) -> Option<String> {
    let (first, second) = (made.pieces(), again.pieces());
    if first.len() != second.len() {
        return Some(format!("{} pieces against {}", first.len(), second.len()));
    }
    for (at, (a, b)) in first.iter().zip(&second).enumerate() {
        if a.filled != b.filled || a.lined != b.lined {
            return Some(format!("piece {}: fill {} and line {} against fill {} and line {}", at + 1, a.filled, a.lined, b.filled, b.lined));
        }
        if a.runs.len() != b.runs.len() {
            return Some(format!("piece {}: {} runs against {}", at + 1, a.runs.len(), b.runs.len()));
        }
        let (left, right) = (a.bounds(), b.bounds());
        if left.iter().zip(right).any(|(x, y)| (x - y).abs() > 2.0e-3) {
            return Some(format!("piece {}: bounds {left:?} against {right:?}", at + 1));
        }
    }
    let (left, right) = (stated_words(made), stated_words(again));
    if left.len() != right.len() {
        return Some(format!("{} member words against {}", left.len(), right.len()));
    }
    for ((a, ax, ay), (b, bx, by)) in left.iter().zip(&right) {
        if a != b || (ax - bx).abs() > 2.0e-3 || (ay - by).abs() > 2.0e-3 {
            return Some(format!("the word {a:?} at ({ax:.3}, {ay:.3}) is {b:?} at ({bx:.3}, {by:.3})"));
        }
    }
    None
}

/// The `BaseID` of the master the shape `id` is an instance of.
fn base_id_of(s: &Session, id: u32) -> String {
    let doc = s.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let at = doc.find_shape(Owner::Page(page), id).unwrap();
    let master = doc.master(doc.shape(&at).unwrap().master.unwrap()).unwrap();
    master.raw.get("BaseID").unwrap_or("").to_owned()
}

/// Gives the master of the shape `id` the identity `guid`.
fn give_base_id(s: &mut Session, id: u32, guid: &str) {
    s.edit("Former identity", |doc| {
        let page = doc.pages.get(0).unwrap().id;
        let at = doc.find_shape(Owner::Page(page), id).unwrap();
        let master = doc.shape(&at).and_then(|held| held.master).unwrap();
        let slot = doc.masters.iter().position(|held| held.id == master).unwrap();
        if let Some(held) = doc.masters.get_mut(slot) {
            let held = Arc::make_mut(held);
            let pairs = held.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { guid.to_owned() } else { value.to_owned() }));
            held.raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
        }
        Ok(())
    })
    .unwrap();
}

/// The place of the end `name` of the shape `id` on the page, and whether the shape is glued.
fn end(d: &Dropped, id: u32, name: &str) -> (Point, bool) {
    let doc = d.s.document().unwrap();
    let (res, worked) = (Resolver::new(doc), Worked::new(doc));
    let page = doc.pages.get(0).unwrap().id;
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    let number = |cell: String| worked.number_at(&res, &sheet, &CellAddr::direct(&cell)).unwrap();
    let glued = doc.page(page).unwrap().connects.iter().any(|row| row.from_sheet == id);
    (Point::new(number(format!("{name}X")), number(format!("{name}Y"))), glued)
}

/// Why the begin of the line `line` is not on connection point `n` (from 0) of the dropped shape, or `None` where it is.
fn off_point(d: &Dropped, line: u32, n: usize, what: &str) -> Option<String> {
    let (x, y) = points(d)[n];
    let want = d.to_page() * Point::new(x, y);
    let (got, glued) = end(d, line, "Begin");
    (!(glued && got.distance(want) < 2.0e-3)).then(|| format!("{what}: the line begins at {got:?}, the point is at {want:?}, glued {glued}"))
}

#[test]
fn every_figure_has_the_corners_and_arcs_of_the_connection_points_page() {
    let mut wrong = Vec::new();
    for figure in &FIGURES {
        for units in ["metric", "us"] {
            let d = drop_units(figure.id, units);
            let (w, h, _) = frame(&d);
            let aspect = if h.abs() < 1e-9 { 1.0 } else { w / h };
            let pieces = d.pieces();
            let what = format!("{} {units}", figure.id);
            let mut places: Vec<(f64, f64)> = figure.outline.to_vec();
            for &(cx, cy, r) in figure.circles {
                let ry = r * aspect;
                places.extend([(cx - r, cy), (cx + r, cy), (cx, cy - ry), (cx, cy + ry)]);
            }
            for place in places {
                let off = apart(&pieces, place, w, h);
                if off > CORNER {
                    wrong.push(format!("{what}: {place:?} is {off:.4} of the longer side off"));
                }
            }
            for &place in figure.clear {
                let on_line = pieces.iter().filter(|piece| piece.lined).map(|piece| piece_apart(piece, place, w, h)).fold(f64::INFINITY, f64::min);
                if on_line <= CLEAR {
                    wrong.push(format!("{what}: a line passes the clear place {place:?}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} corners, arcs or clear places are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_connection_point_stands_on_its_figure_or_in_it() {
    let mut wrong = Vec::new();
    for figure in &FIGURES {
        for units in ["metric", "us"] {
            let d = drop_units(figure.id, units);
            let (w, h, _) = frame(&d);
            let pieces = d.pieces();
            for (n, place) in points(&d).into_iter().enumerate() {
                let on = apart(&pieces, place, w, h) <= POINT;
                let in_it = pieces.iter().any(|piece| inside(piece, place));
                if !on && !in_it {
                    wrong.push(format!("{} {units} point {} at {place:?}", figure.id, n + 1));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} connection points stand off their figure:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_members_hold_the_words_of_the_table_and_no_others() {
    let mut wrong = Vec::new();
    for figure in &FIGURES {
        for units in ["metric", "us"] {
            let d = drop_units(figure.id, units);
            let got = stated_words(&d);
            let want: Vec<&str> = figure.words.iter().map(|(words, _, _)| *words).collect();
            let names: Vec<&str> = got.iter().map(|(words, _, _)| words.as_str()).collect();
            if names != want {
                wrong.push(format!("{} {units}: members hold {names:?}, the table says {want:?}", figure.id));
                continue;
            }
            for ((_, want_x, want_y), (words, x, y)) in figure.words.iter().zip(&got) {
                if (x - want_x).abs() > WORD_NEAR || (y - want_y).abs() > WORD_NEAR {
                    wrong.push(format!("{} {units}: {words:?} has its middle at ({x:.3}, {y:.3}), not ({want_x:.3}, {want_y:.3})", figure.id));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} member words are wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_line_glued_to_each_connection_point_ends_there() {
    let mut wrong = Vec::new();
    for figure in &FIGURES {
        for units in ["metric", "us"] {
            let mut d = drop_units(figure.id, units);
            let id = d.id;
            for n in 0..points(&d).len() {
                let what = format!("{} {units} point {}", figure.id, n + 1);
                let added = d.command("connector.add", json!({ "page": 1, "from": { "id": id, "point": n }, "to": { "x": AWAY.0, "y": AWAY.1 } }));
                let Some(line) = added["id"].as_u64() else {
                    wrong.push(format!("{what}: no line is added: {added}"));
                    continue;
                };
                let line = u32::try_from(line).unwrap();
                wrong.extend(off_point(&d, line, n, &what));
            }
        }
    }
    assert!(wrong.is_empty(), "{} glued lines end elsewhere:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_figure_is_the_same_after_a_save_in_each_format() {
    let mut wrong = Vec::new();
    for figure in &FIGURES {
        for units in ["metric", "us"] {
            for name in ["a.vsdx", "a.odg", "a.diacraft"] {
                let what = format!("{} {units} {name}", figure.id);
                let dir = Dir::new();
                let mut made = drop_units(figure.id, units);
                let path = dir.path(name);
                run(&mut made.s, "file.save_as", json!({ "path": path }));
                let mut s = Session::isolated();
                run(&mut s, "file.open", json!({ "path": path }));
                let Some(id) = s.document().unwrap().pages.get(0).and_then(|page| page.shapes.get(0)).map(|shape| shape.id) else {
                    wrong.push(format!("{what}: no shape is read back"));
                    continue;
                };
                let again = Dropped { s, id };
                if let Some(diff) = drawing_diff(&made, &again) {
                    wrong.push(format!("{what}: the drawing differs: {diff}"));
                    continue;
                }
                let (w, h) = (made.number(None, "Width"), made.number(None, "Height"));
                if points(&made).len() != points(&again).len()
                    || points(&made).iter().zip(points(&again)).any(|(a, b)| (a.0 - b.0).abs() > 2.0e-3 || (a.1 - b.1).abs() > 2.0e-3)
                {
                    wrong.push(format!("{what}: the connection points moved: {:?} against {:?}", points(&made), points(&again)));
                }
                for &(cx, cy, r) in figure.circles {
                    let aspect = if h.abs() < 1e-9 { 1.0 } else { w / h };
                    let place = (cx, cy + r * aspect);
                    let off = apart(&again.pieces(), place, w, h);
                    if off > 2.0 * CORNER {
                        wrong.push(format!("{what}: the circle's top {place:?} is {off:.4} off after reading"));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} saved figures differ:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_drawing_of_the_earlier_release_opens_as_it_was_drawn() {
    let mut wrong = Vec::new();
    for figure in FIGURES.iter().filter(|figure| figure.changed) {
        for units in ["metric", "us"] {
            let what = format!("{} {units}", figure.id);
            let Some(old) = former_identities::rows().find(|(_, master)| *master == figure.id).map(|(guid, _)| guid.to_owned()) else {
                wrong.push(format!("{what}: no former identity is listed"));
                continue;
            };
            let mut made = drop_units(figure.id, units);
            let id = made.id;
            give_base_id(&mut made.s, id, &old);
            if base_id_of(&made.s, id) != old {
                wrong.push(format!("{what}: the master did not take {old}"));
                continue;
            }
            if former_identities::known(&old) != Some(figure.id) {
                wrong.push(format!("{what}: {old} is not known as the master"));
                continue;
            }
            let dir = Dir::new();
            let path = dir.path("old.diacraft");
            run(&mut made.s, "file.save_as", json!({ "path": path }));
            let mut s = Session::isolated();
            run(&mut s, "file.open", json!({ "path": path }));
            let Some(id) = s.document().unwrap().pages.get(0).and_then(|page| page.shapes.get(0)).map(|shape| shape.id) else {
                wrong.push(format!("{what}: no shape is read back"));
                continue;
            };
            if base_id_of(&s, id) != old {
                wrong.push(format!("{what}: the file holds {} in place of {old}", base_id_of(&s, id)));
            }
            if let Some(diff) = drawing_diff(&made, &Dropped { s, id }) {
                wrong.push(format!("{what}: the figure changed: {diff}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{} drawings of 0.3.0 changed:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_drawing_that_0_3_0_saved_keeps_its_figures_and_their_identities() {
    let dir = Dir::new();
    let path = dir.path("released.diacraft");
    std::fs::write(&path, RELEASED).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    let mut opened = Dropped { s, id: 0 };
    let mut wrong = Vec::new();
    for (at, master) in RELEASED_MASTERS.iter().enumerate() {
        opened.id = u32::try_from(at + 1).unwrap();
        let old = base_id_of(&opened.s, opened.id);
        if former_identities::known(&old) != Some(*master) {
            wrong.push(format!("{master}: {old}, which the release wrote, is not known as the master"));
        }
        if drawing_diff(&opened, &drop_units(master, "metric")).is_none() {
            wrong.push(format!("{master}: the drawing of the release draws the new figure"));
        }
    }
    assert!(wrong.is_empty(), "{} drawings of 0.3.0 changed:\n{}", wrong.len(), wrong.join("\n"));
}
