//! The closet flange: its plate on the floor, its throat and the socket below. Its measures but the pipe's are the same at every size.

use super::figure::{Figure, Look, hub, run};
use super::path::{End, Length, Step, line, strokes};
use super::{sizes, views};
use crate::stencil::{Point, pt};

/// The plate's radius, and how far its top is above the socket's, in inches.
const RIM: f64 = 3.5;
const NECK: f64 = 1.25;

/// The one end, at the middle of the socket's face.
pub(super) const PLACE: Point = pt(0.5, 0.0, 0.0, -1.0);

/// The size of a closet flange of the place `at`, in inches.
pub(super) const fn size(at: usize) -> (f64, f64) {
    (2.0 * RIM, NECK + sizes::inches("S", at))
}

/// A length of the flange's own, in inches of the world.
fn own(inches: f64) -> String {
    format!("{inches} in*User.K")
}

/// The figure of a closet flange. It looks down, to the pipe.
pub(super) fn figure() -> Figure {
    let hub_half = || Length::of("H") * 0.5;
    let (rim, throat) = (|| Length::of("Rim"), || Length::of("Throat"));
    // Down from the top of the plate: to its lower face, to the socket's top and to the socket's face.
    let (lip, neck, foot) = (|| Length::of("Lip"), || Length::of("Neck"), || Length::of("V"));
    let mut outline = vec![Step::Mv((-hub_half(), -foot()))];
    outline.extend(line([
        (hub_half(), -foot()),
        (hub_half(), -neck()),
        (throat(), -lip()),
        (rim(), -lip()),
        (rim(), Length::ZERO),
        (-rim(), Length::ZERO),
        (-rim(), -lip()),
        (-throat(), -lip()),
        (-hub_half(), -neck()),
        (-hub_half(), -foot()),
    ]));
    let mut measures = run(hub("D", "N"));
    measures.extend([
        ("Rim", own(RIM)),
        ("Neck", own(NECK)),
        ("Lip", own(0.4375)),
        ("Throat", own(2.6)),
        ("SlotIn", own(2.85)),
        ("SlotOut", own(3.15)),
        ("V", "User.Neck+User.S".to_owned()),
        ("Bore", format!("User.D*0.5-{}", sizes::read("W", "N"))),
    ]);
    let side = Look {
        reach: [rim().alone(), foot().alone(), rim().alone(), Length::ZERO.alone()],
        outline,
        strokes: strokes([((-throat(), -lip()), (throat(), -lip())), ((-hub_half(), -neck()), (hub_half(), -neck()))]),
        ends: vec![End { at: (Length::ZERO, -foot()), dir: (0.0, -1.0) }],
    };
    let seen = End { at: (Length::ZERO, Length::ZERO), dir: (0.0, 0.0) };
    Figure { measures, side, views: vec![views::flange(vec![seen])] }
}
