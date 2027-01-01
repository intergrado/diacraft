//! The form of the masters that a share of their box cannot measure: a line or a mark of no height, and a figure that stands past its box.
//!
//! A line is read on the page and moved, as its drawing is, to the corner of its own bounds and measured by the longer side of them: its form is held, and `same_look` holds its size.
//! A lifeline's stem and figure stand past its box, so its places are laid into the drawing's box by the place the shape's box has there, and measured against that.

use super::*;

/// The drawn masters that have no box of their own to be measured against, and the path of the drawing that the master draws with its line end, which is no row of its figure.
const ON_THE_PAGE: [(&str, Option<usize>); 10] = [
    ("annotations.reference-callout-1", None),
    ("arrows.flexible", None),
    ("charting.graph-scale", None),
    ("connectors.single-arrowhead", None),
    ("dimensioning-engineering.ordinate-multi-horizontal", None),
    ("dimensioning-engineering.ordinate-multi-vertical", None),
    ("drawing-tools.right-triangle-angle-hypotenuse", None),
    ("drawing-tools.sector-numeric", None),
    ("memory-objects.range-label", None),
    ("tqm.effect", Some(1)),
];

/// The masters whose figure stands past its box: the id, the height of the drawing and the drawing's height at the box's lower edge, in the drawing's units, and the path
/// that stands for a name's place, which the master leaves out (the box under an actor is the place of its name, hidden as the notation has it).
const PAST_THE_BOX: [(&str, f64, f64, Option<usize>); 2] =
    [("uml-sequence.lifeline", 400.0, 35.43, None), ("uml-sequence.actor-lifeline", 448.0, 83.43, Some(1))];

/// The callout whose line is shorter on a US page while its circle is not: its drawing is that of the metric drop.
const SHORT_ON_US_PAGES: &str = "annotations.reference-callout-1";

/// The height of a lifeline's head box in the drawing's units.
const HEAD: f64 = 35.43;

/// Whether this module compares the master `id`, and the check of the shares of the box leaves it.
pub(super) fn covers(id: &str) -> bool {
    ON_THE_PAGE.iter().any(|(held, _)| *held == id) || PAST_THE_BOX.iter().any(|(held, ..)| *held == id)
}

/// The points of the master `id` on the page, in inches from its parent's origin.
fn on_the_page(id: &str) -> Vec<Point> {
    let mut doc = Document::new_blank();
    let units = if id == SHORT_ON_US_PAGES { Units::Metric } else { Units::of_drawing(Some(&doc)) };
    let copy = ensure_master_in(&mut doc, find_any(id).unwrap(), units).unwrap();
    let at = ShapeRef::top(Owner::Master(copy), 0);
    let form = Form { res: Resolver::new(&doc), worked: Worked::new(&doc) };
    let mut points = Vec::new();
    form.read(&at, Affine::IDENTITY, &mut points);
    points
}

/// The width and height of the view box of the drawing `id`, in inches.
fn view_of(id: &str) -> (f64, f64) {
    let stencil = id.split('.').next().unwrap();
    let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../assets/stencil-art/{stencil}/{id}.svg"));
    let text = std::fs::read_to_string(file).unwrap();
    let held = text.split_once("viewBox=\"").unwrap().1.split_once('"').unwrap().0;
    let numbers: Vec<f64> = held.split_ascii_whitespace().map(|n| n.parse().unwrap()).collect();
    (numbers[2] / 100.0, numbers[3] / 100.0)
}

/// `points` moved to the corner of their bounds and measured by the longer side of them.
fn settled(points: &[Point]) -> Vec<Point> {
    let low = points.iter().fold(Point::new(f64::INFINITY, f64::INFINITY), |a, p| Point::new(a.x.min(p.x), a.y.min(p.y)));
    let high = points.iter().fold(Point::new(f64::NEG_INFINITY, f64::NEG_INFINITY), |a, p| Point::new(a.x.max(p.x), a.y.max(p.y)));
    let long = (high.x - low.x).max(high.y - low.y).max(1e-9);
    points.iter().map(|p| Point::new((p.x - low.x) / long, (p.y - low.y) / long)).collect()
}

/// What differs between the form `wanted` and the form `made`, in words.
fn differences(id: &str, wanted: &[Point], made: &[Point]) -> Vec<String> {
    let ways = [("nothing of the master lies near", wanted, made), ("the drawing has nothing near", made, wanted)];
    ways.into_iter()
        .filter_map(|(what, some, others)| {
            let (at, far) = farthest(some, others);
            (far > NEAR).then(|| format!("{id}: {what} ({:.3}, {:.3}), by {far:.3}", at.x, at.y))
        })
        .collect()
}

#[test]
fn a_line_that_its_family_draws_has_the_form_of_its_drawing_on_drop() {
    let mut wrong = Vec::new();
    for (id, left_out) in ON_THE_PAGE {
        let Some(drawing) = of(id) else {
            wrong.push(format!("{id}: no drawing"));
            continue;
        };
        let (width, height) = view_of(id);
        let wanted: Vec<Point> = of_paths(drawing, left_out).iter().map(|p| Point::new(p.x * width, p.y * height)).collect();
        wrong.extend(differences(id, &settled(&wanted), &settled(&on_the_page(id))));
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn a_figure_that_stands_past_its_box_has_the_form_of_its_drawing_on_drop() {
    let mut wrong = Vec::new();
    for (id, height, lower, left_out) in PAST_THE_BOX {
        let Some(drawing) = of(id) else {
            wrong.push(format!("{id}: no drawing"));
            continue;
        };
        // A place of the master at the share `y` of its box from below stands at `lower - y * HEAD` from the drawing's top, so at `1 - (lower - y * HEAD) / height` of the
        // drawing's box from below.
        let made: Vec<Point> = of_the_master(id).iter().map(|p| Point::new(p.x, 1.0 - (lower - p.y * HEAD) / height)).collect();
        wrong.extend(differences(id, &of_paths(drawing, left_out), &made));
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}
