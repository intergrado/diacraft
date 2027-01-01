//! Our own drawing of Marketing Diagrams (M18): matrices, step charts, cycles, bands, curves, nested scopes and
//! blocks in our depth effect.
//!
//! * **Spokes** (M10): the circle-spoke diagram draws as many outer circles as its `Number of Circles` row says, evenly round the centre, each joined to it by a spoke.
//! * **Levels** (M10): the triangle and the 3-D pyramid draw as many bands as their `Number of Levels` row says.
//! * Each arrow of Circular arrows holds its words on itself: its text block is pinned on the arrow at the middle angle of its band at the count the group
//!   holds, turned to run along it and never past a quarter turn, and no wider than the ring's band allows. No block is wider than its arrow, and no two overlap.

use diacraft_doc::Cell;

use super::build::{Figure, points};
use super::charting::listed_colour;
use super::kit::{
    self, GROUP, arrow_band, band, block, cell_of, filled, framed, oval, part, poly, polyline, rect, rounded, tidy, tint, unpainted, words,
};
use super::spec::Extra;
use crate::stencil::family_general::figure::{E, Facts, Member, Path, UserValue, f, h, w};
use crate::stencil::maths::SameMaths;

/// Circular arrows' ring: the inner and outer shares of the half box of each arrow's band, where it starts and ends in 60ths of its step on from its place, and the degrees its head
/// reaches ahead of the band.
const ARROW_INNER: f64 = 0.55;
const ARROW_OUTER: f64 = 0.9;
const ARROW_START: f64 = 4.0;
const ARROW_END: f64 = 52.0;
const ARROW_HEAD: f64 = 10.0;
/// An arrow's text block: its height, a share of the group's height; the share of the box from the middle of the ring at which it is pinned, a little inside the middle of the band so that a
/// straight word rides the curve; and half the widest it can be with its four corners on the band, a share of the box.
const ARROW_WORDS_HEIGHT: f64 = 0.04;
const ARROW_WORDS_OUT: f64 = 0.33;
const ARROW_WORDS_HALF_WIDEST: f64 = 0.2828;

const CELLS: [&str; 4] = ["Cell 1", "Cell 2", "Cell 3", "Cell 4"];

const STEPS: [&str; 3] = ["Step 1", "Step 2", "Step 3"];

const ARROW_NECK: f64 = 193.0 / 225.0;

const LEVELS: [&str; 15] = [
    "Level 1", "Level 2", "Level 3", "Level 4", "Level 5", "Level 6", "Level 7", "Level 8", "Level 9", "Level 10", "Level 11", "Level 12",
    "Level 13", "Level 14", "Level 15",
];

const CIRCLES: [&str; 15] = [
    "Circle 1",
    "Circle 2",
    "Circle 3",
    "Circle 4",
    "Circle 5",
    "Circle 6",
    "Circle 7",
    "Circle 8",
    "Circle 9",
    "Circle 10",
    "Circle 11",
    "Circle 12",
    "Circle 13",
    "Circle 14",
    "Circle 15",
];

/// How deep the blocks' top and side faces reach back, as a share of the box.
const BLOCK_DEPTH: f64 = 0.12;

/// A cell of a matrix in a tint of the accent `n`, with its words.
fn cell(name: &'static str, frame: (f64, f64, f64, f64), n: usize, text: &'static str) -> Member {
    words(filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(n, 55)), text, 10.0)
}

/// A label that hides when the menu's Hide Labels is chosen: no figure, its words only.
fn label(name: &'static str, frame: (f64, f64, f64, f64), text: &'static str) -> Member {
    words(part(name, frame, vec![unpainted()]), text, 9.0)
}

/// A formula hiding part `n` of a group whose count is `User.Count`.
fn past(n: usize) -> String {
    format!("{GROUP}!User.Count<{n}")
}

