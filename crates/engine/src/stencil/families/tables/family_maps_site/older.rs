//! **The figures of the older parking file**: its curbs, islands and driveways are thin lines with no fill,
//! no stripe, no grass and no hatching. Each is an open line but the outline of its second centre island. The corners follow the field Radius as on the current
//! masters.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, Value};

use super::radii::{FACTOR, K, Picture, curb_paths, curb_points, intersection_points, intersection_rows, island_box, rad_row, road_edges};
use crate::stencil::family_general::figure::{Path, f};
use crate::stencil::{Units, number_text, put};

/// The weight of the older file's lines, in points.
const WEIGHT: f64 = 0.24;

/// The masters of the older file that are drawn here.
const THIN: [&str; 10] = [
    "center-island-1",
    "center-island-2",
    "end-island-1",
    "end-island-2",
    "corner-curb-1",
    "corner-curb-2",
    "curb-with-ramp",
    "intersection",
    "driveway-beveled",
    "driveway-rounded",
];

/// The figure of the older master `name`, where it is one of the thin ones.
pub(super) fn picture(name: &str, units: Units) -> Option<Picture> {
    Some(match name {
        "center-island-1" => center_island_1(),
        "center-island-2" => center_island_2(),
        "end-island-1" => end_island_1(),
        "end-island-2" => end_island_2(),
        "corner-curb-1" => (vec![rad_row()], vec![curb_paths("User.Curb", "User.In").0], curb_points()),
        "corner-curb-2" => corner_curb_2(),
        "curb-with-ramp" => curb_with_ramp(),
        "intersection" => (intersection_rows(), road_edges(""), intersection_points()),
        "driveway-beveled" => driveway_beveled(units),
        "driveway-rounded" => driveway_rounded(),
        _ => return None,
    })
}

/// Gives the older master `name` the thin line of its file.
pub(super) fn thin(name: &str, shape: &mut Shape) {
    if THIN.contains(&name) {
        let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
        put(cells, "LineWeight", Cell::constant(Value::from_text(&number_text(WEIGHT / 72.0))).with_unit("PT"));
    }
}

/// Up the left side, round, along the top, round and down the right side: open below.
fn center_island_1() -> Picture {
    opened(super::radii::center_island_1())
}

/// The box with four round corners.
fn center_island_2() -> Picture {
    let mut rows = vec![rad_row()];
    rows.extend(island_box(true));
    (rows, vec![super::radii::round_box("").open()], Vec::new())
}

/// Up the left side, round and along the upper side; no slanted edge.
fn end_island_1() -> Picture {
    opened(super::radii::end_island_1())
}

/// Up, round, along the upper side, round and down: open below.
fn end_island_2() -> Picture {
    opened(super::radii::end_island_2())
}

/// The two edges at the road alone: they reach out of the box above and below it.
fn corner_curb_2() -> Picture {
    let max_w = "MAX(Width,User.Rad)";
    let upper = Path::from(f("0"), f("Height+User.Rad"))
        .arc((f("User.Rad"), f("Height")), (f(format!("User.Rad*{K}")), f(format!("Height+User.Rad*{K}"))), f("1"))
        .line(f(max_w), f("Height"))
        .open();
    let lower = Path::from(f("0"), f("-(User.Rad)"))
        .arc((f("User.Rad"), f("0")), (f(format!("User.Rad*{K}")), f(format!("-(User.Rad*{K})"))), f("1"))
        .line(f(max_w), f("0"))
        .open();
    (vec![rad_row()], vec![upper, lower], Vec::new())
}

/// The edge at the road, straight between the two feet of the ramp, and the ramp on its inner side.
fn curb_with_ramp() -> Picture {
    let mut rows = vec![rad_row()];
    rows.extend(ramp_rows());
    let (before, foot_x, foot_y) = ("MAX(User.Rad,User.FootY)", "User.FootX", "User.FootY");
    let edge = Path::from(f("0"), f(format!("MAX(Height,{before})")))
        .line(f("0"), f(before))
        .arc((f(foot_x), f(foot_y)), (f("User.ViaX"), f("User.ViaY")), f("1"))
        .line(f(foot_y), f(foot_x))
        .arc((f(before), f("0")), (f("User.ViaY"), f("User.ViaX")), f("1"))
        .line(f(format!("MAX(Width,{before})")), f("0"))
        .open();
    let joined = Path::from(f(foot_x), f(foot_y))
        .line(f("User.RampX"), f("User.RampY"))
        .line(f("User.RampY"), f("User.RampX"))
        .line(f(foot_y), f(foot_x))
        .open();
    let first = Path::from(f("User.RampX"), f("User.RampY")).line(f("User.ShortX"), f("User.ShortY")).open();
    let second = Path::from(f("User.RampY"), f("User.RampX")).line(f("User.ShortY"), f("User.ShortX")).open();
    (rows, vec![edge, joined, first, second], curb_points())
}

