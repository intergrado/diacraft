//! The lines that a face recommends under and through its letters, and the underline that a text gets by the name it asks for.

use super::{Face, share};

/// The underline position down and thickness, as shares of the em, the reference program gives five names in place of their faces' tables.
const NAMED_UNDERLINES: [(&str, f64, f64); 5] = [
    ("Arial", 0.1060, 0.0732),
    ("Times New Roman", 0.1089, 0.0488),
    ("Courier New", 0.2329, 0.0410),
    ("Calibri", 0.1133, 0.0654),
    ("Calibri Light", 0.1274, 0.0508),
];

/// A line the face recommends: the underline from the `post` table, the strikeout from `OS/2`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    /// The distance from the baseline to the top of the line, or to the middle or edge the table names, as a share of the em. Below the baseline it is negative.
    pub top: f64,
    /// The line's thickness, as a share of the em.
    pub thickness: f64,
    /// For an underline's table, whether `top` is the middle of the line (true) or its upper edge (false). A finished line's `top` is its upper edge.
    pub middle: bool,
}

impl Face {
    /// The underline the face recommends, from its `post` table: its position and thickness, and whether the position is the line's middle or its upper edge.
    pub fn underline(&self) -> Option<Stroke> {
        self.0.underline
    }
    /// The finished single underline a run asking for `asked` draws: its upper edge and thickness, or the face's table with its meaning.
    pub fn underline_line(&self, asked: &str) -> Option<Stroke> {
        if let Some((position, thickness)) = named_underline(asked) {
            return Some(Stroke { top: -position + thickness / 2.0, thickness, middle: true });
        }
        let s = self.underline()?;
        let top = if s.middle { s.top + s.thickness / 2.0 } else { s.top };
        Some(Stroke { top, thickness: s.thickness, middle: s.middle })
    }
    /// The strikeout the face recommends, from its `OS/2` table.
    pub fn strikeout(&self) -> Option<Stroke> {
        self.0.strikeout
    }
}

pub(super) fn stroke(d: Option<skrifa::font::metrics::Decoration>, upem: f64) -> Option<Stroke> {
    let d = d?;
    let (top, thickness) = (share(d.position, upem), share(d.thickness, upem));
    (top.is_finite() && thickness.is_finite() && thickness > 0.0 && thickness < 0.5 && top.abs() < 2.0).then_some(Stroke {
        top,
        thickness,
        middle: top <= -thickness,
    })
}

/// The fixed underline table of `asked`, by name without regard to case.
fn named_underline(asked: &str) -> Option<(f64, f64)> {
    let name = asked.trim();
    NAMED_UNDERLINES.iter().find(|(face, _, _)| name.eq_ignore_ascii_case(face)).map(|(_, position, thickness)| (*position, *thickness))
}