/// The text block of arrow `k` of Circular arrows. The member's frame is the group's box, so its `Width` and `Height` are the group's.
fn words_on_arrow(member: Member, k: usize) -> Member {
    let count = format!("MAX(3,MIN(6,{GROUP}!User.Count))");
    // The middle of the band, clockwise from the top: the place of arrow `k` and half the way from its band's start to its end, in steps.
    let place = format!("({}+{})", k.saturating_sub(1), tidy((ARROW_START + ARROW_END) / 120.0));
    let angle = format!("PI()/2-2*PI()/{count}*{place}");
    let (sin, cos) = (format!("SIN({angle})"), format!("COS({angle})"));
    // Half the angle the arrow spans from its start to its tip: half its band of the step and half its head.
    let half = format!("PI()*{}/{count}+PI()*{}", tidy((ARROW_END - ARROW_START) / 60.0), tidy(ARROW_HEAD / 360.0));
    // Half the block's width, as a share of the box: half the arrow's chord on the middle of its band, and no more than the band holds.
    let middle = tidy((ARROW_INNER + ARROW_OUTER) / 4.0);
    let wide = format!("MIN({middle}*SIN({half}),{ARROW_WORDS_HALF_WIDEST})");
    // The tangent of the ring's ellipse at the angle runs as (-Width*SIN, Height*COS), turned here to point to the right, so that no word stands on its head; its length scales the width.
    let long = format!("SQRT((Width*{sin})^2+(Height*{cos})^2)");
    let block = [
        ("TxtPinX", format!("Width*(0.5+{ARROW_WORDS_OUT}*{cos})"), "IN"),
        ("TxtPinY", format!("Height*(0.5+{ARROW_WORDS_OUT}*{sin})"), "IN"),
        ("TxtWidth", format!("2*{long}*{wide}"), "IN"),
        ("TxtHeight", format!("Height*{ARROW_WORDS_HEIGHT}"), "IN"),
        ("TxtLocPinX", "TxtWidth*0.5".to_owned(), "IN"),
        ("TxtLocPinY", "TxtHeight*0.5".to_owned(), "IN"),
        ("TxtAngle", format!("ATAN2(-Height*{cos}*SIGN({sin}),Width*ABS({sin}))"), "DEG"),
    ];
    let member =
        block.into_iter().fold(member, |member, (name, formula, unit)| member.cell(name, Cell::with_formula(&formula, None).with_unit(unit)));
    ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].into_iter().fold(member, |member, name| member.cell(name, points(0.0)))
}

fn count_row(fig: &mut Figure, row: &str, from: usize, to: usize) {
    let items = (from..=to).map(|n| n.to_string()).collect::<Vec<_>>().join(";");
    fig.pen.user("Count", UserValue::Number(f(format!("LOOKUP(Prop.{row},\"{items}\")+{from}"))));
}

