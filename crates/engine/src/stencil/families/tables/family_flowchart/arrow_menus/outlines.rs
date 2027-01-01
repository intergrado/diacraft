//! **The figure of a poly-line**, DiaCraft's own, as formulas: six `Geometry` sections, one of which is shown, by `User.DrawType` and `User.SegmentType`. The points are the begin (0), the eight
//! control rows (1 to 8) and the end (9); a point not in use stands on the end, so the rows of a figure are always the same.
//!
//! - **The thin line** goes through the points, and **the band** has its sides at the thickness handles' distance above and below them, as it drops. `User.DiaCraftShare1` to `8` say how far from the
//!   begin's thickness to the end's each middle point stands.
//! - **The filled arrow** has its sides as far from the line, taken across it, tapering from the begin to the end as the band's do, and a head whose corners are the arrowhead's handle and its mirror
//!   about the last stretch. `User.DiaCraftNormX1` to `9` and `NormY1` to `9` are the unit normals of the stretches, `DiaCraftNeckX` and `NeckY` the place where the head begins and `DiaCraftNeck`
//!   how far from the begin's thickness to the end's it stands. A middle point that the head covers, or nearly, shapes no side.
//! - **The curve** goes through the points of each side, or of the line, as a chain of cubics written as one spline (`SplineStart` and `SplineKnot` rows). The tangent at a point
//!   goes the way from the point before to the one after, and each cubic leaves it by its share of the two stretches' lengths (`User.DiaCraftLong1` to `9`), so that a short stretch beside a long
//!   one draws no loop; where the two are as long it is a sixth of that way.

use std::sync::Arc;

use diacraft_doc::{Cell, Row, Section, Shape, Value};

use super::{formula, truth, user};
use crate::stencil::put;

/// The middle of the box: the line a poly-line without handles would run along.
const MIDDLE: &str = "Height*0.5";

/// The most middle points, and the number of the end point.
const MIDDLES: u8 = 8;
const END: u8 = 9;

/// A row of a section: a move, a line, the start of a spline with its last knot, or one of its knots.
enum Step {
    Move(Place),
    Line(Place),
    Start(Place, u8),
    Knot(Place, u8),
}

/// A place in the shape's frame, as two formulas.
type Place = (String, String);

fn used(i: u8) -> String {
    format!("User.VertexCount-2>={i}")
}

/// Point `i` along the line: its handle while it is in use, and then the end.
fn x(i: u8) -> String {
    match i {
        0 => "0".to_owned(),
        END => "Width".to_owned(),
        i => format!("IF({},Controls.Row_{i},Width)", used(i)),
    }
}

/// Point `i` across the line.
fn y(i: u8) -> String {
    match i {
        0 | END => MIDDLE.to_owned(),
        i => format!("IF({},Controls.Row_{i}.Y,{MIDDLE})", used(i)),
    }
}

/// How far from the begin's thickness to the end's the point `i` stands.
fn share(i: u8) -> String {
    match i {
        0 => "0".to_owned(),
        END => "1".to_owned(),
        i => format!("IF({},User.DiaCraftShare{i},1)", used(i)),
    }
}

