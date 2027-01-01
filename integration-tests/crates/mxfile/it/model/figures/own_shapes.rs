//! More of the shapes draw.io draws itself: each is drawn as draw.io's own viewer draws it, at any size of the box, and says nothing of a stand-in.
//!
//! `own_shapes/expected.tsv` says what draw.io draws for each cell of a drawing of our own: the cell, the shape, its box in px, the other keys of its style, and its sections (`FL` takes the
//! fill and the line, `F` the fill alone, `L` the line alone; `M` move, `L` line, `Q` and `C` curves with their control points, `Z` close, `E` an ellipse and `R` a rectangle in the box they
//! are given), in px from the top left corner of the box. A figure over an earlier filled one takes the line alone. The numbers are adapted from draw.io's `Shapes.js` and `mxActor.js`
//! (Apache License 2.0, Copyright (c) 2006-2015, JGraph Holdings Ltd and draw.io AG): see `NOTICE` and `docs/provenance.md`.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::model::mapping_vectors::shapes_model::{R, S, only, read_cells, top, vtx, warning};

const EXPECTED: &str = include_str!("own_shapes/expected.tsv");

/// How near a point is to draw.io's, in px.
const NEAR: f64 = 0.5;

/// The names that are drawn first: the most used in public drawings.
pub(super) const FIRST: [&str; 16] = [
    "actor",
    "component",
    "message",
    "ext",
    "plus",
    "lollipop",
    "datastore",
    "startState",
    "offPageConnector",
    "endState",
    "delay",
    "or",
    "isoRectangle",
    "note2",
    "dimension",
    "xor",
];

/// The other thirty names.
pub(super) const REST: [&str; 30] = [
    "isoCube",
    "isoCube2",
    "requires",
    "requiredInterface",
    "providedRequiredInterface",
    "umlDestroy",
    "umlBoundary",
    "umlControl",
    "umlEntity",
    "loopLimit",
    "manualInput",
    "orEllipse",
    "sumEllipse",
    "lineEllipse",
    "tapeData",
    "crossbar",
    "tape",
    "switch",
    "corner",
    "tee",
    "cross",
    "display",
    "dataStorage",
    "collate",
    "sortShape",
    "associativeEntity",
    "process2",
    "internalStorage",
    "umlState",
    "transparent",
];

pub(super) const PAINT: &str = "html=1;whiteSpace=wrap;fillColor=#DAE8FC;strokeColor=#CC0000;";

/// A piece of a section in px from the top left corner of the box.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cmd {
    M(P),
    L(P),
    Q(P, P),
    C(P, P, P),
    /// An arc of a circle through the first place to the second.
    A(P, P),
    /// The ellipse in a box: its left, top, width and height.
    E([f64; 4]),
}

/// A section: whether it takes the fill, and its pieces.
#[derive(Clone, Debug)]
struct Sect {
    fill: bool,
    line: bool,
    cmds: Vec<Cmd>,
}

/// A line of the table.
pub(super) struct Line {
    pub(super) id: &'static str,
    pub(super) name: &'static str,
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) keys: &'static str,
    sections: &'static str,
}

type P = (f64, f64);

impl Line {
    pub(super) fn style(&self) -> String {
        format!("shape={};{PAINT}{}", self.name, self.keys)
    }
}

/// The lines of the table that name one of `names`.
pub(super) fn lines(names: &[&str]) -> Vec<Line> {
    EXPECTED
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(|line| {
            let mut fields = line.splitn(5, '\t');
            let mut next = || fields.next().unwrap();
            let (id, name, size) = (next(), next(), next());
            let keys = next();
            let (w, h) = size.split_once(" x ").unwrap();
            Line { id, name, w: w.parse().unwrap(), h: h.parse().unwrap(), keys: if keys == "-" { "" } else { keys }, sections: next() }
        })
        .filter(|line| names.contains(&line.name))
        .collect()
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() <= NEAR && (a.1 - b.1).abs() <= NEAR
}