#[expect(clippy::too_many_lines, reason = "drawing table: one arm per figure")]
pub(super) fn draw(facts: &'static Facts, _extra: &'static Extra, fig: &mut Figure) {
    let id = facts.id;
    match id {
        "marketing.matrix" => {
            for (k, name) in CELLS.into_iter().enumerate() {
                fig.pen.member(cell(name, cell_of((0.0, 0.0, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.0), k + 1, "text"));
            }
            for (name, frame, upright) in [
                ("Top 1", (0.0, 1.12, 0.5, 1.4), false),
                ("Top 2", (0.5, 1.12, 1.0, 1.4), false),
                ("Left 1", (-0.25, 0.5, -0.075, 1.0), true),
                ("Left 2", (-0.25, 0.0, -0.075, 0.5), true),
            ] {
                fig.pen.member(boxed_label(name, frame, "text", 9.0, upright));
            }
        }
        "marketing.3-d-matrix" | "marketing.3-d-matrix-with-labels" => three_d_matrix(fig, id.ends_with("with-labels")),
        "marketing.swot" => {
            for (k, name) in ["Strengths", "Weaknesses", "Opportunities", "Threats"].into_iter().enumerate() {
                let frame = cell_of((0.0, 0.0, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.03);
                fig.pen.member(filled(part(CELLS[k], frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(k + 1, 60)));
                let (x0, _, x1, y1) = frame;
                fig.pen.member(words(part(name, (x0, tidy(y1 - 0.09), x1, y1), vec![unpainted()]), name, 11.0));
            }
        }
        "marketing.ansoff-matrix" => {
            for (k, name) in ["Market Penetration", "Product Development", "Market Development", "Diversification"].into_iter().enumerate() {
                fig.pen.member(cell(CELLS[k], cell_of((0.15, 0.0, 1.0, 0.85), 2, 2, 1 - k / 2, k % 2, 0.02), k + 1, name));
            }
            fig.pen.member(part(
                "Arrows",
                (0.0, 0.0, 1.0, 1.0),
                vec![polyline(&[(0.15, 0.92), (1.0, 0.92)]), polyline(&[(0.07, 0.0), (0.07, 0.85)])],
            ));
            fig.pen.member(label("Products", (0.15, 0.93, 1.0, 1.0), "Products"));
            fig.pen.member(kit::upright(label("Markets", (0.0, 0.0, 0.06, 0.85), "Markets")));
        }
        "marketing.boston-matrix" => {
            fig.pen.member(part(
                "Grid",
                (0.15, 0.15, 1.0, 1.0),
                (1..4)
                    .flat_map(|k| {
                        let s = f64::from(k) / 4.0;
                        [polyline(&[(s, 0.0), (s, 1.0)]), polyline(&[(0.0, s), (1.0, s)])]
                    })
                    .collect(),
            ));
            for (k, name) in ["Question Marks", "Stars", "Dogs", "Cash Cows"].into_iter().enumerate() {
                fig.pen.member(cell(CELLS[k], cell_of((0.15, 0.15, 1.0, 1.0), 2, 2, k / 2, k % 2, 0.04), k + 1, name));
            }
            fig.pen.member(label("Share", (0.15, 0.0, 1.0, 0.13), "Relative market share"));
            fig.pen.member(kit::upright(label("Growth", (0.0, 0.15, 0.13, 1.0), "Market growth rate")));
        }
        "marketing.market-share" => fig.pen.path(oval(0.0, 0.0, 1.0, 1.0)),
        "marketing.position-map" => {
            fig.pen.member(part("Axes", (0.0, 0.0, 1.0, 1.0), vec![polyline(&[(0.5, 0.06), (0.5, 0.94)]), polyline(&[(0.06, 0.5), (0.94, 0.5)])]));
            // Where the drawing writes them: past the ends of the upright axis, and under the ends of the level one.
            for (name, frame, text) in [
                ("High 1", (0.35, 0.927, 0.65, 0.987), "High"),
                ("Low 1", (0.35, 0.013, 0.65, 0.073), "Low"),
                ("Low 2", (0.021, 0.44, 0.161, 0.5), "Low"),
                ("High 2", (0.829, 0.44, 0.969, 0.5), "High"),
            ] {
                fig.pen.member(label(name, frame, text));
            }
        }
        "marketing.step-chart" => {
            let columns = [(0.0, 0.25), (0.375, 0.625), (0.75, 1.0)];
            for (from, to) in [(0.25, 0.375), (0.625, 0.75)] {
                let (wide, middle) = (0.75 * (to - from), (from + to) / 2.0);
                for (y0, y1) in arrow_heights() {
                    fig.pen.member(part("Arrow", (tidy(middle - wide / 2.0), y0, tidy(middle + wide / 2.0), y1), vec![arrow_path()]));
                }
            }
            for (k, (x0, x1)) in columns.into_iter().enumerate() {
                fig.pen.member(filled(part("Block", (x0, 0.0, x1, 0.642857), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(k + 1, 40)));
            }
            for (k, name) in STEPS.into_iter().enumerate() {
                let (x0, x1) = columns[k];
                let label = boxed_label(name, (x0, 0.714286, x1, 1.0), name, 10.0, false);
                if k == 2 {
                    fig.text_member(label);
                } else {
                    fig.pen.member(label);
                }
            }
        }
        "marketing.add-on-step" => {
            for (y0, y1) in arrow_heights() {
                fig.pen.member(part("Arrow", (1.0 / 24.0, y0, 7.0 / 24.0, y1), vec![arrow_path()]));
            }
            fig.pen.member(filled(part("Step", (1.0 / 3.0, 0.0, 1.0, 0.642857), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(4, 40)));
            fig.text_member(boxed_label("Label", (1.0 / 3.0, 0.714286, 1.0, 1.0), "Step x", 10.0, false));
        }
        "marketing.circular-arrows" => {
            count_row(fig, "subtype", 2, 15);
            for k in 1..=6usize {
                // The arrow's path for each count of arrows it can be one of, the starts `360 / count` degrees apart round the circle; the one for the count the group holds is drawn. Each is a curved
                // arrow whose head points clockwise (the way the arrows are numbered), so that they chase each other round the circle (M18).
                let paths = (k.max(3)..=6)
                    .map(|count| {
                        #[expect(clippy::cast_precision_loss, reason = "six arrows")]
                        let (step, place) = (360.0 / count as f64, k as f64 - 1.0);
                        let from = 90.0 - place * step;
                        arrow_band(ARROW_INNER, ARROW_OUTER, 0.1, from - step * ARROW_START / 60.0, from - step * ARROW_END / 60.0, ARROW_HEAD)
                            .hidden_when(format!("OR({},MAX(3,MIN(6,{GROUP}!User.Count))<>{count})", past(k)))
                    })
                    .collect();
                let arrow =
                    filled(part(CIRCLES[k - 1], (0.0, 0.0, 1.0, 1.0), paths), &tint(k, 40)).cell("HideText", Cell::with_formula(&past(k), None));
                fig.pen.member(words_on_arrow(arrow, k));
            }
        }
        "marketing.circle-spoke-diagram" => spokes(fig),
        "marketing.triangle" | "marketing.3-d-pyramid" => levels(fig, id == "marketing.3-d-pyramid"),
        "marketing.plc" | "marketing.adoption-process" | "marketing.normal-curve" => curve_chart(fig, id),
        "marketing.scope-1" | "marketing.scope-2" => {
            let round = id == "marketing.scope-1";
            for (k, name) in ["Product", "Promotion", "Price", "Place", "Target market"].into_iter().enumerate() {
                #[expect(clippy::cast_precision_loss, reason = "five rings")]
                let inset = k as f64 * 0.1;
                let outline = if round { oval(0.0, 0.0, 1.0, 1.0) } else { rounded(0.0, 0.0, 1.0, 1.0, 0.12) };
                let text = ["product", "promotion", "price", "place", "target market"][k];
                let member = filled(part(name, (tidy(inset), tidy(inset), tidy(1.0 - inset), tidy(1.0 - inset)), vec![outline]), &tint(k + 1, 40));
                fig.pen.member(words(
                    member.cell("TxtPinY", Cell::with_formula(if k == 4 { "Height*0.5" } else { "Height*0.93" }, None)),
                    text,
                    10.0,
                ));
            }
        }
        "marketing.marketing-mix" => {
            for (k, (name, from)) in [("Product", 90.0), ("Promotion", 0.0), ("Price", 270.0), ("Distribution", 180.0)].into_iter().enumerate() {
                fig.pen.member(words(
                    filled(part(name, (0.0, 0.0, 1.0, 1.0), vec![band(0.68, 1.0, from - 44.0, from + 44.0)]), &tint(k + 1, 40)),
                    name,
                    10.0,
                ));
            }
            fig.pen.member(words(
                filled(part("Customers", (0.17, 0.17, 0.83, 0.83), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(5, 30)),
                "Customers",
                12.0,
            ));
        }
        "marketing.market-analysis" => {
            fig.pen.member(filled(part("Top", (0.0, 0.8, 1.0, 1.0), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(1, 60)));
            fig.pen.member(filled(part("Bottom", (0.0, 0.0, 1.0, 0.2), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(1, 60)));
            fig.pen.member(filled(part("Left", (0.0, 0.2, 0.125, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(2, 60)));
            fig.pen.member(filled(part("Right", (0.875, 0.2, 1.0, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]), &tint(2, 60)));
            fig.pen.member(part("Centre", (0.125, 0.2, 0.875, 0.8), vec![rect(0.0, 0.0, 1.0, 1.0)]));
        }
        "marketing.venn-diagram" => {
            for (k, frame) in [(0.0, 0.3, 0.64, 1.0), (0.36, 0.3, 1.0, 1.0), (0.18, 0.0, 0.82, 0.7)].into_iter().enumerate() {
                let circle = filled(part(["Set 1", "Set 2", "Set 3"][k], frame, vec![oval(0.0, 0.0, 1.0, 1.0)]), &kit::accent(k + 1));
                fig.pen.member(circle.cell("FillForegndTrans", Cell::with_formula("50%", None)));
            }
        }
        "marketing.3-d-box" | "marketing.divided-3-d-box" | "marketing.patterned-block" | "marketing.colored-block" => {
            let colour = if id.ends_with("box") { kit::accent(1) } else { listed_colour(&format!("{GROUP}!Prop.Color")) };
            let [top, mut side, mut front] = block("Front", BLOCK_DEPTH, &colour, (0.0, 0.0, 1.0, 1.0));
            // The divided box's divider goes across the front face and on over the side, on the faces, which would hide it from behind.
            if id == "marketing.divided-3-d-box" {
                let (across, depth) = (0.5 * (1.0 - BLOCK_DEPTH), BLOCK_DEPTH);
                front.paths.push(polyline(&[(0.0, 0.5), (1.0, 0.5)]));
                side.paths.push(polyline(&[(0.0, across), (1.0, across + depth)]));
            }
            fig.pen.member(top);
            fig.pen.member(side);
            // The patterned block's front is hatched by lines of its own, which every program draws (a fill pattern is not drawn alike everywhere).
            let front = if id == "marketing.patterned-block" {
                let mut front = front;
                // Seven hatch lines across the face, so that the face is eight paths, as many as the window reads of a shape.
                front.paths.extend((1..8).map(|k| {
                    let s = f64::from(k) / 4.0;
                    if s <= 1.0 { polyline(&[(s, 0.0), (0.0, s)]) } else { polyline(&[(1.0, s - 1.0), (s - 1.0, 1.0)]) }
                }));
                front
            } else {
                front
            };
            let text = if id.ends_with("block") { "TEXT" } else { "Text" };
            fig.text_member(words(front, text, 10.0));
        }
        "marketing.3-d-circle" => {
            let colour = listed_colour(&format!("{GROUP}!Prop.Color"));
            fig.pen.member(filled(part("Edge", (0.0, 0.0, 1.0, 0.9), vec![oval(0.0, 0.0, 1.0, 1.0)]), &format!("SHADE({colour},35)")));
            fig.text_member(words(filled(part("Face", (0.0, 0.1, 1.0, 1.0), vec![oval(0.0, 0.0, 1.0, 1.0)]), &colour), "Text", 10.0));
        }
        "marketing.rectangle" => fig.pen.path(rect(0.0, 0.0, 1.0, 1.0)),
        "marketing.circle" => fig.pen.path(oval(0.0, 0.0, 1.0, 1.0)),
        _ => fig.pen.path(rect(0.0, 0.0, 1.0, 1.0)),
    }
}

/// The circle-spoke diagram: up to fifteen outer circles round the centre.
fn spokes(fig: &mut Figure) {
    count_row(fig, "subtype", 2, 15);
    let mut lines = Vec::new();
    for k in 1..=15usize {
        // Circle k stands at the share k of a turn of the count, from the top.
        let angle = format!("(PI()/2-2*PI()*({}-1)/{GROUP}!User.Count)", k);
        let (cx, cy) = (format!("{GROUP}!Width*(0.5+0.36*COS{angle})"), format!("{GROUP}!Height*(0.5+0.36*SIN{angle})"));
        let frame = [cx, cy, format!("{GROUP}!Width*0.24"), format!("{GROUP}!Height*0.24")];
        let circle = framed(CIRCLES[k - 1], frame, vec![oval(0.0, 0.0, 1.0, 1.0).hidden_when(past(k))]);
        fig.pen.member(filled(circle, &tint((k - 1) % 6 + 1, 45)).cell("HideText", Cell::with_formula(&past(k), None)));
        lines.push(
            Path::from(w(0.5), h(0.5))
                .line(f(format!("Width*(0.5+0.36*COS{angle})")), f(format!("Height*(0.5+0.36*SIN{angle})")))
                .open()
                .hidden_when(past(k)),
        );
    }
    let whole = [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")];
    for member in kit::in_chunks(&["Spokes 1", "Spokes 2"], &whole, lines) {
        fig.pen.member(member);
    }
    fig.text_member(filled(part("Centre", (0.36, 0.36, 0.64, 0.64), vec![oval(0.0, 0.0, 1.0, 1.0)]), &tint(1, 25)));
}

/// The triangle and the 3-D pyramid: as many level bands as `Number of Levels` says, the bands sharing the height.
fn levels(fig: &mut Figure, three_d: bool) {
    let most = if three_d { 10 } else { 15 };
    let items = (1..=most).map(|n| n.to_string()).collect::<Vec<_>>().join(";");
    fig.pen.user("Count", UserValue::Number(f(format!("LOOKUP(Prop.Rows,\"{items}\")+1"))));
    let right = if three_d { 0.8 } else { 1.0 };
    for k in 1..=most {
        // Band k from the bottom spans the shares (k-1)/n to k/n of the height; its half width at a height share y is the half base times 1 - y.
        let y0 = format!("({}-1)/{GROUP}!User.Count", k);
        let y1 = format!("{}/{GROUP}!User.Count", k);
        let half = |y: &str| format!("{}*(1-({y}))", right / 2.0);
        let x = |sign: &str, y: &str| f(format!("Width*({}{sign}{})", right / 2.0, half(y)));
        let path = Path::from(x("-", &y0), f(format!("Height*{y0}")))
            .line(x("+", &y0), f(format!("Height*{y0}")))
            .line(x("+", &y1), f(format!("Height*{y1}")))
            .line(x("-", &y1), f(format!("Height*{y1}")))
            .line(x("-", &y0), f(format!("Height*{y0}")))
            .hidden_when(past(k));
        let band = framed(
            LEVELS[k - 1],
            [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")],
            vec![path],
        );
        let colour = if three_d { listed_colour(&format!("{GROUP}!Prop.Color")) } else { tint((k - 1) % 6 + 1, 40) };
        fig.pen.member(filled(band, &colour).cell("HideText", Cell::with_formula(&past(k), None)));
    }
    if three_d {
        let side = poly(&[(0.4, 0.0), (0.8, 0.0), (0.95, 0.12), (0.4, 1.0)]);
        fig.pen
            .member(filled(part("Side", (0.0, 0.0, 1.0, 1.0), vec![side]), &format!("SHADE({},35)", listed_colour(&format!("{GROUP}!Prop.Color")))));
    }
}

/// The product life cycle, the adoption process and the normal curve: a curve over a time axis with dividers and labels.
fn curve_chart(fig: &mut Figure, id: &str) {
    let points: Vec<(f64, f64)> = (0..=20)
        .map(|k| {
            let x = f64::from(k) / 20.0;
            let y = match id {
                "marketing.plc" => (x * 3.2).same_sin().max(0.0) * (1.0 - 0.3 * x),
                _ => {
                    let t = (x - 0.5) * 5.0;
                    (-t * t / 2.0).same_exp()
                }
            };
            (x, tidy(0.12 + 0.72 * y))
        })
        .collect();
    fig.pen.member(part("Axis", (0.0, 0.0, 1.0, 1.0), vec![polyline(&[(0.0, 0.12), (1.0, 0.12)]), polyline(&points)]));
    let (names, dividers): (&[&'static str], &[f64]) = match id {
        "marketing.plc" => (&["Introductory Stage", "Growth Stage", "Maturity Stage", "Decline Stage"], &[0.2, 0.42, 0.72]),
        "marketing.adoption-process" => (&["Innovators", "Early Adopters", "Early Majority", "Late Majority", "Laggards"], &[0.16, 0.34, 0.5, 0.66]),
        _ => (&["Text", "Text", "Text", "Text"], &[0.25, 0.5, 0.75]),
    };
    fig.pen.member(part("Dividers", (0.0, 0.0, 1.0, 1.0), dividers.iter().map(|x| polyline(&[(*x, 0.12), (*x, 0.86)])).collect()));
    let mut left = 0.0;
    for (k, name) in names.iter().enumerate() {
        let right = dividers.get(k).copied().unwrap_or(1.0);
        fig.pen.member(label(LEVELS[k], (tidy(left), 0.0, tidy(right), 0.11), name));
        left = right;
    }
    let title = match id {
        "marketing.plc" => "Total Market Sales",
        "marketing.adoption-process" => "Technology Adoption Process",
        _ => "Title",
    };
    fig.text_member(label("Title", (0.0, 0.88, 1.0, 1.0), title));
}

/// A plain rectangle like the cells, with its words, turned up for a label down the left side.
fn boxed_label(name: &'static str, frame: (f64, f64, f64, f64), text: &'static str, points: f64, upright: bool) -> Member {
    let member = words(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), text, points);
    if upright { kit::upright(member) } else { member }
}

/// The heights of the two arrows of the charts, the lower and the upper.
fn arrow_heights() -> [(f64, f64); 2] {
    [(2.0 / 7.0, 3.0 / 7.0), (11.0 / 14.0, 13.0 / 14.0)]
}

/// The right-pointing arrow of the chart, in shares of its own box: half as thick in its shaft as at its head, the head 1 mm long.
fn arrow_path() -> Path {
    poly(&[(0.0, 0.25), (ARROW_NECK, 0.25), (ARROW_NECK, 0.0), (1.0, 0.5), (ARROW_NECK, 1.0), (ARROW_NECK, 0.75), (0.0, 0.75)])
}

/// The whole box of the group, as a member's frame.
fn whole_box() -> [String; 4] {
    [format!("{GROUP}!Width*0.5"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width"), format!("{GROUP}!Height")]
}

/// A share of the side `of`, as a formula of the member.
fn side_share(share: f64, of: &str) -> String {
    let share = tidy(share);
    if (share - 1.0).abs() < 1e-9 {
        of.to_owned()
    } else if share.abs() < 1e-9 {
        "0".to_owned()
    } else if share < 0.0 {
        format!("-{of}*{}", tidy(-share))
    } else {
        format!("{of}*{share}")
    }
}

/// The right and lower sides of a corner block whose front is `frame`, both 0.061 of the width deep.
fn corner_side(x0: f64, y0: f64, x1: f64, y1: f64) -> Path {
    let depth = "Width*0.061";
    let x = |share: f64| side_share(share, "Width");
    let y = |share: f64| side_share(share, "Height");
    let plus = |side: &str| if side == "0" { depth.to_owned() } else { format!("{side}+{depth}") };
    let minus = |side: &str| if side == "0" { format!("-{depth}") } else { format!("{side}-{depth}") };
    let (x0, x1, y0, y1) = (x(x0), x(x1), y(y0), y(y1));
    let at = |px: String, py: String| (E::F(px), E::F(py));
    Path::polygon(vec![
        at(x1.clone(), y0.clone()),
        at(x1.clone(), y1.clone()),
        at(plus(&x1), minus(&y1)),
        at(plus(&x1), minus(&y0)),
        at(plus(&x0), minus(&y0)),
        at(x0, y0),
    ])
}

/// The four corner blocks of the 3-D matrix, and its four label blocks when `labels` is true.
fn three_d_matrix(fig: &mut Figure, labels: bool) {
    let fronts = [(0.0, 0.571429, 0.45, 1.0), (0.55, 0.571429, 1.0, 1.0), (0.0, 0.0, 0.45, 0.428571), (0.55, 0.0, 1.0, 0.428571)];
    for (k, (name, frame)) in CELLS.into_iter().zip(fronts).enumerate() {
        let colour = kit::accent(k + 1);
        let side = framed("Side", whole_box(), vec![corner_side(frame.0, frame.1, frame.2, frame.3)]);
        fig.pen.member(filled(side, &format!("SHADE({colour},30)")));
        fig.pen.member(words(filled(part(name, frame, vec![rect(0.0, 0.0, 1.0, 1.0)]), &colour), "text", 10.0));
    }
    if labels {
        for (name, frame, upright) in [
            ("Top 1", (0.0, 1.142857, 0.45, 1.428571), false),
            ("Top 2", (0.55, 1.142857, 1.0, 1.428571), false),
            ("Left 1", (-0.3, 0.571429, -0.1, 1.0), true),
            ("Left 2", (-0.3, 0.0, -0.1, 0.428571), true),
        ] {
            let side = framed("Side", whole_box(), vec![corner_side(frame.0, frame.1, frame.2, frame.3)]);
            fig.pen.member(filled(side, &format!("SHADE({GROUP}!FillForegnd,30)")));
            fig.pen.member(boxed_label(name, frame, "text", 9.0, upright));
        }
    }
}
