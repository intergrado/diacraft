//! **Where a classic master's points stand out of its box or past its figure**: the leads that run on to them.

use super::kit::Cv;

/// The Delay element's leads, from the sides of the box to its points. A master whose points are in its box draws none.
pub(super) fn delay_leads(c: &mut Cv) {
    let (left, right) = (c.pt(0), c.pt(2));
    if left.0 < 0.0 {
        c.line(&[(0.0, left.1), left]);
    }
    if right.0 > c.w {
        c.line(&[(c.w, right.1), right]);
    }
}

/// The classic Ferrite core's lead from the end of the core to its third point.
pub(super) fn core_lead(c: &mut Cv) {
    if c.ee.facts.id == "ee-fundamental-items-classic.ferrite-core" {
        c.line(&[c.pt(1), c.pt(2)]);
    }
}