/// The whole of the figure: the rows of `User` that it reads and its six sections.
pub(super) fn put_on(shape: &mut Shape) {
    users(shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    for (ix, (filled, hidden, steps)) in (0_u32..).zip(figures()) {
        sheet.insert_section(usize::MAX, Arc::new(section(ix, filled, hidden, &steps)));
    }
    let fill = formula("IF(OR(User.DrawType=2,User.DrawType=3),1,0)");
    put(&mut sheet.cells, "FillPattern", fill);
}

/// The six figures: whether each is filled, when it is hidden, and its rows.
fn figures() -> [(bool, &'static str, Vec<Step>); 6] {
    [
        (false, "OR(User.DrawType=2,User.DrawType=3,User.SegmentType=2)", thin()),
        (true, "OR(User.DrawType<>2,User.SegmentType=2)", band()),
        (false, "OR(User.DrawType=2,User.DrawType=3,User.SegmentType<>2)", thin_curve()),
        (true, "OR(User.DrawType<>2,User.SegmentType<>2)", band_curve()),
        (true, "OR(User.DrawType<>3,User.SegmentType=2)", arrow()),
        (true, "OR(User.DrawType<>3,User.SegmentType<>2)", arrow_curve()),
    ]
}

// ---- the line and the band ------------------------------------------------------------------------------------------------------------------------------------------

/// The line's points, 0 to 9.
fn line() -> Vec<Place> {
    (0..=END).map(|i| (x(i), y(i))).collect()
}

fn thin() -> Vec<Step> {
    let mut points = line().into_iter();
    let first = points.next().map(Step::Move);
    first.into_iter().chain(points.map(Step::Line)).collect()
}

/// A side of the band, `sign` above (`+`) or below (`-`) the line, its points 0 to 9.
fn band_side(sign: char) -> Vec<Place> {
    let begin = format!("Controls.Row_9.Y-{MIDDLE}");
    let end = format!("Controls.Row_10.Y-{MIDDLE}");
    (0..=END)
        .map(|i| {
            let half = match i {
                0 => begin.clone(),
                END => end.clone(),
                i => format!("{begin}+(Controls.Row_10.Y-Controls.Row_9.Y)*{}", share(i)),
            };
            (x(i), format!("{}{sign}({half})", y(i)))
        })
        .collect()
}

fn band() -> Vec<Step> {
    let (upper, lower) = (band_side('+'), band_side('-'));
    let mut steps: Vec<Step> = Vec::new();
    let mut outline = upper.iter().cloned().chain(lower.iter().rev().cloned());
    steps.extend(outline.next().map(Step::Move));
    steps.extend(outline.map(Step::Line));
    steps.extend(upper.first().cloned().map(Step::Line));
    steps
}

// ---- the curve ------------------------------------------------------------------------------------------------------------------------------------------------------

/// How far along its tangent a cubic of stretch `i` leaves a point it shares with stretch `beside`: the stretch's share of the two lengths, over three.
fn pull(i: u8, beside: u8) -> String {
    let (own, other) = (format!("User.DiaCraftLong{i}"), format!("User.DiaCraftLong{beside}"));
    format!("{own}/MAX(3*(IF({other}>0,{other},{own})+{own}),0.000001)")
}

/// Whether the piece `i` of a curve through the line's points runs between points in use.
fn in_use(i: u8) -> String {
    format!("User.VertexCount-1>={i}")
}

/// The rows of the smooth curve through `points` (0 to 9), from its first to its last or, `back`, from its last to its first: a chain of nine cubics, of which those that `real` does not hold
/// stand on the last point.
fn spline(points: &[Place], back: bool, real: fn(u8) -> String) -> Vec<Step> {
    let at = |i: u8| points.get(usize::from(i)).cloned().unwrap_or_default();
    let last = at(END);
    let mut pieces = Vec::new();
    for i in 1..=END {
        let real = real(i);
        let (from, to) = (at(i - 1), at(i));
        let (before, after) = (at(i.saturating_sub(2)), at((i + 1).min(END)));
        let held = |own: String, end: &str| format!("IF({real},{own},{end})");
        // Each coordinate is bracketed: a side's is a sum.
        let toward = |point: &str, sign: char, ahead: &str, behind: &str, by: &str| format!("({point}){sign}(({ahead})-({behind}))*{by}");
        let (leaving, coming) = (pull(i, i.saturating_sub(1).max(1)), pull(i, (i + 1).min(END)));
        let first =
            (held(toward(&from.0, '+', &to.0, &before.0, &leaving), &last.0), held(toward(&from.1, '+', &to.1, &before.1, &leaving), &last.1));
        let second = (held(toward(&to.0, '-', &after.0, &from.0, &coming), &last.0), held(toward(&to.1, '-', &after.1, &from.1, &coming), &last.1));
        pieces.push(if back { [second, first, from] } else { [first, second, to] });
    }
    if back {
        pieces.reverse();
    }
    let mut steps = Vec::new();
    for (knot, [one, two, three]) in (0_u8..).zip(pieces) {
        steps.push(if knot == 0 { Step::Start(one, END) } else { Step::Knot(one, knot) });
        steps.push(Step::Knot(two, knot));
        steps.push(Step::Knot(three, knot));
    }
    steps
}

fn thin_curve() -> Vec<Step> {
    let points = line();
    let mut steps: Vec<Step> = points.first().cloned().map(Step::Move).into_iter().collect();
    steps.extend(spline(&points, false, in_use));
    steps
}

/// A figure between two sides that run as curves: from the first point of `upper` along it, `across` to the last point of `lower`, along it back and to the first point.
fn between(upper: &[Place], lower: &[Place], across: Vec<Place>, real: fn(u8) -> String) -> Vec<Step> {
    let mut steps: Vec<Step> = upper.first().cloned().map(Step::Move).into_iter().collect();
    steps.extend(spline(upper, false, real));
    steps.extend(across.into_iter().map(Step::Line));
    steps.extend(spline(lower, true, real));
    steps.extend(upper.first().cloned().map(Step::Line));
    steps
}

fn band_curve() -> Vec<Step> {
    let (upper, lower) = (band_side('+'), band_side('-'));
    let across = lower.last().cloned().into_iter().collect();
    between(&upper, &lower, across, in_use)
}

// ---- the filled arrow -------------------------------------------------------------------------------------------------------------------------------------------------

/// The half thickness of the arrow at the handle `row`.
fn half(row: u8) -> String {
    format!("ABS(Controls.Row_{row}.Y-{MIDDLE})")
}

/// The miter of the point `i` along the axis `axis`: the sum of the normals of the stretches that meet there, over how far they agree.
fn miter(i: u8, axis: char) -> String {
    let next = i + 1;
    format!(
        "(User.DiaCraftNorm{axis}{i}+User.DiaCraftNorm{axis}{next})/MAX(1+User.DiaCraftNormX{i}*User.DiaCraftNormX{next}+User.DiaCraftNormY{i}*User.DiaCraftNormY{next},0.25)"
    )
}

/// The neck of the arrow on the side `sign`.
fn neck(sign: char) -> Place {
    let (begin, end) = (half(9), half(10));
    let wide = format!("({begin}+({end}-{begin})*User.DiaCraftNeck)");
    (format!("User.DiaCraftNeckX{sign}{wide}*User.DiaCraftNormX9"), format!("User.DiaCraftNeckY{sign}{wide}*User.DiaCraftNormY9"))
}

/// How far the middle point `i` stands from the end, as the crow flies.
fn to_the_end(i: u8) -> String {
    format!("SQRT((Controls.Row_{i}-Width)^2+(Controls.Row_{i}.Y-{MIDDLE})^2)")
}

/// Whether the middle point `i` shapes the sides of the arrow: it is in use and well before where the head begins, so that no side turns in a place shorter than the head.
fn before_the_head(i: u8) -> String {
    format!("AND({},{}>1.5*User.DiaCraftReach)", used(i), to_the_end(i))
}

/// Whether the piece `i` of a curved side of the arrow runs from a place of its own: the begin, or a middle point that shapes the side.
fn from_a_place(i: u8) -> String {
    if i == 1 { in_use(i) } else { format!("AND({},{})", in_use(i), before_the_head(i - 1)) }
}

/// A side of the arrow, `sign` `+` to the left of the way and `-` to its right, its points 0 to 9: the points not in use, and those that the head covers, stand on the neck.
fn arrow_side(sign: char) -> Vec<Place> {
    let (begin, end) = (half(9), half(10));
    let (neck_x, neck_y) = neck(sign);
    (0..=END)
        .map(|i| match i {
            0 => (format!("0{sign}{begin}*User.DiaCraftNormX1"), format!("{MIDDLE}{sign}{begin}*User.DiaCraftNormY1")),
            END => (neck_x.clone(), neck_y.clone()),
            i => {
                let thick = format!("({begin}+({end}-{begin})*{})", share(i));
                let on = |own: String, else_: &str| format!("IF({},{own},{else_})", before_the_head(i));
                (
                    on(format!("Controls.Row_{i}{sign}{thick}*{}", miter(i, 'X')), &neck_x),
                    on(format!("Controls.Row_{i}.Y{sign}{thick}*{}", miter(i, 'Y')), &neck_y),
                )
            }
        })
        .collect()
}

/// The head: the corner of the side the figure comes from, the tip on the end and the other corner.
fn head() -> [Place; 3] {
    let corner = |sign: char| {
        (
            format!("User.DiaCraftNeckX{sign}User.DiaCraftHead*User.DiaCraftNormX9"),
            format!("User.DiaCraftNeckY{sign}User.DiaCraftHead*User.DiaCraftNormY9"),
        )
    };
    [corner('+'), ("Width".to_owned(), MIDDLE.to_owned()), corner('-')]
}

fn arrow() -> Vec<Step> {
    let (upper, lower) = (arrow_side('+'), arrow_side('-'));
    let mut outline = upper.iter().cloned().chain(head()).chain(lower.iter().rev().cloned());
    let mut steps: Vec<Step> = outline.next().map(Step::Move).into_iter().collect();
    steps.extend(outline.map(Step::Line));
    steps.extend(upper.first().cloned().map(Step::Line));
    steps
}

fn arrow_curve() -> Vec<Step> {
    let (upper, lower) = (arrow_side('+'), arrow_side('-'));
    let across = head().into_iter().chain(lower.last().cloned()).collect();
    between(&upper, &lower, across, from_a_place)
}

// ---- the rows the figures read ----------------------------------------------------------------------------------------------------------------------------------------

/// A length in inches, as a `User` row holds it.
fn length(text: &str) -> Cell {
    formula(text).with_unit("IN")
}

/// Writes the length of each stretch and its unit normal, to the left of the way: a stretch of no length takes the normal of the one before.
fn stretches(shape: &mut Shape) {
    for i in 1..=END {
        let (dx, dy) = (format!("(({})-({}))", x(i), x(i - 1)), format!("(({})-({}))", y(i), y(i - 1)));
        user(shape, &format!("DiaCraftLong{i}"), length(&format!("SQRT({dx}^2+{dy}^2)")));
        let long = format!("User.DiaCraftLong{i}");
        let (held_x, held_y) =
            if i == 1 { ("0".to_owned(), "1".to_owned()) } else { (format!("User.DiaCraftNormX{}", i - 1), format!("User.DiaCraftNormY{}", i - 1)) };
        user(shape, &format!("DiaCraftNormX{i}"), formula(&format!("IF({long}>0.000001,-{dy}/{long},{held_x})")));
        user(shape, &format!("DiaCraftNormY{i}"), formula(&format!("IF({long}>0.000001,{dx}/{long},{held_y})")));
    }
}

/// How far from the begin's thickness to the end's the place where the head begins stands: the taper of the last point that shapes the sides runs on to the end, and the neck lies on it.
fn neck_share() -> String {
    let start = "MAX(0,1-User.DiaCraftReach/MAX(Width,0.000001))".to_owned();
    (1..=MIDDLES).fold(start, |before, i| {
        let own = format!("1-(1-User.DiaCraftShare{i})*User.DiaCraftReach/MAX({},0.000001)", to_the_end(i));
        format!("IF({},{own},{before})", before_the_head(i))
    })
}

fn users(shape: &mut Shape) {
    for i in 1..=MIDDLES {
        // Two middle points on drop, a third and two thirds of the way from the begin's thickness to the end's.
        let text = match i {
            1 => "1/3",
            2 => "2/3",
            _ => "1",
        };
        user(shape, &format!("DiaCraftShare{i}"), formula(text));
    }
    stretches(shape);
    // How far the head reaches back against the last stretch (no further than the line is long), and how wide each side of it is: where the handle of the head stands. A short last stretch does
    // not shorten it, so that a point put there changes nothing of the head.
    let back = format!("(Width-Controls.Row_11)*User.DiaCraftNormY9-({MIDDLE}-Controls.Row_11.Y)*User.DiaCraftNormX9");
    user(shape, "DiaCraftReach", length(&format!("MAX(0,MIN(Width,{back}))")));
    let across = format!("ABS((Controls.Row_11-Width)*User.DiaCraftNormX9+(Controls.Row_11.Y-{MIDDLE})*User.DiaCraftNormY9)");
    user(shape, "DiaCraftHead", length(&across));
    user(shape, "DiaCraftNeck", formula(&neck_share()));
    user(shape, "DiaCraftNeckX", length("Width-User.DiaCraftReach*User.DiaCraftNormY9"));
    user(shape, "DiaCraftNeckY", length(&format!("{MIDDLE}+User.DiaCraftReach*User.DiaCraftNormX9")));
}

// ---- the rows of a section ----------------------------------------------------------------------------------------------------------------------------------------------

fn constant(value: u8) -> Cell {
    Cell::constant(Value::from_text(&value.to_string()))
}

/// A coordinate: a plain 0 is a constant and no formula, which the `.odg` writer takes as the edge of the box.
fn coordinate(text: &str) -> Cell {
    if text == "0" { constant(0).with_unit("IN") } else { length(text) }
}

fn section(ix: u32, filled: bool, hidden: &str, steps: &[Step]) -> Section {
    let mut section = Section::new("Geometry", Some(ix));
    for flag in ["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"] {
        put(&mut section.cells, flag, constant(u8::from(flag == "NoFill" && !filled)));
    }
    put(&mut section.cells, "NoShow", truth(hidden));
    for (ix, step) in (1_u32..).zip(steps) {
        let (kind, (x, y), more): (&str, &Place, Vec<(&str, u8)>) = match step {
            Step::Move(place) => ("MoveTo", place, Vec::new()),
            Step::Line(place) => ("LineTo", place, Vec::new()),
            // The first two knots, the last one and the degree of the chain of cubics.
            Step::Start(place, last) => ("SplineStart", place, vec![("A", 0), ("B", 0), ("C", *last), ("D", 3)]),
            Step::Knot(place, knot) => ("SplineKnot", place, vec![("A", *knot)]),
        };
        let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
        put(&mut row.cells, "X", coordinate(x));
        put(&mut row.cells, "Y", coordinate(y));
        for (name, value) in more {
            put(&mut row.cells, name, constant(value));
        }
        section.append_row(Arc::new(row));
    }
    section
}
