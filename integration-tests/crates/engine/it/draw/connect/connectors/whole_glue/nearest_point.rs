//! Where a line from a shape far off and level with a master ends on it: at the connection point that is nearest to that shape, where one is nearest, and on the
//! outline of a master with none and of a joint across the way that the line runs through it. The masters have points by their corners beside those at the middles of their sides,
//! points that face a way, and points in their middle.

use std::collections::BTreeMap;

use diacraft_doc::{CellAddr, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::{connection_points, shape_corners};
use diacraft_engine::stencil::find_stencil;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::run;

const MM: f64 = 1.0 / 25.4;

/// Half the width of the square at the other end of the line, and the way from its middle to the master's box, in inches.
const HALF: f64 = 10.0 * MM;
const AWAY: f64 = 150.0 * MM;

/// Where the master's pin stands on the page.
const AT: P = (20.0, 20.0);

/// Two points whose ways to the square differ by less than this are as near, two nearer each other than it are at one place, and an end this near to a point stands on it.
const SAME: f64 = 1.0e-5;

/// The sides of a master that the square stands on, each with the way there from the master.
const SIDES: [(&str, P); 4] = [("right", (1.0, 0.0)), ("top", (0.0, 1.0)), ("left", (-1.0, 0.0)), ("bottom", (0.0, -1.0))];

/// Ends on masters of many stencils.
const ENDS: &str = include_str!("nearest_point/ends.tsv");

/// The joints whose points all stand in the middle and face left, right and up: a level line runs through them there, and an upright one ends on their outline.
const JOINTS: [&str; 6] = [
    "pe-valves-fittings.screwed-joints",
    "pe-valves-fittings.sleeve-joint",
    "pe-valves-fittings.socket-weld",
    "pe-valves-fittings.socket-with-spigot",
    "pe-valves-fittings.soldered-solvent",
    "pe-valves-fittings.swivel-joint",
];

/// Ends that belong elsewhere than at the nearest point, on the outline or at another point: no test holds them.
const ELSEWHERE: &str = include_str!("nearest_point/elsewhere.tsv");

/// A new metric page with one shape of `master` of `stencil`.
struct Dropped {
    s: Session,
    id: u32,
    /// The lower left and the upper right corner of its box.
    lo: P,
    hi: P,
}

type P = (f64, f64);

impl Dropped {
    fn new(stencil: &str, master: &str) -> Dropped {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({"units": "metric"}));
        run(&mut s, "page.auto_size", json!({"on": false}));
        let id = id_of(&run(&mut s, "shape.drop", json!({"stencil": stencil, "master": master, "page": 1, "x": AT.0, "y": AT.1})));
        let corners = shape_corners(doc(&s), 1, id).unwrap();
        let (lo, hi) = corners
            .iter()
            .fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(lo, hi), c| ((lo.0.min(c.0), lo.1.min(c.1)), (hi.0.max(c.0), hi.1.max(c.1))));
        Dropped { s, id, lo, hi }
    }

    /// Whether the shape has a begin and an end.
    fn is_a_line(&self) -> bool {
        let sheet = SheetRef::Shape(doc(&self.s).find_shape(Owner::Page(1), self.id).unwrap());
        Resolver::new(doc(&self.s))
            .resolve(&sheet, &CellAddr::direct("BeginX"))
            .is_some_and(|found| found.value.cell.is_some() || found.formula.cell.is_some())
    }

    /// The middle of a square that stands on the side of the shape that `way` goes to.
    fn square(&self, way: P) -> P {
        let place = |way: f64, at: f64, lo: f64, hi: f64| if way == 0.0 { at } else { (if way > 0.0 { hi } else { lo }) + way * AWAY };
        (place(way.0, AT.0, self.lo.0, self.hi.0), place(way.1, AT.1, self.lo.1, self.hi.1))
    }

    /// The end on the shape of a line from a square on the side that `way` goes to.
    fn end(&mut self, way: P) -> P {
        let at = self.square(way);
        let s = &mut self.s;
        let from = id_of(&run(s, "shape.drop", json!({"stencil": "basic", "master": "rectangle", "page": 1, "x": at.0, "y": at.1})));
        run(s, "shape.size", json!({"page": 1, "ids": [from], "width": 2.0 * HALF, "height": 2.0 * HALF}));
        let line = id_of(&run(s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": self.id}})));
        (num(doc(s), line, "EndX"), num(doc(s), line, "EndY"))
    }

    /// The one place of the shape's connection points nearest the middle of the square's side that faces the shape. `None` where two places are as near; points at one place are one.
    fn nearest(&self, way: P) -> Option<P> {
        let square = self.square(way);
        let from = (square.0 - way.0 * HALF, square.1 - way.1 * HALF);
        let points: Vec<P> = connection_points(doc(&self.s), 1, self.id).iter().map(|p| (p.x, p.y)).collect();
        let at = *points.iter().min_by(|p, q| apart(**p, from).total_cmp(&apart(**q, from)))?;
        points.iter().all(|p| apart(*p, at) < SAME || apart(*p, from) > apart(at, from) + SAME).then_some(at)
    }

    /// The place at the shares `share` of the shape's box.
    fn at_share(&self, share: P) -> P {
        (self.lo.0 + share.0 * (self.hi.0 - self.lo.0), self.lo.1 + share.1 * (self.hi.1 - self.lo.1))
    }

    /// `at` as shares of the shape's box.
    fn share_of(&self, at: P) -> P {
        ((at.0 - self.lo.0) / (self.hi.0 - self.lo.0), (at.1 - self.lo.1) / (self.hi.1 - self.lo.1))
    }
}

fn apart(p: P, q: P) -> f64 {
    (p.0 - q.0).hypot(p.1 - q.1)
}

/// Every master of `stencil` with a square on each of its four sides: the end stands at the point nearest the square, but for an upright line to one of [`JOINTS`] and the ends in [`ELSEWHERE`].
/// `least` is how many ends with one nearest point there are at the least.
#[track_caller]
fn ends_are_at_the_nearest_point(stencil: &str, least: usize) {
    let elsewhere: Vec<Vec<&str>> = ELSEWHERE.lines().map(|line| line.split('\t').collect()).collect();
    let (mut asked, mut wrong) = (0, Vec::new());
    for master in find_stencil(stencil).unwrap().masters() {
        let mut shape = Dropped::new(stencil, master.id);
        if shape.is_a_line() {
            continue;
        }
        for (side, way) in SIDES {
            if (way.0 == 0.0 && JOINTS.contains(&master.id)) || elsewhere.iter().any(|end| end[..] == [stencil, master.id, side]) {
                continue;
            }
            let Some(want) = shape.nearest(way) else { continue };
            let end = shape.end(way);
            asked += 1;
            if apart(end, want) > SAME {
                wrong.push(format!(
                    "{}, from the {side}: the end is at {:.3?} of the box, want {:.3?}",
                    master.id,
                    shape.share_of(end),
                    shape.share_of(want)
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {asked} ends of {stencil}:\n{}", wrong.len(), wrong.join("\n"));
    assert!(asked >= least, "{asked} ends of {stencil} have one nearest point, want {least}");
}

#[test]
fn every_basic_shape_takes_a_level_line_at_its_nearest_point() {
    ends_are_at_the_nearest_point("basic", 190);
}

#[test]
fn every_valve_and_every_joint_takes_a_level_line_at_its_nearest_point() {
    ends_are_at_the_nearest_point("pe-valves-fittings", 128);
}

#[test]
fn an_upright_line_ends_on_the_outline_of_a_joint_that_no_line_runs_through_upright() {
    for master in JOINTS {
        let mut shape = Dropped::new("pe-valves-fittings", master);
        for (side, way) in SIDES.into_iter().filter(|(_, way)| way.0 == 0.0) {
            let end = shape.end(way);
            let share = shape.share_of(end);
            assert!((share.0 - 0.5).abs() < SAME && (share.1 - 0.5) * way.1 > 0.25, "{master}, from the {side}: {share:?}");
        }
    }
}

/// Each end of the table stands within 0.3 mm of its place there.
#[test]
fn lines_level_with_masters_of_many_stencils_end_where_the_table_has_them() {
    let mut masters: BTreeMap<(&str, &str), Vec<(&str, P)>> = BTreeMap::new();
    for line in ENDS.lines().filter(|line| !line.starts_with('#')) {
        let cells: Vec<&str> = line.split('\t').collect();
        let [stencil, master, side, x, y] = cells[..] else { panic!("{line}") };
        masters.entry((stencil, master)).or_default().push((side, (x.parse().unwrap(), y.parse().unwrap())));
    }
    let (mut asked, mut wrong) = (0, Vec::new());
    for ((stencil, master), ends) in masters {
        let mut shape = Dropped::new(stencil, master);
        for (side, share) in ends {
            let (_, way) = *SIDES.iter().find(|(name, _)| *name == side).unwrap();
            let (want, end) = (shape.at_share(share), shape.end(way));
            asked += 1;
            if apart(end, want) > 0.3 * MM {
                wrong.push(format!("{master}, from the {side}: the end is at {:.3?} of the box, want {share:.3?}", shape.share_of(end)));
            }
        }
    }
    assert!(wrong.is_empty(), "{} of {asked} ends of the table:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(asked, 264);
}
