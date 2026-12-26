//! **The light of a photodiode**: the drawing's two arrows fall on the diode while it senses light, and leave it while it gives light.

use super::drawn::at;
use super::kit::{Cv, P};
use super::parts;

const CURRENT: Arrows = Arrows {
    view: (51.18, 51.18),
    from: (29.684, 8.394),
    to: (23.543, 16.582),
    corners: [(25.181, 10.645), (28.558, 13.102)],
    apart: 8.189,
    paths: [3, 4, 5, 6],
    envelope: Some(0),
};

const CLASSIC: Arrows = Arrows {
    view: (47.24, 35.43),
    from: (27.399, 2.051),
    to: (21.73, 9.51),
    corners: [(23.242, 4.102), (26.36, 6.34)],
    apart: 7.559,
    paths: [2, 3, 4, 5],
    envelope: None,
};

/// The first of the two arrows of a drawing, in its view box: where it starts and ends, the two other corners of its head, and how far the second arrow stands to the right of it.
struct Arrows {
    view: (f64, f64),
    from: (f64, f64),
    to: (f64, f64),
    corners: [(f64, f64); 2],
    apart: f64,
    /// The places in the drawing's file of its four arrow paths, and of its envelope where it draws one.
    paths: [usize; 4],
    envelope: Option<usize>,
}

/// The drawing under the figure and, while the Type row reads Light emitting, its arrows turned round; the envelope shows while the Envelope row reads Visible.
pub(super) fn photodiode(c: &mut Cv) {
    let arrows = if c.ee.facts.id == "ee-semiconductors-classic.photodiode" { &CLASSIC } else { &CURRENT };
    let emits = c.is("SubType", "Light emitting");
    let senses = c.not_is("SubType", "Light emitting");
    let mut hidden: Vec<(usize, String)> = arrows.paths.iter().map(|path| (*path, emits.clone())).collect();
    match arrows.envelope {
        Some(path) => hidden.push((path, c.not_is("Envelope", "Visible"))),
        // The classic drawing has no case circle: the family draws it where the Envelope row asks.
        None => parts::envelope(c, (c.w * 0.5, c.h * 0.5), c.w * 0.36),
    }
    c.drawing(hidden);
    for right in [0.0, arrows.apart] {
        leaving(c, arrows, right, &senses);
    }
}

/// An arrow that leaves the diode: the drawing's own, its head turned about the middle of its line, hidden while `formula` is true.
fn leaving(c: &mut Cv, arrows: &Arrows, right: f64, formula: &str) {
    let place = |c: &Cv, (x, y): (f64, f64)| at(c, arrows.view, (x + right, y));
    let turned = |(x, y): (f64, f64)| (arrows.from.0 + arrows.to.0 - x, arrows.from.1 + arrows.to.1 - y);
    let line: [P; 2] = [place(c, arrows.from), place(c, arrows.to)];
    c.hidden_when(formula, |c| c.line(&line));
    let [one, two] = arrows.corners;
    let head = [place(c, arrows.from), place(c, turned(one)), place(c, turned(two))];
    c.solid_when(formula, &head);
}
