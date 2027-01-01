//! **The corners of curbs, islands and roads follow their field Radius**: the drawn edges, the `User` rows that
//! hold their lengths and the places of the connection points of the Parking and Roads masters of both stencils.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Shape, Sheet};

use crate::stencil::MASTER_SHAPE_ID;
use crate::stencil::build::put_row_cell;
use crate::stencil::family_general::figure::{E, Path, Seg, f, geometry};
use crate::stencil::{MasterSpec, Units, put};

/// One less the cosine of 45 degrees.
pub(super) const K: &str = "0.292893219";
/// The factor a drop beyond the range of eight of the page's drawing scale wrote, else 1.
pub(super) const FACTOR: &str = "IF(DropOnPageScale>0,DropOnPageScale,1)";

pub(super) type Picture = (Vec<(&'static str, String)>, Vec<Path>, Vec<(String, String)>);

/// Puts the radius-driven geometry, `User` rows and connection points of master `spec` on `shape`.
pub(super) fn show(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((stencil, name)) = spec.id.split_once('.') else { return };
    // The older file draws its curbs, islands and driveways in its own way.
    let older = (stencil == "parking-roads-classic").then(|| super::older::picture(name, units)).flatten();
    let (rows, paths, mut points) = older.unwrap_or_else(|| current(name));
    if paths.is_empty() {
        return;
    }
    // The older file counts the upper point of these curbs first.
    if stencil == "parking-roads-classic" && matches!(name, "corner-curb-1" | "curb-with-ramp") {
        points.reverse();
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    write_users(sheet, &rows);
    sheet.remove_sections(|section| section.name.as_str() == "Geometry");
    for section in geometry(&paths) {
        sheet.push_section(section);
    }
    write_points(sheet, &points);
    if name == "intersection" {
        write_reach_handle(sheet);
    }
}

/// The figure of the current master `name`; none, with no path, for a master whose figure the tables hold.
fn current(name: &str) -> Picture {
    match name {
        "corner-curb-1" => corner_curb_1(),
        "corner-curb-2" => corner_curb_2(),
        "corner-curb-3" => corner_curb_3(),
        "curb-with-ramp" => curb_with_ramp(),
        "center-island-1" => center_island_1(),
        "center-island-2" => center_island_2(),
        "end-island-1" => end_island_1(),
        "end-island-2" => end_island_2(),
        "wrap-around-island" => wrap_around_island(),
        "curved-road" => curved_road(),
        "intersection" => intersection(),
        _ => Picture::default(),
    }
}

fn write_reach_handle(sheet: &mut Sheet) {
    for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Control") {
        let section = Arc::make_mut(section);
        for row in section.rows.iter_mut() {
            if row.name.as_deref() == Some("Row_2") {
                let row = Arc::make_mut(row);
                put_row_cell(row, "Y", Cell::with_formula("Height+User.Reach", None).with_unit("IN"));
            }
        }
    }
}

/// Puts the edges at the road of the four corners of the intersection, for the stripe of the group's members.
pub(super) fn road_edges(lead: &str) -> Vec<Path> {
    let reach = format!("{lead}User.Reach");
    let rad = format!("{lead}User.Rad");
    let mut edges = Vec::new();
    for (right, up) in [(true, true), (true, false), (false, false), (false, true)] {
        let place = |u: &str, v: &str| corner_place(u, v, right, up);
        let start = place("0", &reach);
        let down = place("0", &rad);
        let across = place(&rad, "0");
        let via = place(&format!("{rad}*{K}"), &format!("{rad}*{K}"));
        let end = place(&reach, "0");
        edges.push(Path::from(start.0.clone(), start.1.clone()).line(down.0, down.1).arc(across, via, f("1")).line(end.0, end.1).open());
    }
    edges
}

/// The path along the edge of a corner curb at the road, for its stripe: down the left side, round the corner and along the lower side.
pub(super) fn curb_edge() -> Path {
    let lead = format!("Sheet.{MASTER_SHAPE_ID}!");
    let rad = format!("{lead}User.Rad");
    let max_w = format!("MAX(Width,{rad})");
    let max_h = format!("MAX(Height,{rad})");
    Path::from(f("0"), f(max_h.as_str()))
        .line(f("0"), f(rad.as_str()))
        .arc((f(rad.as_str()), f("0")), (f(format!("{rad}*{K}")), f(format!("{rad}*{K}"))), f("1"))
        .line(f(max_w.as_str()), f("0"))
        .open()
}

fn corner_place(u: &str, v: &str, right: bool, up: bool) -> (E, E) {
    let x = if right { format!("Width+{u}") } else { format!("-({u})") };
    let y = if up { format!("Height+{v}") } else { format!("-({v})") };
    (f(x), f(y))
}

pub(super) fn write_users(sheet: &mut Sheet, rows: &[(&'static str, String)]) {
    if rows.is_empty() {
        return;
    }
    let at = match sheet.sections.iter().position(|section| section.name.as_str() == "User" && section.ix.is_none()) {
        Some(at) => at,
        None => sheet.insert_section(usize::MAX, Arc::new(Section::new("User", None))),
    };
    let Some(section) = sheet.sections.get_mut(at).map(Arc::make_mut) else { return };
    for (name, formula) in rows {
        let mut row = Row { name: Some(Arc::from(*name)), ..Row::default() };
        put(&mut row.cells, "Value", Cell::with_formula(formula.as_str(), None));
        let row = Arc::new(row);
        match section.rows.iter().position(|held| held.name.as_deref() == Some(*name)) {
            Some(found) => {
                if let Some(kept) = section.rows.get_mut(found) {
                    *kept = row;
                }
            }
            None => section.append_row(row),
        }
    }
}

pub(super) fn write_points(sheet: &mut Sheet, points: &[(String, String)]) {
    if points.is_empty() {
        return;
    }
    for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Connection") {
        let section = Arc::make_mut(section);
        for (row, (x, y)) in section.rows.iter_mut().zip(points.iter()) {
            let row = Arc::make_mut(row);
            put_row_cell(row, "X", Cell::with_formula(x.as_str(), None).with_unit("IN"));
            put_row_cell(row, "Y", Cell::with_formula(y.as_str(), None).with_unit("IN"));
        }
    }
}

pub(super) fn rad_row() -> (&'static str, String) {
    ("Rad", format!("MAX(0,Prop.Radius)*{FACTOR}"))
}

fn curb_rows() -> Vec<(&'static str, String)> {
    vec![rad_row(), ("Curb", format!("1966 mm*{FACTOR}")), ("In", "MAX(0,User.Rad-User.Curb)".to_owned())]
}

fn corner_curb_1() -> Picture {
    (curb_rows(), vec![curb_band().unlined()], curb_points())
}

/// The two points of a curb: the end of its edge at the road on the lower side, and the one on the left side.
pub(super) fn curb_points() -> Vec<(String, String)> {
    vec![("MAX(Width,User.Rad)".to_owned(), "0".to_owned()), ("0".to_owned(), "MAX(Height,User.Rad)".to_owned())]
}

/// The band of a curb, closed across both ends: the edge at the road from the upper end to the right one, then the inner edge back.
fn curb_band() -> Path {
    let (max_w, max_h) = ("MAX(Width,User.Rad)", "MAX(Height,User.Rad)");
    let (curb, inside) = ("User.Curb", "User.In");
    let corner = format!("{curb}+{inside}");
    let via = format!("{curb}+{inside}*{K}");
    Path::from(f("0"), f(max_h))
        .line(f("0"), f("User.Rad"))
        .arc((f("User.Rad"), f("0")), (f(format!("User.Rad*{K}")), f(format!("User.Rad*{K}"))), f("1"))
        .line(f(max_w), f("0"))
        .line(f(max_w), f(curb))
        .line(f(&corner), f(curb))
        .arc((f(curb), f(&corner)), (f(&via), f(&via)), f("1"))
        .line(f(curb), f(max_h))
        .line(f("0"), f(max_h))
}

fn corner_curb_2() -> Picture {
    let (outer, inner) = curb_paths("User.Curb", "User.In");
    let narrow = format!("610 mm*{FACTOR}");
    let narrow_in = format!("MAX(0,User.Rad-610 mm*{FACTOR})");
    let third = inner_curb(&narrow, &narrow_in);
    (curb_rows(), vec![outer, inner, third], Vec::new())
}

fn corner_curb_3() -> Picture {
    let rows = vec![rad_row(), ("Curb", format!("1966 mm*{FACTOR}")), ("Out", "User.Rad+User.Curb".to_owned())];
    let (rad, curb, out) = ("User.Rad", "User.Curb", "User.Out");
    let max_w = format!("MAX(Width,{rad})");
    let max_h = format!("MAX(Height,{rad})");
    let path = Path::from(f("0"), f(max_h.as_str()))
        .line(f("0"), f(rad))
        .arc((f(rad), f("0")), (f(format!("{rad}*{K}")), f(format!("{rad}*{K}"))), f("1"))
        .line(f(max_w.as_str()), f("0"))
        .line(f(max_w.as_str()), f(format!("-{curb}")))
        .line(f(rad), f(format!("-{curb}")))
        .arc((f(format!("-{curb}")), f(rad)), (f(format!("{out}*{K}-{curb}")), f(format!("{out}*{K}-{curb}"))), f("1"))
        .line(f(format!("-{curb}")), f(max_h.as_str()))
        .line(f("0"), f(max_h.as_str()))
        .unlined();
    let points = vec![(max_w, "0".to_owned()), ("0".to_owned(), max_h)];
    (rows, vec![path], points)
}

pub(super) fn curb_paths(c: &str, inside: &str) -> (Path, Path) {
    let max_w = "MAX(Width,User.Rad)";
    let max_h = "MAX(Height,User.Rad)";
    let outer = Path::from(f("0"), f(max_h))
        .line(f("0"), f("User.Rad"))
        .arc((f("User.Rad"), f("0")), (f(format!("User.Rad*{K}")), f(format!("User.Rad*{K}"))), f("1"))
        .line(f(max_w), f("0"))
        .open();
    (outer, inner_curb(c, inside))
}

fn inner_curb(c: &str, inside: &str) -> Path {
    let max_w = "MAX(Width,User.Rad)";
    let max_h = "MAX(Height,User.Rad)";
    let corner = format!("{c}+{inside}");
    let via = format!("{c}+{inside}*{K}");
    Path::from(f(c), f(max_h)).line(f(c), f(&corner)).arc((f(&corner), f(c)), (f(&via), f(&via)), f("1")).line(f(max_w), f(c)).open()
}

fn curb_with_ramp() -> Picture {
    let mut rows = vec![rad_row(), ("Curb", format!("1968 mm*{FACTOR}")), ("In", "MAX(0,User.Rad-User.Curb)".to_owned())];
    rows.extend(ramp_rows());
    let joined = Path::from(f("User.LongX"), f("User.LongY"))
        .line(f("User.RampX"), f("User.RampY"))
        .line(f("User.RampY"), f("User.RampX"))
        .line(f("User.LongY"), f("User.LongX"))
        .open();
    let first = Path::from(f("User.RampX"), f("User.RampY")).line(f("User.ShortX"), f("User.ShortY")).open();
    let second = Path::from(f("User.RampY"), f("User.RampX")).line(f("User.ShortY"), f("User.ShortX")).open();
    (rows, vec![curb_band().unlined(), joined, first, second, ramp_edge()], curb_points())
}

/// The thin line of the curb with the ramp: across the right end, along the inner edge and across the upper end.
fn ramp_edge() -> Path {
    let (max_w, max_h) = ("MAX(Width,User.Rad)", "MAX(Height,User.Rad)");
    let (curb, inside) = ("User.Curb", "User.In");
    let corner = format!("{curb}+{inside}");
    let via = format!("{curb}+{inside}*{K}");
    Path::from(f(max_w), f("0"))
        .line(f(max_w), f(curb))
        .line(f(&corner), f(curb))
        .arc((f(curb), f(&corner)), (f(&via), f(&via)), f("1"))
        .line(f(curb), f(max_h))
        .line(f("0"), f(max_h))
        .open()
}

/// The ramp across the bend of a curb. Its two inner corners stand a fixed way from the middle of the bend, at (`User.RampX`, `User.RampY`) and with the two swapped. From each, a short line goes at 45
/// degrees and a longer one that flares out, both to the edge at the road: on its bend (`User.Short` and `User.Long` are the angles there), or on its straight leg where the radius is small.
fn ramp_rows() -> Vec<(&'static str, String)> {
    // Whether a line reaches the left leg above the bend.
    let long_leg = "User.RampY-User.RampX*0.376068>=User.Rad";
    let short_leg = "User.RampY-User.RampX>=User.Rad";
    // The longer line goes along (0.936, 0.352), a direction of length 1.
    let long = "ASIN(0.352)+ASIN(MIN(1,MAX(-1,0.584-(User.RampY*0.936-User.RampX*0.352)/MAX(User.Rad,1 mm))))";
    vec![
        ("RampX", format!("User.Rad*{K}+669 mm*{FACTOR}")),
        ("RampY", format!("User.Rad*{K}+1504 mm*{FACTOR}")),
        ("Long", long.to_owned()),
        ("LongX", format!("IF({long_leg},0 mm,User.Rad*(1-COS(User.Long)))")),
        ("LongY", format!("IF({long_leg},User.RampY-User.RampX*0.376068,User.Rad*(1-SIN(User.Long)))")),
        ("Short", "ACOS(MIN(1,(User.RampY-User.RampX)*0.707106781/MAX(User.Rad,1 mm)))-45 deg".to_owned()),
        ("ShortX", format!("IF({short_leg},0 mm,User.Rad*(1-COS(User.Short)))")),
        ("ShortY", format!("IF({short_leg},User.RampY-User.RampX,User.Rad*(1-SIN(User.Short)))")),
    ]
}

/// The box of an island, which reaches beyond its shape's where the radius is large.
pub(super) fn island_box(second: bool) -> [(&'static str, String); 3] {
    [
        ("Left", "MIN(0,Width*0.5-User.Rad)".to_owned()),
        ("Right", "MAX(Width,Width*0.5+User.Rad)".to_owned()),
        ("Top", if second { "MAX(Height,2*User.Rad)" } else { "MAX(Height,User.Rad)" }.to_owned()),
    ]
}

/// Strokes of grass, hidden where the island has none. `lead` names the shape in the formulas of a member of it, and is empty for the shape itself.
pub(super) fn grass(lead: &str) -> Path {
    let mut path = Path::from(f("Width*0.3"), f("Height*0.3")).open().hidden_when(format!("NOT({lead}User.Lawn)"));
    path.segs.extend([
        Seg::Line(f("Width*0.4"), f("Height*0.45")),
        Seg::Move(f("Width*0.6"), f("Height*0.55")),
        Seg::Line(f("Width*0.7"), f("Height*0.7")),
        Seg::Move(f("Width*0.5"), f("Height*0.2")),
        Seg::Line(f("Width*0.55"), f("Height*0.35")),
    ]);
    path
}

pub(super) fn center_island_1() -> Picture {
    let mut rows = vec![rad_row()];
    rows.extend(island_box(false));
    let points = vec![("0".to_owned(), "0".to_owned()), ("Width".to_owned(), "0".to_owned())];
    (rows, vec![island_outline("")], points)
}

/// The outline of Center island 1: the two upper corners round, the two lower ones square. `lead` is as for [`grass`].
pub(super) fn island_outline(lead: &str) -> Path {
    let [left, right, top, rad] = ["Left", "Right", "Top", "Rad"].map(|row| format!("{lead}User.{row}"));
    Path::from(f(&left), f("0"))
        .line(f(&left), f(format!("{top}-{rad}")))
        .arc((f(format!("{left}+{rad}")), f(&top)), (f(format!("{left}+{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(format!("{right}-{rad}")), f(&top))
        .arc((f(&right), f(format!("{top}-{rad}"))), (f(format!("{right}-{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(&right), f("0"))
        .line(f(&left), f("0"))
}

fn center_island_2() -> Picture {
    let mut rows = vec![rad_row()];
    rows.extend(island_box(true));
    (rows, vec![round_box("")], Vec::new())
}

/// The outline of Center island 2: its four corners round. `lead` is as for [`grass`].
pub(super) fn round_box(lead: &str) -> Path {
    let [left, right, top, rad] = ["Left", "Right", "Top", "Rad"].map(|row| format!("{lead}User.{row}"));
    Path::from(f(&left), f(&rad))
        .line(f(&left), f(format!("{top}-{rad}")))
        .arc((f(format!("{left}+{rad}")), f(&top)), (f(format!("{left}+{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(format!("{right}-{rad}")), f(&top))
        .arc((f(&right), f(format!("{top}-{rad}"))), (f(format!("{right}-{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(&right), f(&rad))
        .arc((f(format!("{right}-{rad}")), f("0")), (f(format!("{right}-{rad}*{K}")), f(format!("{rad}*{K}"))), f("1"))
        .line(f(format!("{left}+{rad}")), f("0"))
        .arc((f(&left), f(&rad)), (f(format!("{left}+{rad}*{K}")), f(format!("{rad}*{K}"))), f("1"))
}

fn end_rows(second: bool) -> Vec<(&'static str, String)> {
    vec![
        rad_row(),
        ("Top", "MAX(Height,User.Rad)".to_owned()),
        ("Right", if second { "MAX(Width,2*User.Rad)" } else { "MAX(Width,User.Rad)" }.to_owned()),
    ]
}

/// An island of three sides with one round corner: up the left side, round the corner, along the top and slanted back to where it began.
pub(super) fn end_island_1() -> Picture {
    let (right, top, rad) = ("User.Right", "User.Top", "User.Rad");
    let path = Path::from(f("0"), f("0"))
        .line(f("0"), f(format!("{top}-{rad}")))
        .arc((f(rad), f(top)), (f(format!("{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(right), f(top))
        .line(f("0"), f("0"));
    let points = vec![(right.to_owned(), top.to_owned())];
    (end_rows(false), vec![path], points)
}

pub(super) fn end_island_2() -> Picture {
    let (right, top, rad) = ("User.Right", "User.Top", "User.Rad");
    let path = Path::from(f("0"), f("0"))
        .line(f("0"), f(format!("{top}-{rad}")))
        .arc((f(rad), f(top)), (f(format!("{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(format!("{right}-{rad}")), f(top))
        .arc((f(right), f(format!("{top}-{rad}"))), (f(format!("{right}-{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(right), f("0"))
        .line(f("0"), f("0"));
    (end_rows(true), vec![path], Vec::new())
}

fn wrap_around_island() -> Picture {
    let rows = vec![
        rad_row(),
        ("Edge", "Width*0.14".to_owned()),
        ("Tip", "MAX(0,User.Rad-User.Edge)".to_owned()),
        ("Top", "MAX(Height,2*User.Rad)".to_owned()),
    ];
    let (w, top, rad, edge, tip) = ("Width", "User.Top", "User.Rad", "User.Edge", "User.Tip");
    let path = Path::from(f(tip), f("0"))
        .line(f(format!("{rad}-{edge}")), f("0"))
        .arc((f(format!("-{edge}")), f(rad)), (f(format!("{rad}*{K}-{edge}")), f(format!("{rad}*{K}"))), f("1"))
        .line(f(format!("-{edge}")), f(format!("{top}-{rad}")))
        .arc((f(format!("{rad}-{edge}")), f(top)), (f(format!("{rad}*{K}-{edge}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(format!("{w}+{edge}-{rad}")), f(top))
        .arc((f(format!("{w}+{edge}")), f(format!("{top}-{rad}"))), (f(format!("{w}+{edge}-{rad}*{K}")), f(format!("{top}-{rad}*{K}"))), f("1"))
        .line(f(format!("{w}+{edge}")), f(rad))
        .arc((f(format!("{w}+{edge}-{rad}")), f("0")), (f(format!("{w}+{edge}-{rad}*{K}")), f(format!("{rad}*{K}"))), f("1"))
        .line(f(format!("{w}-{tip}")), f("0"))
        .open();
    (rows, vec![path], Vec::new())
}

fn curved_road() -> Picture {
    let rows = vec![
        rad_row(),
        ("Road", format!("MAX(0,Prop.RoadWidth)*{FACTOR}")),
        ("Top", "MAX(Height,User.Rad)".to_owned()),
        ("Right", "User.Road+User.Rad+ABS(Width-User.Road-User.Rad)".to_owned()),
        ("Low", "User.Top-(User.Road+User.Rad+ABS(Height-User.Road-User.Rad))".to_owned()),
    ];
    // The band: the outer edge, across the right end, the inner edge back and across the upper end. It has no line: the ends of the road are open, and its lines are members.
    let [outer, inner] = bend_edges("");
    let mut band = outer.unlined();
    band.fill = true;
    band.segs.push(Seg::Line(f("User.Right"), f("User.Low+User.Road")));
    band.segs.extend(reversed(&inner));
    band.segs.push(Seg::Line(f("0"), f("User.Top")));
    let points = vec![
        ("0".to_owned(), "User.Top".to_owned()),
        ("User.Road".to_owned(), "User.Top".to_owned()),
        ("User.Right".to_owned(), "User.Low".to_owned()),
        ("User.Right".to_owned(), "User.Low+User.Road".to_owned()),
    ];
    (rows, vec![band], points)
}

/// The rows that go back along `path`, which holds lines and arcs: from the place before its last to its first.
fn reversed(path: &Path) -> Vec<Seg> {
    let ends: Vec<(E, E)> = path
        .segs
        .iter()
        .filter_map(|seg| match seg {
            Seg::Move(x, y) | Seg::Line(x, y) => Some((x.clone(), y.clone())),
            Seg::Arc { to, .. } => Some(to.clone()),
            Seg::Ellipse { .. } => None,
        })
        .collect();
    path.segs
        .iter()
        .skip(1)
        .zip(ends)
        .rev()
        .map(|(seg, (x, y))| match seg {
            Seg::Arc { via, ratio, .. } => Seg::Arc { to: (x, y), via: via.clone(), ratio: ratio.clone() },
            _ => Seg::Line(x, y),
        })
        .collect()
}

/// The outer and the inner edge of Curved road, from the upper left to the right. `lead` is as for [`grass`].
pub(super) fn bend_edges(lead: &str) -> [Path; 2] {
    let [right, top, low, road, rad] = ["Right", "Top", "Low", "Road", "Rad"].map(|row| format!("{lead}User.{row}"));
    let outer = Path::from(f("0"), f(&top))
        .line(f("0"), f(format!("{low}+{rad}")))
        .arc((f(&rad), f(&low)), (f(format!("{rad}*{K}")), f(format!("{low}+{rad}*{K}"))), f("1"))
        .line(f(&right), f(&low))
        .open();
    let inner = Path::from(f(&road), f(&top))
        .line(f(&road), f(format!("{low}+{road}+{rad}")))
        .arc((f(format!("{road}+{rad}")), f(format!("{low}+{road}"))), (f(format!("{road}+{rad}*{K}")), f(format!("{low}+{road}+{rad}*{K}"))), f("1"))
        .line(f(&right), f(format!("{low}+{road}")))
        .open();
    [outer, inner]
}

/// The middle line of Curved road, half its width from both edges, hidden where the menu says so.
pub(super) fn bend_middle(lead: &str) -> Path {
    let [right, top, low, road, rad] = ["Right", "Top", "Low", "Road", "Rad"].map(|row| format!("{lead}User.{row}"));
    Path::from(f(format!("{road}*0.5")), f(&top))
        .line(f(format!("{road}*0.5")), f(format!("{low}+{road}*0.5+{rad}")))
        .arc(
            (f(format!("{road}*0.5+{rad}")), f(format!("{low}+{road}*0.5"))),
            (f(format!("{road}*0.5+{rad}*{K}")), f(format!("{low}+{road}*0.5+{rad}*{K}"))),
            f("1"),
        )
        .line(f(&right), f(format!("{low}+{road}*0.5")))
        .open()
        .hidden_when(format!("{lead}User.LineType=2"))
}

fn intersection() -> Picture {
    let corners = [(true, true), (true, false), (false, false), (false, true)];
    let paths = corners.into_iter().map(|(right, up)| intersection_corner(right, up).unlined()).collect();
    (intersection_rows(), paths, intersection_points())
}

/// The rows of an intersection: how far its curbs reach beyond the box.
pub(super) fn intersection_rows() -> Vec<(&'static str, String)> {
    vec![
        rad_row(),
        ("Curb", format!("1969 mm*{FACTOR}")),
        ("In", "MAX(0,User.Rad-User.Curb)".to_owned()),
        ("Reach", "MAX(User.Rad,User.Curb)".to_owned()),
    ]
}

/// The eight points of an intersection, on the ends of the edges of its roads.
pub(super) fn intersection_points() -> Vec<(String, String)> {
    vec![
        ("Width".to_owned(), "Height+User.Reach".to_owned()),
        ("Width+User.Reach".to_owned(), "Height".to_owned()),
        ("0".to_owned(), "Height+User.Reach".to_owned()),
        ("-User.Reach".to_owned(), "Height".to_owned()),
        ("-User.Reach".to_owned(), "0".to_owned()),
        ("0".to_owned(), "-User.Reach".to_owned()),
        ("Width".to_owned(), "-User.Reach".to_owned()),
        ("Width+User.Reach".to_owned(), "0".to_owned()),
    ]
}

fn intersection_corner(right: bool, up: bool) -> Path {
    let (reach, rad, curb, inside) = ("User.Reach", "User.Rad", "User.Curb", "User.In");
    let place = |u: &str, v: &str| corner_place(u, v, right, up);
    let start = place("0", reach);
    let down = place("0", rad);
    let across = place(rad, "0");
    let outer_via = place(&format!("{rad}*{K}"), &format!("{rad}*{K}"));
    let out = place(reach, "0");
    let up_curb = place(reach, curb);
    let inner_start = place(&format!("{curb}+{inside}"), curb);
    let inner_end = place(curb, &format!("{curb}+{inside}"));
    let inner_via = place(&format!("{curb}+{inside}*{K}"), &format!("{curb}+{inside}*{K}"));
    let back = place(curb, reach);
    Path::from(start.0.clone(), start.1.clone())
        .line(down.0, down.1)
        .arc(across, outer_via, f("1"))
        .line(out.0, out.1)
        .line(up_curb.0, up_curb.1)
        .line(inner_start.0, inner_start.1)
        .arc(inner_end, inner_via, f("1"))
        .line(back.0, back.1)
        .line(start.0, start.1)
}
