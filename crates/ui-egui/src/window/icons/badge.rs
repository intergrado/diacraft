//! The mark an icon wears over its drawing: a small round badge in its lower right corner, or the stroke of a "No ..." item across it.

use egui::{Color32, Stroke};

use super::{P, Pen};

/// What tells an icon from another of the same drawing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    None,
    Plus,
    Minus,
    Check,
    Cross,
    Arrow,
    Dot,
    Question,
    /// No corner mark: a stroke from the lower left to the upper right over the whole drawing, as No Fill and No Line have it.
    Struck,
}

impl Badge {
    /// Draws the mark over what `pen` has drawn. `slash` is the colour of a struck icon's stroke.
    pub(super) fn draw(self, pen: &Pen<'_>, slash: Color32) {
        if self == Badge::None {
            return;
        }
        if self == Badge::Struck {
            pen.p.line_segment([pen.pt((0.04, 0.96)), pen.pt((0.96, 0.04))], Stroke::new(1.25, slash));
            return;
        }
        let c = (0.76, 0.76);
        pen.acc_circle(c, 0.2);
        let k = 0.09;
        let w = Stroke::new((pen.w * 0.9).max(1.0), pen.on_acc);
        let seg = |a: P, b: P| {
            pen.p.line_segment([pen.pt(a), pen.pt(b)], w);
        };
        match self {
            Badge::Plus => {
                seg((c.0 - k, c.1), (c.0 + k, c.1));
                seg((c.0, c.1 - k), (c.0, c.1 + k));
            }
            Badge::Minus => seg((c.0 - k, c.1), (c.0 + k, c.1)),
            Badge::Check => {
                seg((c.0 - k, c.1), (c.0 - k * 0.3, c.1 + k * 0.8));
                seg((c.0 - k * 0.3, c.1 + k * 0.8), (c.0 + k, c.1 - k * 0.8));
            }
            Badge::Cross => {
                seg((c.0 - k * 0.8, c.1 - k * 0.8), (c.0 + k * 0.8, c.1 + k * 0.8));
                seg((c.0 - k * 0.8, c.1 + k * 0.8), (c.0 + k * 0.8, c.1 - k * 0.8));
            }
            Badge::Arrow => {
                seg((c.0 - k, c.1), (c.0 + k, c.1));
                seg((c.0 + k * 0.2, c.1 - k * 0.8), (c.0 + k, c.1));
                seg((c.0 + k * 0.2, c.1 + k * 0.8), (c.0 + k, c.1));
            }
            Badge::Dot => {
                pen.p.circle_filled(pen.pt(c), pen.r.width() * 0.05, pen.on_acc);
            }
            Badge::Question => pen.text(c, "?", 0.3, pen.on_acc),
            Badge::None | Badge::Struck => {}
        }
    }
}
