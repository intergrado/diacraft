//! How much wider than its room the widest piece of a paragraph is, for a block whose words stay whole.
//!
//! A piece is what lies between two places to break ([`Places`]). It is measured as the line breaker measures a line that starts with it: without the spaces it
//! ends with, a tab as it goes from there, and with the hyphen of a soft hyphen it ends at. Characters that show nothing are no piece of their own, as they are no
//! line: they go with the letters behind them. One pass over the clusters.

use crate::breaking::{Measure, Places, Tabs, cut_width, is_nothing, tab_advance};
use crate::prepare::Kind;
use crate::shape::Shaped;

/// How much more room than `measure` gives the widest piece of the paragraph asks for: 0 where every piece has room.
pub(crate) fn lack(shaped: &Shaped, places: &Places, measure: &Measure, tabs: &Tabs<'_>) -> f64 {
    let mut lack = 0.0f64;
    let (mut x0, mut avail) = (measure.first_x, measure.first_avail);
    // How far the piece reaches, how far without the spaces at its end, and whether it holds more than clusters that are nothing.
    let (mut x, mut trimmed, mut filled) = (0.0, 0.0, false);
    for (i, c) in shaped.clusters.iter().enumerate() {
        crate::work::cluster_step();
        let forced = c.kind == Kind::SoftBreak;
        if forced || filled && (places.between(i) || places.inside(i)) {
            // A forced break draws no hyphen.
            let width = if forced { trimmed } else { cut_width(shaped, i, x, trimmed) };
            lack = lack.max(width - avail);
            (x0, avail) = (measure.rest_x, measure.rest_avail);
            (x, trimmed, filled) = (0.0, 0.0, false);
        }
        if forced {
            continue;
        }
        x += if c.kind == Kind::Tab { tab_advance(shaped, i, x0 + x, x0 + avail, tabs).0 } else { c.adv };
        if !is_nothing(c) {
            filled = true;
            if !c.space {
                trimmed = x;
            }
        }
    }
    lack.max(trimmed - avail)
}