/// The ramp of the older curb. Its inner corners stand a fixed way from the middle of the bend; a line goes from each to its foot on the edge at the road, along
/// (0.892, 0.452), and a short one at 45 degrees to the straight piece between the two feet. `User.Long` is the angle of a foot on the bend; with a small radius the
/// foot stands on the straight leg instead.
fn ramp_rows() -> Vec<(&'static str, String)> {
    let leg = "User.RampY-User.RampX*0.506726>=User.Rad";
    let long = "ASIN(0.452)+ASIN(MIN(1,MAX(-1,0.44-(User.RampY*0.892-User.RampX*0.452)/MAX(User.Rad,1 mm))))";
    vec![
        ("RampX", format!("User.Rad*{K}+773 mm*{FACTOR}")),
        ("RampY", format!("User.Rad*{K}+1483 mm*{FACTOR}")),
        ("Long", long.to_owned()),
        ("FootX", format!("IF({leg},0 mm,User.Rad*(1-COS(User.Long)))")),
        ("FootY", format!("IF({leg},User.RampY-User.RampX*0.506726,User.Rad*(1-SIN(User.Long)))")),
        ("ViaX", format!("IF({leg},0 mm,User.Rad*(1-COS(User.Long*0.5)))")),
        ("ViaY", format!("IF({leg},User.FootY,User.Rad*(1-SIN(User.Long*0.5)))")),
        ("ShortX", "(User.RampX-User.RampY+User.FootX+User.FootY)*0.5".to_owned()),
        ("ShortY", "(User.RampY-User.RampX+User.FootX+User.FootY)*0.5".to_owned()),
    ]
}

/// Two open lines that widen at the road, the upper side: by the parallel distance on each side, over the perpendicular distance.
fn driveway_beveled(units: Units) -> Picture {
    let parallel = if units == Units::Us { "2 ft" } else { "600 mm" };
    let rows = vec![("Wider", format!("{parallel}*{FACTOR}")), ("Flare", format!("1200 mm*{FACTOR}")), ("Top", "MAX(Height,User.Flare)".to_owned())];
    let (wider, flare, top) = ("User.Wider", "User.Flare", "User.Top");
    let left = Path::from(f(format!("-({wider})")), f(top)).line(f("0"), f(format!("{top}-{flare}"))).line(f("0"), f("0")).open();
    let right = Path::from(f(format!("Width+{wider}")), f(top)).line(f("Width"), f(format!("{top}-{flare}"))).line(f("Width"), f("0")).open();
    (rows, vec![left, right], Vec::new())
}

/// The same with an arc of the field Radius at the road.
fn driveway_rounded() -> Picture {
    let rows = vec![rad_row(), ("Top", "MAX(Height,User.Rad)".to_owned())];
    let (top, rad) = ("User.Top", "User.Rad");
    let left = Path::from(f(format!("-({rad})")), f(top))
        .arc((f("0"), f(format!("{top}-{rad}"))), (f(format!("-({rad}*{K})")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f("0"), f("0"))
        .open();
    let right = Path::from(f("Width"), f("0"))
        .line(f("Width"), f(format!("{top}-{rad}")))
        .arc((f(format!("Width+{rad}")), f(top)), (f(format!("Width+{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .open();
    let points = vec![
        ("Width+User.Rad".to_owned(), "User.Top".to_owned()),
        ("-User.Rad".to_owned(), "User.Top".to_owned()),
        ("0".to_owned(), "0".to_owned()),
        ("Width".to_owned(), "0".to_owned()),
    ];
    (rows, vec![left, right], points)
}

/// The current figure without its last row: an outline that no longer comes back to its first place.
fn opened((rows, paths, points): Picture) -> Picture {
    let paths = paths.into_iter().map(|mut path| {
        path.segs.pop();
        path.open()
    });
    (rows, paths.collect(), points)
}
