//! **An inductor**: its turns, the core beside them, its taps and the arrow of an adjustable one.

use super::kit::{Cv, line_frame};
use super::parts;
use crate::stencil::family_general::figure::{E, Seg, f};
use crate::stencil::number_text;

/// The width of the view box of the drawing of the Fundamental Items inductor, and in it the ends of its four turns along the line they stand on.
const VIEW: f64 = 51.18;
const TURNS: [f64; 5] = [4.094, 14.842, 25.59, 36.338, 47.086];
/// The height of that line and of one turn, as the drawing has them in a square box. A flatter box has its turns on its foot line, filling its height.
const FOOT: &str = "MAX(0,Height-Width*0.54)";
const TURN: &str = "MIN(Width*0.18,Height)";
/// Heights above the line of the turns, in turns: the core, the top of a tap, the arrow's two ends and the two barbs of its head.
const CORE: f64 = 1.4477;
const TAP_END: f64 = 1.5346;
const ARROW: [(f64, f64); 2] = [(15.0, -0.6907), (37.0, 1.5889)];
const BARBS: [(f64, f64); 2] = [(34.741, 0.9851), (31.339, 1.372)];
/// The sides of the gap of a core with a gap.
const GAP: (f64, f64) = (23.03, 28.15);

/// Draws the inductor of `c`: the Fundamental Items master has its own drawing, the classic one is drawn in its box.
pub(super) fn inductor(c: &mut Cv) {
    if c.ee.facts.id == "ee-fundamental-items.inductor" { drawn(c) } else { half_loops(c) }
}

/// The master with a drawing: the drawing's leads and turns as formulas of the box, and the states that the drawing does not hold.
fn drawn(c: &mut Cv) {
    c.run_e(leads_and_turns());
    let magnetic = c.not_is("Core", "Magnetic");
    let gap = c.not_is("Core", "Magnetic with Gap");
    let fixed = format!("STRSAME({},\"Fixed\")", c.prop("Adjustability"));
    let [first, .., last] = TURNS;
    c.line_e(Some(&magnetic), vec![point(first, CORE), point(last, CORE)]);
    c.line_e(Some(&gap), vec![point(first, CORE), point(GAP.0, CORE)]);
    c.line_e(Some(&gap), vec![point(GAP.1, CORE), point(last, CORE)]);
    let [from, to] = ARROW.map(|(x, turns)| point(x, turns));
    let [one, two] = BARBS.map(|(x, turns)| point(x, turns));
    c.line_e(Some(&fixed), vec![from, to.clone()]);
    c.line_e(Some(&fixed), vec![one, to, two]);
    for (k, x) in (1..).zip(TURNS.iter().skip(1).take(3)) {
        let taps = taps_below(c, k);
        c.line_e(Some(&taps), vec![point(*x, 0.0), point(*x, TAP_END)]);
    }
}

/// The place `x` of the view box, `turns` turns above the line the turns stand on.
fn point(x: f64, turns: f64) -> (E, E) {
    let height = if turns == 0.0 { f(FOOT) } else { f(format!("{FOOT}+{TURN}*{}", number_text(turns))) };
    (E::W(x / VIEW), height)
}

/// The lead up from each point to the line of the turns, and the four half ellipses between them.
fn leads_and_turns() -> Vec<Seg> {
    let line = |(x, y): (E, E)| Seg::Line(x, y);
    // Half the width of a turn against its height.
    let ratio = f(format!("Width*0.105/{TURN}"));
    let [first, .., last] = TURNS;
    let mut segs = vec![Seg::Move(E::W(0.0), E::N(0.0)), line(point(0.0, 0.0)), line(point(first, 0.0))];
    for (from, to) in TURNS.iter().zip(TURNS.iter().skip(1)) {
        segs.push(Seg::Arc { to: point(*to, 0.0), via: point((from + to) / 2.0, 1.0), ratio: ratio.clone() });
    }
    segs.extend([line(point(last, 0.0)), line(point(VIEW, 0.0)), Seg::Line(E::W(1.0), E::N(0.0))]);
    segs
}

/// The height of the top of the turns, a formula of the box.
pub(super) fn turns_top() -> String {
    format!("{FOOT}+{TURN}")
}

/// How far the name above the turns rises: from the top of the turns to the highest part that shows, the core, a tap or the arrow of an adjustable part.
pub(super) fn rise() -> String {
    let core = "OR(STRSAME(Prop.Core,\"Magnetic\"),STRSAME(Prop.Core,\"Magnetic with Gap\"))";
    let taps = "LOOKUP(Prop.Taps,\"0;1;2;3\")>0";
    let arrow = "NOT(STRSAME(Prop.Adjustability,\"Fixed\"))";
    let above = |shows: &str, top: f64| format!("IF({shows},{},0)", number_text(top - 1.0));
    let highest = format!("MAX({},{},{})", above(core, CORE), above(taps, TAP_END), above(arrow, ARROW[1].1));
    format!("{highest}*{TURN}")
}

/// The formula that is true while the inductor has fewer than `k` taps.
fn taps_below(c: &Cv, k: u32) -> String {
    format!("LOOKUP({},\"0;1;2;3\")<{k}", c.prop("Taps"))
}

/// Four half loops on the line between the points, or on the foot of the box without two points.
fn half_loops(c: &mut Cv) {
    let (a, b) = c.ends(0, 1, ((0.0, 0.0), (1.0, 0.0)));
    let f = line_frame(a, b);
    let r = f.half / 4.0;
    c.bumps(a, b, 4, 1.0);
    // The classic master's points stand below its box: a lead runs down from each end of the coil to them.
    for (end, point) in [(a, c.pt(0)), (b, c.pt(4))] {
        if point.1 < 0.0 {
            c.line(&[end, point]);
        }
    }
    let core = r * 1.45;
    let magnetic = c.not_is("Core", "Magnetic");
    c.hidden_when(&magnetic, |c| c.fl(&f, &[(-f.half, core), (f.half, core)]));
    let gap = c.not_is("Core", "Magnetic with Gap");
    c.hidden_when(&gap, |c| {
        c.fl(&f, &[(-f.half, core), (-r * 0.4, core)]);
        c.fl(&f, &[(r * 0.4, core), (f.half, core)]);
    });
    let fixed = format!("STRSAME({},\"Fixed\")", c.prop("Adjustability"));
    c.hidden_when(&fixed, |c| parts::slant_arrow(c, &f, f.half * 0.8, r * 2.2));
    for k in 1..=3 {
        let taps = taps_below(c, k);
        let s = -f.half + r * (2.0 * f64::from(k));
        c.hidden_when(&taps, |c| c.fl(&f, &[(s, 0.0), (s, r * 2.6)]));
    }
}
