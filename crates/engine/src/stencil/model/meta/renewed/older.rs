//! The older plan stencils' masters that take a new identity for their own size.

/// **The older plan stencils' resized masters**: those among the fifteen older plan shapes that drop at their own metric size whose new identity no other table of this module gives.
/// `(master id, the ordinal of its series it writes)`, **in the order of the ids**.
pub(super) const OLDER: [(&str, u16); 10] = [
    ("bath-kitchen-classic.shower", 27),
    ("building-core-classic.chute", 37),
    ("building-core-classic.multi-stall", 38),
    ("building-core-classic.ramp", 39),
    ("cubicles-classic.panel", 25),
    ("cubicles-classic.susp-open-shelf", 26),
    ("cubicles-classic.suspended-lateral-file", 27),
    ("planting-classic.palm-tree", 38),
    ("site-accessories-classic.bird-bath", 38),
    ("site-accessories-classic.umbrella", 39),
];
