//! **The pattern masters** of Custom Line Patterns and Custom Patterns - Scaled and - Unscaled (each spec's S-R7): a master is a pattern's definition, and the box of its figure is the tile
//! (`Catalog.pattern`; picking it in the Format Shape pane's fill or line pattern list, or `shape.format` with `fill_pattern_master` or `line_pattern_master`, fills or
//! strokes a shape with it). The tiles are DiaCraft's own drawings from each pattern's name and meaning (each spec's Q3): no reference tile crosses.
//!
//! * (ours, the Q16 default): the fill patterns repeat their tile, `PatternFlags` 4, and the scaled stencil's scale with the page, 16388; the line patterns are 1 (bent
//!   to the line and sized to its thickness).
//! * **Pattern help** (ours): an ordinary master, no pattern: a framed note in DiaCraft's own words. Every other master of the three stencils is a pattern.
//! * Our rule: a line pattern's tile is a sample stroke through the middle of its box, one repeat of its marks ([`line_types`]), and it begins and ends with half of its long
//!   dash or half a dot, so that pieces that meet draw one mark and a line begins and ends with ink. It is stored so that other programs draw it whole: a group draws nothing itself, each
//!   dash is a section of its own, and the strokes have no weight, so that they take the weight of the line the pattern is put on (S-R4 of that spec). A dot tile is half a filled black
//!   dot, a whole one and half a one, as tall as the box, with no line. A fill tile draws what repeats, its lines in the tile's own colour.

use super::build::{Figure, formula, number, points};
use super::line_types::{self, Mark};
use super::looks;
use super::spec::Extra;
use crate::stencil::bands::{Ends, arc};
use crate::stencil::family_general::figure::{E, Facts, Member, Path, Seg, banded, filled, h, w};
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units};