/// Adds `cmd` unless it is a line that goes nowhere.
fn push(cmds: &mut Vec<Cmd>, at: &mut P, cmd: Cmd) {
    let end = match cmd {
        Cmd::M(p) | Cmd::L(p) => p,
        Cmd::Q(_, p) | Cmd::A(_, p) => p,
        Cmd::C(_, _, p) => p,
        Cmd::E(_) => *at,
    };
    if !matches!(cmd, Cmd::L(p) if (p.0 - at.0).abs() < 0.02 && (p.1 - at.1).abs() < 0.02) {
        cmds.push(cmd);
    }
    *at = end;
}

/// The sections of one line of the table.
fn wanted(line: &Line) -> Vec<Sect> {
    let mut out = Vec::new();
    for text in line.sections.split(" | ").filter(|text| !text.trim().is_empty()) {
        let mut words = text.split_whitespace();
        let flag = words.next().unwrap();
        let (fill, lined) = match flag {
            "FL" => (true, true),
            "F" => (true, false),
            "L" => (false, true),
            other => panic!("{}: {other}", line.id),
        };
        let mut cmds = Vec::new();
        let (mut at, mut start) = ((0.0, 0.0), (0.0, 0.0));
        while let Some(op) = words.next() {
            let mut n = || words.next().unwrap().parse::<f64>().unwrap();
            let p = |n: &mut dyn FnMut() -> f64| (n(), n());
            match op {
                "M" => {
                    start = p(&mut n);
                    push(&mut cmds, &mut at, Cmd::M(start));
                }
                "L" => {
                    let to = p(&mut n);
                    push(&mut cmds, &mut at, Cmd::L(to));
                }
                "Q" => {
                    let (c, to) = (p(&mut n), p(&mut n));
                    push(&mut cmds, &mut at, Cmd::Q(c, to));
                }
                "C" => {
                    let (c1, c2, to) = (p(&mut n), p(&mut n), p(&mut n));
                    push(&mut cmds, &mut at, Cmd::C(c1, c2, to));
                }
                "Z" => push(&mut cmds, &mut at, Cmd::L(start)),
                "E" => {
                    let (x, y, w, h) = (n(), n(), n(), n());
                    push(&mut cmds, &mut at, Cmd::E([x, y, w, h]));
                }
                "R" => {
                    let (x, y, w, h) = (n(), n(), n(), n());
                    push(&mut cmds, &mut at, Cmd::M((x, y)));
                    for to in [(x + w, y), (x + w, y + h), (x, y + h), (x, y)] {
                        push(&mut cmds, &mut at, Cmd::L(to));
                    }
                }
                other => panic!("{}: {other}", line.id),
            }
        }
        // draw.io fills none of the two lines of a `crossbar`.
        out.push(Sect { fill: fill && line.name != "crossbar", line: lined, cmds });
    }
    out
}

/// The sections of `shape` in px from the top left corner of its box.
fn drawn(shape: &Shape) -> Vec<Sect> {
    let s = S(shape);
    let (w, h) = (s.n("Width"), s.n("Height"));
    let abs = |x: f64, y: f64| (x * 100.0, (h - y) * 100.0);
    let rel = |x: f64, y: f64| (x * w * 100.0, (1.0 - y) * h * 100.0);
    s.geo()
        .iter()
        .map(|g| {
            let mut cmds = Vec::new();
            let mut at = (0.0, 0.0);
            for R { kind, cells, .. } in g.rows() {
                let n = |name: &str| cells.get(name).copied().unwrap_or(0.0);
                let cmd = match kind.as_str() {
                    "MoveTo" => Cmd::M(abs(n("X"), n("Y"))),
                    "LineTo" => Cmd::L(abs(n("X"), n("Y"))),
                    "RelQuadBezTo" => Cmd::Q(rel(n("A"), n("B")), rel(n("X"), n("Y"))),
                    "RelCubBezTo" => Cmd::C(rel(n("A"), n("B")), rel(n("C"), n("D")), rel(n("X"), n("Y"))),
                    "EllipticalArcTo" => Cmd::A(abs(n("A"), n("B")), abs(n("X"), n("Y"))),
                    "Ellipse" => {
                        let (c, a, b) = (abs(n("X"), n("Y")), abs(n("A"), n("B")), abs(n("C"), n("D")));
                        let rx = (a.0 - c.0).abs().max((b.0 - c.0).abs());
                        let ry = (a.1 - c.1).abs().max((b.1 - c.1).abs());
                        Cmd::E([c.0 - rx, c.1 - ry, 2.0 * rx, 2.0 * ry])
                    }
                    other => panic!("a {other} row"),
                };
                push(&mut cmds, &mut at, cmd);
            }
            Sect { fill: !g.flag("NoFill"), line: !g.flag("NoLine"), cmds }
        })
        .collect()
}

