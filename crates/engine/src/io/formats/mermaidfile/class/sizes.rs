//! The lengths of a class and of its items: what the drawing's layout of the list gives them, worked out from
//! the diagram so that a later edit that lays the list out moves nothing.

use crate::stencil::Units;

const MM: f64 = 1.0 / 25.4;

/// The master whose US form has lengths of its own.
const CLASS: &str = "uml-class.class";

/// The least height of a Member.
pub(super) const MEMBER_HEIGHT: f64 = 6.35 * MM;

/// The height of the header with its keyword line hidden, and shown; and what the keyword line takes of it.
const HEADER_HIDDEN: f64 = 11.0785 * MM;
const HEADER_SHOWN: f64 = 15.1368 * MM;
const KEYWORD_HEIGHT: f64 = 5.6457 * MM;

/// The least height of the header of the US Class.
const US_LEAST_HEADER: f64 = 0.4375;

/// The list margin, which is also the height of a Separator: of the metric master, and of the US Class.
const MARGIN: f64 = MM;
const US_MARGIN: f64 = 0.03125;

/// What a class is wider than its widest text, and the most it is wide, in inches.
const ROOM: f64 = 0.25;
const WIDEST: f64 = 6.0;

/// The lengths of a class of one master on a page of one kind of units, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Lengths {
    pub(super) margin: f64,
    pub(super) separator: f64,
    /// Whether it is the US form of the Class, whose Separator holds its own height and whose header has a least height.
    pub(super) is_us_class: bool,
}

impl Lengths {
    pub(super) fn of(master: &str, units: Units) -> Lengths {
        if units == Units::Us && master == CLASS {
            Lengths { margin: US_MARGIN, separator: US_MARGIN, is_us_class: true }
        } else {
            Lengths { margin: MARGIN, separator: MARGIN, is_us_class: false }
        }
    }

    /// The height of the header: `name` is what the name's text needs at the class's width where that may be more than a line, else 0.
    pub(super) fn header(self, is_keyword_shown: bool, name: f64) -> f64 {
        let usual = if is_keyword_shown { HEADER_SHOWN } else { HEADER_HIDDEN };
        let keyword = if is_keyword_shown { KEYWORD_HEIGHT } else { 0.0 };
        let lines = if name > HEADER_HIDDEN * 1.001 { name + keyword } else { 0.0 };
        let least = if self.is_us_class { US_LEAST_HEADER } else { 0.0 };
        least.max(usual).max(lines)
    }

    /// The height of a class whose header is `header` high and whose items are `items` high together.
    pub(super) fn height(self, header: f64, items: f64) -> f64 {
        header + 2.0 * self.margin + items
    }

    /// The width of the items of a class that is `width` wide.
    pub(super) fn inside(self, width: f64) -> f64 {
        width - 2.0 * self.margin
    }
}

/// The width of a class whose master is `master` wide and whose widest text is `widest`.
pub(super) fn width(master: f64, widest: f64) -> f64 {
    master.max(widest + ROOM).min(WIDEST)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/class/sizes/tests.rs"]
mod tests;
