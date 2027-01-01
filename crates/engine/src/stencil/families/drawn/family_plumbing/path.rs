//! A path of a part's figure, written into the cells of a `Geometry` section.
//!
//! A place is given from `J`, the crossing of the part's axes, x to the right and y up, for the part as it is not swapped. The rows `JX` and `JY`
//! hold the place of `J` in the shape's box, and `Side` is -1 while the part is swapped and 1 otherwise: an x is `User.JX+User.Side*(x)`, a bow
//! `User.Side*(bow)` and a y `User.JY+y`. A swapped part is thus the mirror image, with no `FlipX`.
//!
//! A cell of the box and of an end that differs between the views of a part is chosen by `User.View` ([`chosen`]).

mod length;

use std::f64::consts::FRAC_1_SQRT_2;

pub(super) use length::Length;

use diacraft_doc::{Cell, Section, Value};

use crate::stencil::{flagged_section, plain, put, row};

/// One step of the pen.
#[derive(Clone, Debug)]
pub(super) enum Step {
    /// `MoveTo`: lifts the pen.
    Mv(At),
    /// `LineTo`.
    Ln(At),
    /// `ArcTo`, with the bow positive to the right of the way drawn.
    Arc { to: At, bow: Length },
}

/// An end of a part: the middle of its face and the direction in which a pipe leaves it.
#[derive(Clone, Debug)]
pub(super) struct End {
    pub at: At,
    pub dir: (f64, f64),
}

/// A place of a figure, from `J`.
pub(super) type At = (Length, Length);

/// A formula of a length with no value yet, which the build of the master works out.
pub(super) fn formula(text: &str, unit: &'static str) -> Cell {
    Cell::with_formula(text, None).with_unit(unit)
}

/// `Side` times `length`: the length, or its opposite while the part is swapped.
fn sided(length: &Length) -> String {
    format!("User.Side*({})", length.alone())
}

/// The formulas of the cells `X` and `Y` of a place.
fn coordinates((x, y): &At) -> [String; 2] {
    let across = if x.signed().is_empty() { "User.JX".to_owned() } else { format!("User.JX+{}", sided(x)) };
    [across, format!("User.JY{}", y.signed())]
}

/// The cells `X` and `Y` of a place.
fn place(at: &At, unit: &'static str) -> [(&'static str, Cell); 2] {
    let [x, y] = coordinates(at);
    [("X", formula(&x, unit)), ("Y", formula(&y, unit))]
}

/// The formula that says `side` from the side and `views[i]` while `User.View` is `i + 1`: `side` alone where they all say the same. A view the part does
/// not have is the side's.
pub(super) fn chosen(side: &str, views: &[String]) -> String {
    if views.iter().all(|view| view == side) {
        return side.to_owned();
    }
    let numbered: Vec<(u32, &String)> = (1_u32..).zip(views).collect();
    numbered.into_iter().rev().fold(side.to_owned(), |otherwise, (at, view)| format!("IF(User.View={at},{view},{otherwise})"))
}

/// The `Geometry` section `ix` that draws `steps`: a filled path, or strokes with no fill.
pub(super) fn section(ix: u32, fill: bool, steps: &[Step], unit: &'static str) -> Section {
    let mut section = flagged_section(ix, fill);
    for (at, step) in (1_u32..).zip(steps) {
        section.append_row(match step {
            Step::Mv(to) => row(at, Some("MoveTo"), place(to, unit).into()),
            Step::Ln(to) => row(at, Some("LineTo"), place(to, unit).into()),
            Step::Arc { to, bow } => {
                let [x, y] = place(to, unit);
                row(at, Some("ArcTo"), vec![x, y, ("A", formula(&sided(bow), unit))])
            }
        });
    }
    section
}

/// Hides the section while `formula` holds: the sections of the views that are not shown.
pub(super) fn hide(section: &mut Section, formula: &str) {
    put(&mut section.cells, "NoShow", Cell::with_formula(formula, None));
}