/// Every place of the pieces.
fn places(cmds: &[Cmd]) -> Vec<P> {
    cmds.iter()
        .flat_map(|cmd| match *cmd {
            Cmd::M(p) | Cmd::L(p) => vec![p],
            Cmd::Q(a, b) | Cmd::A(a, b) => vec![a, b],
            Cmd::C(a, b, c) => vec![a, b, c],
            Cmd::E([x, y, w, h]) => vec![(x, y), (x + w, y + h)],
        })
        .collect()
}

/// The least and the greatest of the places of a section: its left, top, right and bottom.
fn bounds(cmds: &[Cmd]) -> [f64; 4] {
    places(cmds).iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0), b[3].max(p.1)])
}

/// Whether the pieces that are drawn are those of the table. An arc stands for a curve when both end where it ends and the arc goes through the middle of the curve.
fn same(got: &[Cmd], want: &[Cmd]) -> bool {
    // A box with round corners is compared by its sides.
    if matches!(want, [Cmd::M(_), Cmd::L(_), Cmd::L(_), Cmd::L(_), Cmd::L(_)]) && got.iter().any(|c| matches!(c, Cmd::A(..))) {
        return bounds(got).iter().zip(bounds(want)).all(|(a, b)| (a - b).abs() <= NEAR);
    }
    if got.len() != want.len() {
        return false;
    }
    let mut at = (0.0, 0.0);
    got.iter().zip(want).all(|(g, w)| {
        let ok = match (*g, *w) {
            (Cmd::M(a), Cmd::M(b)) | (Cmd::L(a), Cmd::L(b)) => near(a, b),
            (Cmd::Q(c, a), Cmd::Q(d, b)) => near(c, d) && near(a, b),
            (Cmd::C(c1, c2, a), Cmd::C(d1, d2, b)) => near(c1, d1) && near(c2, d2) && near(a, b),
            (Cmd::A(via, a), Cmd::C(d1, d2, b)) => {
                let middle = |k: fn(P) -> f64| (k(at) + 3.0 * (k(d1) + k(d2)) + k(b)) / 8.0;
                near(a, b) && near(via, (middle(|p| p.0), middle(|p| p.1)))
            }
            (Cmd::E(a), Cmd::E(b)) => a.iter().zip(b).all(|(a, b)| (a - b).abs() <= NEAR),
            _ => false,
        };
        at = match *w {
            Cmd::M(p) | Cmd::L(p) | Cmd::Q(_, p) | Cmd::C(_, _, p) | Cmd::A(_, p) => p,
            Cmd::E(_) => at,
        };
        ok
    })
}

/// The shapes of a page that holds the cells of `lines`, in their order.
fn shapes_of(lines: &[Line]) -> (diacraft_mxfile::Read, Vec<Arc<Shape>>) {
    let cells: String = lines.iter().enumerate().map(|(i, l)| vtx(&format!("c{i}"), "1", &l.style(), 0.0, 100.0 * i as f64, l.w, l.h)).collect();
    let read = read_cells(&cells);
    let shapes = top(&read);
    assert_eq!(shapes.len(), lines.len());
    (read, shapes)
}

