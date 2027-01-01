//! **Single arrowhead** (#46): a line with one open head, which its menu points either way or both. It drops pointing right, so that the one
//! head stands at its end, and its menu ticks Points Right.

use super::{Block, Effect, HAIR, HV, Item, Look, Plan, Seg, Setting, TRUNK, flat, handle, item, label, line};

/// The drop's direction.
const DIR_RIGHT: &[(&str, Setting)] = &[("Dir", Setting::Number(2.0))];

/// The three directions, Points Right ticked.
const HEADS_FROM_RIGHT: &[Item] = &[
    item("Both", "Both Directions", Effect::Choose { cell: "Dir", value: 0.0 }),
    item("Left", "Points Left", Effect::Choose { cell: "Dir", value: 1.0 }),
    item("Right", "Points Right", Effect::Choose { cell: "Dir", value: 2.0 }).marked(),
];

/// An open head at the begin (a chevron), and one at the end, each hidden by the direction chosen.
pub(super) const SINGLE_ARROWHEAD: Plan = Plan {
    paths: &[
        TRUNK,
        line(&[Seg::M("User.Size*1.6", "User.Size"), Seg::L("0", "0"), Seg::L("User.Size*1.6", "-User.Size")]).hidden_while("User.Dir=2"),
        line(&[Seg::M("Width-User.Size*1.6", "User.Size"), Seg::L("Width", "0"), Seg::L("Width-User.Size*1.6", "-User.Size")])
            .hidden_while("User.Dir=1"),
    ],
    handles: &[handle("Size", "Width*0.5-{2}", "0", (3, 1), "Set the arrowhead's size")],
    settings: DIR_RIGHT,
    user: &[("Size", "MAX({0.5},ABS(Width*0.5-Controls.Size))")],
    items: HEADS_FROM_RIGHT,
    points: &[("{2}", "0")],
    locks: HV,
    block: Block { size: ("{30}", "0"), ..label(("Width*0.5", "0")) },
    look: Look { fill: None, ..HAIR },
    glue: 3,
    ..flat((30.0, 0.0))
};
