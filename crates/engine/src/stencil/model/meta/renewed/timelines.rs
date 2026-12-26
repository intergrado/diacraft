//! Timeline Shapes' masters that write a new identity since 0.3.1.

/// **The Timeline Shapes renewed for 0.3.1**: the masters whose lines crossed their words: the milestones and the today marker, whose caption stands on the end of its stem, the intervals,
/// whose caption stands in the box where it has room and over it where it has none, the interim mark, which draws its tick and its date where the timeline's menu puts them, and the expanded timeline,
/// whose lines go round its dates. `(master id, the ordinal of its series it writes)`, **in the order of the ids**; the ordinals go in the stencil's order. The two synchronized shapes, which changed
/// too, keep the identities that 0.3.1 gave them (`REDRAWN`).
pub(super) const TIMELINES: [(&str, u16); 18] = [
    ("timeline.2-triangle-milestone", 35),
    ("timeline.block-interval", 43),
    ("timeline.bracket-interval-1", 44),
    ("timeline.bracket-interval-2", 45),
    ("timeline.circle-milestone", 39),
    ("timeline.curly-bracket-interval", 42),
    ("timeline.cylindrical-interval", 46),
    ("timeline.cylindrical-milestone", 40),
    ("timeline.diamond-milestone", 33),
    ("timeline.expanded-timeline", 31),
    ("timeline.interim", 48),
    ("timeline.line-milestone", 32),
    ("timeline.pin-milestone", 34),
    ("timeline.square-bracket-interval", 41),
    ("timeline.square-milestone", 38),
    ("timeline.today-marker", 47),
    ("timeline.triangle-milestone", 37),
    ("timeline.x-milestone", 36),
];
