//! **A parking strip is drawn from its stalls**: the slanted lines, the base line or the feet, the arcs of the radial strips, the
//! `User` rows that count the stalls and the places of the connection points of the eight strips of both stencils. Every place is a formula of the stall's width,
//! length and angle, the curve radius and the box, so the drawing follows a drag, a field and another program. A sheet cannot count: the lines for [`MOST`] stalls
//! are written once, and the lines past the last stall lie on the last one.

use std::sync::Arc;

use diacraft_doc::{Cell, Shape, Sheet, Value};

use super::parking::STENCILS;
use super::radii::{write_points, write_users};
use crate::stencil::build::put_row_cell;
use crate::stencil::family_general::figure::{Path, Seg, f, geometry};
use crate::stencil::{MasterSpec, Units, number_text, put};

/// The most stalls that a strip draws lines for. The last line written stands on the last stall, so a longer strip keeps its end.
const MOST: u32 = 100;
/// The thin line of the older stencil, in points.
const THIN: f64 = 0.24;

/// What a strip writes on its shape.
struct Drawn {
    rows: Vec<(&'static str, String)>,
    paths: Vec<Path>,
    points: Vec<Place>,
}

/// A place as the formulas of its two coordinates.
type Place = (String, String);

/// Puts the drawing, the counts and the points of the strip `spec` on `shape`; every other master stays as it is.
pub(super) fn show(spec: &MasterSpec, units: Units, shape: &mut Shape) {
    let Some((stencil, name)) = spec.id.split_once('.') else { return };
    if !STENCILS.contains(&stencil) {
        return;
    }
    let classic = stencil == STENCILS[1];
    let mut drawn = match name {
        "parking-strip-1" => single_row(classic),
        "parking-strip-2" => double_row(classic),
        "radial-strip-1" => radial_row(!classic && units == Units::Metric),
        "radial-strip-2" => radial_rows(),
        _ => return,
    };
    let sheet = Arc::make_mut(&mut shape.sheet);
    write_users(sheet, &drawn.rows);
    let mut paths = vec![background()];
    paths.append(&mut drawn.paths);
    sheet.remove_sections(|section| section.name.as_str() == "Geometry");
    for section in geometry(&paths) {
        sheet.push_section(section);
    }
    write_points(sheet, &drawn.points);
    if classic && name == "parking-strip-1" {
        follow_height(sheet);
    }
    line_look(sheet, classic);
    if classic {
        move_handle(sheet, name, units);
    }
}

/// The tables give the older strip of one row no height formula: its height follows the stall's length, width and angle as that of the other strips does.
fn follow_height(sheet: &mut Sheet) {
    put(&mut sheet.cells, "Height", Cell::with_formula("GUARD(User.L*SIN(User.A)+User.W*COS(User.A))", None).with_unit("IN"));
}

/// Flat ends, and the thin line of the older stencil.
fn line_look(sheet: &mut Sheet, classic: bool) {
    let number = |n: f64| Cell::constant(Value::from_text(&number_text(n)));
    put(&mut sheet.cells, "LineCap", number(1.0));
    if classic {
        put(&mut sheet.cells, "LineWeight", number(THIN / 72.0).with_unit("PT"));
    }
}

/// Where the handle of an older radial strip stands, as shares of the box: it gives the number of stalls, and the older files hold more of them.
fn move_handle(sheet: &mut Sheet, name: &str, units: Units) {
    let (x, y) = match (name, units) {
        ("radial-strip-1", Units::Metric) => (2.9843, -0.226_519),
        ("radial-strip-1", Units::Us) => (2.972_06, -0.179_233),
        ("radial-strip-2", Units::Metric) => (5.171_566, 0.8133),
        ("radial-strip-2", Units::Us) => (4.562_39, 0.815_881),
        _ => return,
    };
    for section in sheet.sections.iter_mut().filter(|section| section.name.as_str() == "Control") {
        for row in Arc::make_mut(section).rows.iter_mut() {
            let row = Arc::make_mut(row);
            put_row_cell(row, "X", Cell::with_formula(&format!("Width*{x}"), None).with_unit("IN"));
            put_row_cell(row, "Y", Cell::with_formula(&format!("Height*{y}"), None).with_unit("IN"));
        }
    }
}

/// The ground that Show Background fills, with no line.
fn background() -> Path {
    Path::from(f("0"), f("0"))
        .line(f("Width"), f("0"))
        .line(f("Width"), f("Height"))
        .line(f("0"), f("Height"))
        .line(f("0"), f("0"))
        .unlined()
        .hidden_when("NOT(User.Background)")
}

/// The lines of `lines`, each a move and a line, as one section of strokes.
fn strokes(lines: Vec<(Place, Place)>) -> Path {
    let mut all = lines.into_iter();
    let Some((from, to)) = all.next() else { return Path::from(f("0"), f("0")).open() };
    let mut path = Path::from(f(from.0), f(from.1)).line(f(to.0), f(to.1)).open();
    for (from, to) in all {
        path.segs.push(Seg::Move(f(from.0), f(from.1)));
        path.segs.push(Seg::Line(f(to.0), f(to.1)));
    }
    path
}

/// The stall that line `k` stands at among `count` stalls: its own while there is one, then the last. The line `last` stands at the last stall always. A `count` that is a sum
/// or a difference comes in brackets, since the caller multiplies what it gets.
fn stall_of_line(k: u32, last: u32, count: &str) -> String {
    if k < last { format!("MIN({k},{count})") } else { count.to_owned() }
}

fn place(x: impl Into<String>, y: impl Into<String>) -> Place {
    (x.into(), y.into())
}

/// The count of whole stalls that fit, past the way that a slanted line goes along.
fn counted(lead: &str) -> [(&'static str, String); 3] {
    [("Dx", "Height/TAN(User.A)".to_owned()), ("Lead", lead.to_owned()), ("StallCount", "MAX(0,INT((Width-User.Lead)/User.PW))".to_owned())]
}

/// Parking strip 1: a row of slanted lines, the older one with a foot for each stall where the other has one line along the bottom.
fn single_row(classic: bool) -> Drawn {
    let top = |stall: &str| format!("User.Xo+{stall}*User.PW");
    let low = |stall: &str| format!("User.Xo+{stall}*User.PW-User.Dx");
    let slant = |k: u32| {
        let stall = stall_of_line(k, MOST, "User.StallCount");
        (place(top(&stall), "Height"), place(low(&stall), "0"))
    };
    let paths = if classic {
        let first = strokes(vec![(place("User.Xo", "Height"), place("0", "User.W*COS(User.A)"))]);
        let feet = (0..MOST).map(|k| {
            let x = format!("{}*User.PW", stall_of_line(k, MOST - 1, "(User.StallCount-1)"));
            (place(format!("{x}+User.W*SIN(User.A)"), "0"), place(x, "User.W*COS(User.A)"))
        });
        let rest = strokes((1..=MOST).map(slant).chain(feet).collect()).hidden_when("User.StallCount<1");
        vec![first, rest]
    } else {
        let base = (place("User.Xo-User.Dx", "0"), place(low("User.StallCount"), "0"));
        vec![strokes((0..=MOST).map(slant).chain([base]).collect())]
    };
    let along = top("User.StallCount");
    let points = vec![
        place("0", "Height"),
        place(along.clone(), "Height"),
        place(along, "0"),
        place("0", "0"),
        place(low("User.StallCount"), "0"),
        place("User.Xo", "Height"),
    ];
    Drawn { rows: counted("User.Xo").to_vec(), paths, points }
}

/// Parking strip 2: two rows of stalls back to back, with a line along the middle or a short piece for each stall in the older one.
fn double_row(classic: bool) -> Drawn {
    let mut rows = counted("User.Dx").to_vec();
    rows.push(("StallCountTop", "User.StallCount".to_owned()));
    rows.push(("StallCountBottom", "User.StallCount".to_owned()));
    let slants = (0..=MOST).map(|k| {
        let x = format!("{}*User.PW", stall_of_line(k, MOST, "User.StallCount"));
        (place(x.clone(), "0"), place(format!("{x}+User.Dx"), "Height"))
    });
    let paths = if classic {
        rows.push(("PieceY", "(Height+User.W*COS(User.A))*0.5".to_owned()));
        rows.push(("PieceX", "User.PieceY/TAN(User.A)".to_owned()));
        let pieces = (0..MOST).map(|k| {
            let x = format!("{}*User.PW+User.PieceX", stall_of_line(k, MOST - 1, "(User.StallCount-1)"));
            (place(format!("{x}+User.W*SIN(User.A)"), "User.PieceY-User.W*COS(User.A)"), place(x, "User.PieceY"))
        });
        vec![strokes(slants.collect()), strokes(pieces.collect()).hidden_when("User.StallCount<1")]
    } else {
        let level = (place("User.Dx*0.5", "Height*0.5"), place("User.StallCount*User.PW+User.Dx*0.5", "Height*0.5"));
        vec![strokes(slants.chain([level]).collect())]
    };
    let along = "User.StallCount*User.PW";
    let points = vec![
        place("0", "Height"),
        place("Width", "Height"),
        place("Width", "0"),
        place("User.Dx", "Height"),
        place(format!("User.Dx+{along}"), "Height"),
        place("0", "0"),
        place(along, "0"),
    ];
    Drawn { rows, paths, points }
}

/// The place at the angle `a` from the upright and the radius `r` about the middle of the curve, which stands `User.Depth` below the lower left corner.
fn polar(r: &str, a: &str) -> Place {
    (format!("({r})*SIN({a})"), format!("({r})*COS({a})-User.Depth"))
}

/// The lines of one row of a radial strip, from the curve of radius `User.Rad` out to the radius `end`.
fn spokes(end: &str, step: &str, count: &str) -> impl Iterator<Item = (Place, Place)> {
    (0..=MOST).map(move |k| {
        let angle = format!("{}*{step}", stall_of_line(k, MOST, count));
        (polar("User.Rad", &angle), polar(end, &angle))
    })
}

/// The arc of the curve from the upright to the angle `to`, which is not a whole turn or more.
fn curve(to: &str) -> Path {
    let angle = format!("MIN(RAD(359),{to})");
    let (end, via) = (polar("User.Rad", &angle), polar("User.Rad", &format!("{angle}*0.5")));
    Path::from(f("0"), f("User.Rad-User.Depth")).arc((f(end.0), f(end.1)), (f(via.0), f(via.1)), f("1")).open()
}

/// The rows of the curve of a radial strip, whose middle stands `depth` below the lower left corner, and the angle of its handle.
fn curve_rows(depth: &str) -> Vec<(&'static str, String)> {
    vec![
        ("Rad", "MAX(User.W*0.5,Prop.Radius)".to_owned()),
        ("Depth", depth.to_owned()),
        ("dA", "2*ASIN(MIN(1,User.W/(2*User.Rad)))".to_owned()),
        ("A", "ATAN2(Controls.Row_1,Controls.Row_1.Y+User.Depth)".to_owned()),
    ]
}

/// The count of stalls of the angle `step` in the angle of the handle. A thousandth of a stall takes up what the handle's three decimals leave out.
fn stalls(step: &str) -> String {
    format!("MAX(0,INT(User.A/{step}+0.001))")
}

/// Radial strip 1: stalls on the outer side of one curve. `as_read` keeps the fourth point beside the handle, where the metric master of the current stencil has it.
fn radial_row(as_read: bool) -> Drawn {
    let mut rows = curve_rows("User.Rad");
    rows.push(("StallCount", stalls("User.dA")));
    let lines = strokes(spokes("User.Rad+User.L", "User.dA", "User.StallCount").collect());
    let arc = curve("User.StallCount*User.dA").hidden_when("User.StallCount<1");
    let end = "User.StallCount*User.dA";
    let inner = if as_read { place("Width*2.899", "Height*-0.175") } else { polar("User.Rad", end) };
    let points = vec![place("0", "0"), place("0", "User.L"), polar("User.Rad+User.L", end), inner];
    Drawn { rows, paths: vec![lines, arc], points }
}

/// Radial strip 2: a row of stalls on each side of the curve, the inner ones wider in angle.
fn radial_rows() -> Drawn {
    let mut rows = curve_rows("User.Rad-User.L");
    rows.push(("dAin", "2*ASIN(MIN(1,User.W/MAX(User.W,2*(User.Rad-User.L))))".to_owned()));
    rows.push(("StallCountMid", stalls("User.dA")));
    rows.push(("StallCountIn", stalls("User.dAin")));
    rows.push(("Aend", "MAX(User.StallCountMid*User.dA,User.StallCountIn*User.dAin)".to_owned()));
    let outer = spokes("User.Rad+User.L", "User.dA", "User.StallCountMid");
    let inner = spokes("User.Rad-User.L", "User.dAin", "User.StallCountIn");
    let lines = strokes(outer.chain(inner).collect());
    let arc = curve("User.Aend").hidden_when("User.Aend<=0");
    let points = vec![
        place("0", "0"),
        place("0", "2*User.L"),
        polar("User.Rad-User.L", "User.Aend"),
        polar("User.Rad+User.L", "User.Aend"),
        polar("User.Rad-User.L", "User.StallCountIn*User.dAin"),
        polar("User.Rad+User.L", "User.StallCountMid*User.dA"),
    ];
    Drawn { rows, paths: vec![lines, arc], points }
}