/// Draws the lines of the table for `names` and compares each with draw.io's.
fn are_drawn_as_draw_io_draws_them(names: &[&str]) {
    let lines = lines(names);
    for name in names {
        assert!(lines.iter().any(|l| l.name == *name), "{name} has a line in the table");
    }
    let (read, shapes) = shapes_of(&lines);
    for (line, shape) in lines.iter().zip(&shapes) {
        // draw.io rounds the corners of these by the `Rounding` cell, and the corners of an `or` not at all here: tests of their own.
        if line.keys.contains("rounded=1") && matches!(line.name, "corner" | "offPageConnector" | "or") {
            continue;
        }
        let (got, want) = (drawn(shape), wanted(line));
        assert_eq!(got.len(), want.len(), "{} {} {}: {got:?} against {want:?}", line.id, line.name, line.keys);
        for (g, w) in got.iter().zip(&want) {
            assert_eq!((g.fill, g.line), (w.fill, w.line), "{} {}: fill and line: {got:?} against {want:?}", line.id, line.name);
            assert!(same(&g.cmds, &w.cmds), "{} {}: {:?} against {:?}", line.id, line.name, g.cmds, w.cmds);
        }
    }
    for class in ["drawio_shape_approximated", "drawio_style_keys_ignored", "drawio_style_bad_value", "drawio_library_shape_drawn"] {
        assert_eq!(warning(&read, class).0, 0, "{class}: {:?}", warning(&read, class).1);
    }
}

#[test]
fn m_geo_r1_the_most_used_shapes_are_drawn_as_draw_io_draws_them() {
    are_drawn_as_draw_io_draws_them(&FIRST);
}

#[test]
fn m_geo_r1_the_other_shapes_are_drawn_as_draw_io_draws_them() {
    are_drawn_as_draw_io_draws_them(&REST);
}

#[test]
fn m_geo_r2_the_corners_of_the_polygons_are_rounded_by_the_shapes_rounding() {
    for line in lines(&["corner", "offPageConnector"]).iter().filter(|l| l.keys.contains("rounded=1")) {
        let (_, shapes) = shapes_of(std::slice::from_ref(line));
        let sharp: Vec<P> = drawn(&shapes[0])[0].cmds.iter().filter_map(|c| if let Cmd::M(p) | Cmd::L(p) = *c { Some(p) } else { None }).collect();
        let want: Vec<P> = wanted(line)[0].cmds.iter().filter_map(|c| if let Cmd::Q(p, _) = *c { Some(p) } else { None }).collect();
        for (i, p) in want.iter().enumerate() {
            assert!(near(sharp[i], *p), "{}: {sharp:?} against {want:?}", line.name);
        }
        assert!((S(&shapes[0]).n("Rounding") - 0.1).abs() < 1e-9, "{}: an arc of 10 px", line.name);
    }
}

/// The inner box of an `ext` with `double=1` takes the line alone, with or without round corners.
#[test]
fn the_inner_box_of_a_double_ext_takes_the_line_alone() {
    for style in ["shape=ext;double=1;", "shape=ext;rounded=1;double=1;"] {
        let read = read_cells(&vtx("a", "1", style, 0.0, 0.0, 90.0, 60.0));
        let shape = only(&read);
        let geo = S(&shape).geo();
        assert_eq!(geo.len(), 2, "{style}: the outer box and the inner box");
        assert!(!geo[0].flag("NoFill") && !geo[0].flag("NoLine"), "{style}: the outer box takes the fill and the line");
        assert!(geo[1].flag("NoFill") && !geo[1].flag("NoLine"), "{style}: the inner box takes the line alone");
    }
}

/// A state narrower than the 10 px of its connection point keeps the box and the filled circle it had.
#[test]
fn a_state_narrower_than_ten_px_keeps_its_filled_circle() {
    let read = read_cells(&vtx("a", "1", "shape=umlState;umlStateConnection=connPointRefEntry;", 0.0, 0.0, 8.0, 60.0));
    let shape = only(&read);
    let geo = S(&shape).geo();
    assert_eq!(geo.len(), 2, "the box and the circle");
    assert!(!geo[1].flag("NoFill") && !geo[1].flag("NoLine"), "the circle keeps its fill");
}

/// draw.io's `rounded` has no rule for the corners of an `or`: they are left sharp.
#[test]
fn m_geo_r2_an_or_is_drawn_with_sharp_corners_when_it_is_rounded() {
    let style = format!("shape=or;{PAINT}rounded=1;");
    let shape = crate::model::mapping_vectors::shapes_model::only(&read_cells(&vtx("a", "1", &style, 0.0, 0.0, 90.0, 60.0)));
    let want = lines(&["or"]).into_iter().find(|l| l.id == "c28").map(|l| wanted(&l)).unwrap();
    assert!(same(&drawn(&shape)[0].cmds, &want[0].cmds));
    assert!(!S(&shape).has("Rounding"));
}