/// The fill tiles, in drawing words (shares of the tile, y up).
const FILLS: [(&str, &str); 55] = [
    ("brick-running-bond", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0.5 L 0 1; M 1 0.5 L 1 1"),
    ("brick-english-bond", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0 L 0 0.5; M 0.25 0.5 L 0.25 1; M 0.75 0.5 L 0.75 1"),
    ("herringbone-brick", "M 0 0 L 0.5 0.5 L 1 0; M 0 0.5 L 0.5 1 L 1 0.5; M 0.25 0.25 L 0 0.5; M 0.75 0.25 L 1 0.5; M 0.5 0.5 L 0.5 1"),
    ("brick", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0.5 L 0 1; M 1 0.5 L 1 1"),
    ("brick-and-stone", "M 0 0 L 1 0; M 0 0.33 L 1 0.33; M 0 1 L 1 1; M 0.5 0 L 0.5 0.33; M 0 0.33 L 0 1; M 0.6 0.33 L 0.6 1"),
    ("block-8x16-stretcher-bond", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 1 L 1 1; M 0.5 0 L 0.5 0.5; M 0 0.5 L 0 1; M 1 0.5 L 1 1"),
    (
        "block-8x16-with-joints",
        "M 0 0 L 1 0; M 0 0.02 L 1 0.02; M 0 0.5 L 1 0.5; M 0 0.52 L 1 0.52; M 0.5 0 L 0.5 0.5; M 0.52 0 L 0.52 0.5; M 0 0.5 L 0 1; M 0.02 0.5 L 0.02 1",
    ),
    ("block-8x8", "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0 0 L 0 0.5; M 0.5 0.5 L 0.5 1"),
    (
        "roof-shakes",
        "M 0 0 L 1 0; M 0 0.5 L 1 0.5; M 0.2 0 L 0.2 0.45; M 0.55 0 L 0.55 0.5; M 0.8 0 L 0.8 0.4; M 0.1 0.5 L 0.1 0.95; M 0.4 0.5 L 0.4 1; M 0.7 0.5 L 0.7 0.9",
    ),
    ("diagonal-lines", "M 0 0 L 1 1"),
    ("diagonal-double-lines", "M 0 0 L 1 1; M 0.1 0 L 1 0.9; M 0 0.9 L 0.1 1"),
    (
        "diagonal-lines-solid-and-dashed",
        "M 0 0 L 1 1; M 0.5 0 L 0.6 0.1; M 0.7 0.2 L 0.8 0.3; M 0.9 0.4 L 1 0.5; M 0 0.5 L 0.1 0.6; M 0.2 0.7 L 0.3 0.8; M 0.4 0.9 L 0.5 1",
    ),
    ("diagonal-bands", "M 0 0 L 1 1; M 0.06 0 L 1 0.94; M 0 0.94 L 0.06 1; M 0.12 0 L 1 0.88; M 0 0.88 L 0.12 1"),
    ("diagonal-lines-solid-and-double", "M 0 0 L 1 1; M 0.5 0 L 1 0.5; M 0 0.5 L 0.5 1; M 0.6 0 L 1 0.4; M 0 0.4 L 0.6 1"),
    ("diagonal-dash-dot-lines", "M 0 0 L 0.6 0.6; M 0.75 0.75 L 0.8 0.8"),
    ("diagonal-cross-hatch", "M 0 0 L 1 1; M 1 0 L 0 1"),
    ("diagonal-cross-hatch-dashed", "M 0 0 L 1 1; M 1 0 L 0.75 0.25; M 0.6 0.4 L 0.4 0.6; M 0.25 0.75 L 0 1"),
    ("dashed-lines-iso-02", "M 0 0.5 L 0.6 0.5"),
    ("dashed-lines-iso-03", "M 0 0.5 L 0.4 0.5"),
    ("line", "M 0 0.5 L 1 0.5"),
    ("dash", "M 0 0.25 L 0.5 0.25; M 0.5 0.75 L 1 0.75"),
    ("cross", "M 0.35 0.5 L 0.65 0.5; M 0.5 0.35 L 0.5 0.65"),
    ("angle", "M 0.3 0.7 L 0.3 0.3 L 0.7 0.3"),
    (
        "stars",
        "S 0.25 0.36 0.28 0.29 0.35 0.29 0.29 0.25 0.31 0.18 0.25 0.22 0.19 0.18 0.21 0.25 0.15 0.29 0.22 0.29; S 0.75 0.86 0.78 0.79 0.85 0.79 0.79 0.75 0.81 0.68 0.75 0.72 0.69 0.68 0.71 0.75 0.65 0.79 0.72 0.79",
    ),
    ("triangle", "~G 0.15 0.1 0.35 0.1 0.25 0.35; ~G 0.65 0.6 0.85 0.6 0.75 0.85"),
    ("tessellated-triangles", "M 0 0 L 1 1; M 1 0 L 0 1; M 0 0.5 L 1 0.5"),
    ("zigzag", "M 0 0.3 L 0.5 0.7 L 1 0.3"),
    ("square", "M 0 0 L 1 0; M 0 0 L 0 1"),
    ("box", "M 0 0 L 1 0; M 0 0 L 0 1; ~R 0.25 0.25 0.75 0.75"),
    ("hexagons", "M 0 0.5 L 0.17 0 L 0.5 0 L 0.67 0.5 L 0.5 1 L 0.17 1 L 0 0.5; M 0.67 0.5 L 1 0.5"),
    ("honeycomb", "M 0 0.5 L 0.17 0 L 0.5 0 L 0.67 0.5 L 0.5 1 L 0.17 1 L 0 0.5; M 0.67 0.5 L 1 0.5"),
    ("net", "M 0 0 L 1 0; M 0 0 L 0 1; M 0.5 0 L 0.5 1; M 0 0.5 L 1 0.5"),
    ("net3", "M 0 0 L 1 0; M 0 0 L 1 1; M 1 0 L 0 1"),
    ("grate", "M 0 0.5 L 1 0.5"),
    ("houndstooth", "S 0 0 0.5 0 0.5 0.25 0.75 0.5 0.5 0.5 0.25 0.25 0 0.25; S 0.5 0.5 1 0.5 1 0.75 1 1 0.75 0.75 0.5 0.75"),
    ("dots", "D 0.25 0.25 0.12; D 0.75 0.75 0.12"),
    (
        "parquet",
        "M 0 0 L 1 0; M 0 0 L 0 1; M 0 0.17 L 0.5 0.17; M 0 0.33 L 0.5 0.33; M 0.5 0 L 0.5 1; M 0 0.5 L 1 0.5; M 0.67 0.5 L 0.67 1; M 0.83 0.5 L 0.83 1",
    ),
    ("brass", "M 0 0.25 L 1 0.25; M 0 0.75 L 0.3 0.75; M 0.5 0.75 L 0.8 0.75"),
    ("steel", "M 0 0 L 1 1; M 0.25 0 L 1 0.75; M 0 0.75 L 0.25 1"),
    ("plasti", "M 0 0.1 L 1 0.1; M 0 0.3 L 1 0.3; M 0 0.5 L 1 0.5"),
    ("plast", "M 0.1 0.5 L 0.6 0.5"),
    ("cork", "M 0 0 L 1 1; M 0.3 0.5 L 0.5 0.3; M 0.6 0.8 L 0.8 0.6"),
    ("clay", "M 0 0.2 L 0.3 0.2; M 0 0.4 L 0.3 0.4; M 0 0.6 L 0.3 0.6; M 0.5 0.7 L 0.8 0.7"),
    ("concrete", "~G 0.1 0.1 0.25 0.12 0.15 0.25; ~G 0.6 0.5 0.75 0.55 0.62 0.68; D 0.4 0.8 0.02; D 0.85 0.2 0.02"),
    ("sand-and-concrete", "M 0 0 L 1 1; D 0.7 0.3 0.04; D 0.3 0.7 0.04"),
    ("insulation", "M 0 0.5 A 0.5 0.5 0.25 0.9; M 0.5 0.5 A 1 0.5 0.75 0.1"),
    ("flex", "M 0 0.5 A 0.5 0.5 0.25 0.8"),
    ("trans", "M 0 0.5 L 0.4 0.5"),
    ("roof-tiles", "M 0 0.25 L 0.4 0.25; M 0.5 0.75 L 0.9 0.75"),
    ("earth", "M 0.1 0.1 L 0.4 0.1; M 0.1 0.2 L 0.4 0.2; M 0.1 0.3 L 0.4 0.3; M 0.6 0.6 L 0.6 0.9; M 0.7 0.6 L 0.7 0.9; M 0.8 0.6 L 0.8 0.9"),
    (
        "grass",
        "M 0.3 0.3 L 0.25 0.45; M 0.3 0.3 L 0.3 0.47; M 0.3 0.3 L 0.35 0.45; M 0.75 0.75 L 0.7 0.9; M 0.75 0.75 L 0.75 0.92; M 0.75 0.75 L 0.8 0.9",
    ),
    ("swamp", "M 0.1 0.2 L 0.6 0.2; M 0.35 0.2 L 0.3 0.35; M 0.35 0.2 L 0.35 0.37; M 0.35 0.2 L 0.4 0.35"),
    ("mudstone", "M 0 0.3 L 0.4 0.3; M 0.5 0.3 L 0.8 0.3; M 0.2 0.7 L 0.7 0.7"),
    ("dolomite", "M 0 0.25 L 1 0.25; M 0 0.75 L 1 0.75; M 0.3 0.25 L 0.35 0.75; M 0.8 0.75 L 0.85 1; M 0.8 0 L 0.85 0.25"),
    ("none", ""),
];

/// Draws a line pattern's tile.
pub(super) fn draw_line(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    let Some(line) = line_types::of(short) else {
        help(fig);
        return;
    };
    let size = (facts.metric_mm.0 / 25.4, facts.metric_mm.1 / 25.4);
    let thickness = size.1 / size.0;
    let level = |from: f64, to: f64| vec![Seg::Move(w(from), h(0.5)), Seg::Line(w(to), h(0.5))];
    let stroked = |segs: Vec<Seg>| Path { segs, fill: false, stroke: true, hidden: None };
    let (mut dashes, mut dots) = (Vec::new(), Vec::new());
    for (mark, from, to) in line.marks_of_a_piece(thickness) {
        match mark {
            // The round ends of a stroke stand out by half the line's thickness. A half dash reaches the end of the piece, where the half of the next piece covers its cap.
            Mark::Dash(_) => {
                let begin = if from > 0.0 { from + thickness / 2.0 } else { 0.0 };
                let end = if to < 1.0 { to - thickness / 2.0 } else { 1.0 };
                dashes.push(stroked(level(begin, end)));
            }
            Mark::Dot if from <= 0.0 => dots.extend(half_dot(0.0, 1.0, size)),
            Mark::Dot if to >= 1.0 => dots.extend(half_dot(1.0, -1.0, size)),
            // A band with round ends and hardly any length is a disc. A stroke would keep the size of its dot in a copy that is stretched.
            Mark::Dot => {
                let middle = from.midpoint(to);
                dots.extend(banded(&[stroked(level(middle, middle + thickness * 0.01))], size, size.1, Ends::Round));
            }
        }
    }
    if line.is_dots() {
        // The dots' own line is off (M13, "18. Dot2" and "19. DotX2": LinePattern 0, FillForegnd 0),
        // so each dot is filled in the fill's colour.
        dots.into_iter().for_each(|dot| fig.pen.path(dot));
        fig.cell("FillForegnd", number(0.0));
        // An invisible box gives the tile its painted size.
        looks::words(fig, "^R 0 0 1 1");
    } else if dots.is_empty() {
        dashes.into_iter().for_each(|dash| fig.pen.path(dash));
        looks::words(fig, "^R 0 0 1 1");
    } else {
        // A group draws nothing itself: its dashes and its dots are members, and its tile is its box.
        fig.pen.member(dash_member(dashes));
        fig.pen.member(Member::new("Dots", dots).cell("FillForegnd", number(0.0)).cell("FillPattern", number(1.0)));
    }
}

/// The member of a group that holds the dashes of its piece: their line is the group's, with no weight of its own.
fn dash_member(dashes: Vec<Path>) -> Member {
    let of_the_group = |cell: &str| formula(&format!("Sheet.{MASTER_SHAPE_ID}!{cell}"));
    Member::new("Dashes", dashes)
        .cell("LineColor", of_the_group("LineColor"))
        .cell("LinePattern", of_the_group("LinePattern"))
        .cell("LineWeight", points(0.0))
}

/// Half a dot at an end of the piece: the half of a disc as high as the piece that lies to the side `to` (1 to the right, -1 to the left) of `at`, a share of the piece's width, flat on that
/// end. `size` is the piece in inches.
fn half_dot(at: f64, to: f64, size: (f64, f64)) -> Vec<Path> {
    let (x, half) = (at * size.0, size.1 / 2.0);
    filled(&[arc((x, 0.0), (x + to * half, half), (x, size.1))], size)
}

/// Draws a fill pattern's tile.
pub(super) fn draw_fill(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    if short == "pattern-help" {
        help(fig);
        return;
    }
    match FILLS.iter().find(|(id, _)| *id == short) {
        Some((_, text)) if !text.is_empty() => looks::words(fig, &format!("^R 0 0 1 1; {text}")),
        _ => looks::plain(facts, fig),
    }
}

/// Pattern help: a framed note in DiaCraft's words.
fn help(fig: &mut Figure) {
    looks::outline(fig);
    fig.pen.words("This stencil holds patterns. While it is open, pick one in the Format Shape pane's pattern lists.");
    let _ = E::N(0.0);
}