/// The formula of `DirX`: nothing, or a share of the side the part looks to.
fn across(dir: f64) -> String {
    let sign = if dir < 0.0 { "-" } else { "" };
    if dir == 0.0 { "0".to_owned() } else { format!("{sign}User.Side*{}", dir.abs()) }
}

/// The cell of a direction whose formula is `text` from the side and `views` from the other ways; `constant` where they all say what the side does.
fn direction(text: &str, views: &[String], constant: Cell) -> Cell {
    let held = chosen(text, views);
    if held == text { constant } else { Cell::with_formula(&held, None) }
}

/// The `Connection` section of the ends, in their order, each inward and outward: `side` from the side, and those of `views` at the same place from the
/// others.
pub(super) fn points(side: &[End], views: &[&[End]], unit: &'static str) -> Section {
    let mut section = Section::new("Connection", None);
    for (at, (ix, end)) in (0_u32..).zip(side).enumerate() {
        // Every look has the same ends; one that lacked an end would keep the side's.
        let seen: Vec<&End> = views.iter().map(|ends| ends.get(at).unwrap_or(end)).collect();
        let [x, y] = coordinates(&end.at);
        let (xs, ys): (Vec<String>, Vec<String>) = seen.iter().map(|end| coordinates(&end.at)).map(|[x, y]| (x, y)).unzip();
        let sideways: Vec<String> = seen.iter().map(|end| across(end.dir.0)).collect();
        let upward: Vec<String> = seen.iter().map(|end| end.dir.1.to_string()).collect();
        let level = across(end.dir.0);
        let whole = if level == "0" { plain(0.0) } else { Cell::with_formula(&level, None) };
        let up = Cell::constant(Value::from_number(end.dir.1).unwrap_or_else(|| Value::from_text("0")));
        section.append_row(row(
            ix,
            None,
            vec![
                ("X", formula(&chosen(&x, &xs), unit)),
                ("Y", formula(&chosen(&y, &ys), unit)),
                ("DirX", direction(&level, &sideways, whole)),
                ("DirY", direction(&end.dir.1.to_string(), &upward, up)),
                ("Type", plain(2.0)),
            ],
        ));
    }
    section
}

/// The bow of an arc of a quarter turn of the radius `radius`.
pub(super) fn quarter_bow(radius: Length) -> Length {
    radius * (1.0 - FRAC_1_SQRT_2)
}

/// The path through `places`, by straight lines.
pub(super) fn line(places: impl IntoIterator<Item = At>) -> Vec<Step> {
    places.into_iter().map(Step::Ln).collect()
}

/// The steps back over the mirror image of `steps`, for the left side of a part whose right side they draw: the same places in reverse
/// order with the opposite x. An arc keeps its bow, since the way back and the mirror each turn it round. The first step's place is where the way
/// back ends.
pub(super) fn mirrored(steps: &[Step]) -> Vec<Step> {
    let flip = |(x, y): &At| (-x.clone(), y.clone());
    let place = |step: &Step| match step {
        Step::Mv(to) | Step::Ln(to) | Step::Arc { to, .. } => flip(to),
    };
    let mut back: Vec<Step> = steps.last().map(|last| Step::Ln(place(last))).into_iter().collect();
    for pair in steps.windows(2).rev() {
        let [from, step] = pair else { continue };
        back.push(match step {
            Step::Arc { bow, .. } => Step::Arc { to: place(from), bow: bow.clone() },
            Step::Mv(_) | Step::Ln(_) => Step::Ln(place(from)),
        });
    }
    back
}

/// The strokes between pairs of places.
pub(super) fn strokes(pairs: impl IntoIterator<Item = (At, At)>) -> Vec<Step> {
    pairs.into_iter().flat_map(|(from, to)| [Step::Mv(from), Step::Ln(to)]).collect()
}