/// A style that a stranger wrote: no number that is not finite, and a bounded count of rows.
#[test]
fn m_geo_a_measure_that_is_no_usable_number_draws_a_finite_shape_of_few_rows() {
    let names: Vec<&str> = FIRST.iter().chain(&REST).copied().collect();
    let keys = [
        "size=0",
        "size=-5",
        "size=1e308",
        "size=abc",
        "size=9999999",
        "dx=-9999999;dy=1e308",
        "jettyWidth=abc;jettyHeight=-1",
        "jettyWidth=99999;jettyHeight=99999",
        "isoAngle=1e9",
        "isoAngle=-90",
        "inset=-1e9",
        "inset=99999",
        "double=1;margin=-99",
        "double=1;margin=99999",
        "fixedSize=1;size=99999",
        "strokeWidth=99999",
        "strokeWidth=abc",
        "rounded=1;arcSize=1e308;absoluteArcSize=1",
        "rounded=1;arcSize=-3",
    ];
    for (w, h) in [(0.0, 0.0), (1.0, 1.0), (0.001, 500.0), (500.0, 0.001), (10000.0, 10000.0)] {
        for chunk in names.chunks(8) {
            let cells: String = chunk
                .iter()
                .flat_map(|name| keys.iter().map(move |k| (name, k)))
                .enumerate()
                .map(|(i, (name, k))| vtx(&format!("c{i}"), "1", &format!("shape={name};{k};"), 0.0, 0.0, w, h))
                .collect();
            for shape in top(&read_cells(&cells)) {
                let geo = S(&shape).geo();
                assert!(geo.len() <= 8, "{} sections", geo.len());
                for g in geo {
                    let rows = g.rows();
                    assert!(rows.len() <= 40, "{} rows", rows.len());
                    for row in rows {
                        assert!(row.cells.values().all(|v| v.is_finite()), "{:?} in {w} by {h}", row.cells);
                    }
                }
            }
        }
    }
}

/// The measures that draw.io keeps in px are lengths of the box: the same px in a box twice as wide.
#[test]
fn m_geo_r7_a_measure_in_px_stays_in_px_in_a_box_twice_as_wide() {
    let px = |name: &str, w: f64| -> Vec<Sect> {
        let line = Line { id: "x", name: Box::leak(name.to_owned().into_boxed_str()), w, h: 50.0, keys: "", sections: "" };
        let (_, shapes) = shapes_of(std::slice::from_ref(&line));
        drawn(&shapes[0])
    };
    // The jetties of a component: 32 px wide from the left in any box.
    for w in [90.0, 180.0] {
        let jetty = bounds(&px("component", w)[1].cmds);
        assert!((jetty[2] - 32.0).abs() < NEAR, "{jetty:?}");
    }
    // The fold of a note2 is 30 px from the right.
    for w in [90.0, 180.0] {
        let fold = bounds(&px("note2", w)[1].cmds);
        assert!((fold[0] - (w - 30.0)).abs() < NEAR, "{fold:?}");
    }
    // The dot of an end state is 4 px in from the rim.
    for w in [90.0, 180.0] {
        let dot = bounds(&px("endState", w)[0].cmds);
        assert!((dot[0] - 4.0).abs() < NEAR && (dot[2] - (w - 4.0)).abs() < NEAR, "{dot:?}");
    }
}

/// A start state is a dot with a rim of nothing around it, and no box.
#[test]
fn m_geo_r1_a_start_state_is_a_dot_and_no_square() {
    let shape =
        crate::model::mapping_vectors::shapes_model::only(&read_cells(&vtx("a", "1", "shape=startState;fillColor=#000000", 0.0, 0.0, 30.0, 30.0)));
    let got = drawn(&shape);
    assert_eq!(got.len(), 1);
    assert!(
        matches!(got[0].cmds.as_slice(), [Cmd::E([x, y, w, h])] if (*x - 4.0).abs() < NEAR && (*y - 4.0).abs() < NEAR && (*w - 22.0).abs() < NEAR && (*h - 22.0).abs() < NEAR),
        "{got:?}"
    );
}
