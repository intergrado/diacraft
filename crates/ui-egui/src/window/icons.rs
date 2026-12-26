//! Icons, drawn in code.
//!
//! Every icon is DiaCraft's own: a handful of strokes and fills on a unit square, in the theme's icon colours. There is
//! no icon file, no icon font and no copy of another product's artwork (`AGENTS.md`, Assets). A control that has no
//! drawing of its own yet shows a base drawing with a small round badge (a plus, a check, an arrow...) that tells it from
//! the others: plain and consistent, and a place to put a specific drawing later without touching the callers.
//!
//! An [`Icon`] is a [`Base`] drawing and a [`Badge`]. [`paint`] draws it into a rectangle.

mod badge;
mod bases;
mod chevron;
mod drawings;
mod effects;
mod hand_drawn;
mod pen;

pub use badge::Badge;
pub use chevron::chevron;

use bases::{draw_base, draw_shapes};
use pen::Pen;

use egui::{Painter, Rect, Shape, Stroke, StrokeKind};

use crate::window::theme::Tokens;

/// Stencil contours stay 1.35 logical points at every display scale.
pub(crate) const STENCIL_STROKE_WIDTH: f32 = 1.35;

/// The drawings an icon starts from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Base {
    Page,
    Pages,
    Clipboard,
    Scissors,
    Brush,
    Pointer,
    Connector,
    TextA,
    TextBlock,
    Rect,
    Ellipse,
    Line,
    Freeform,
    Arc,
    Pencil,
    Dot,
    Swatches,
    Bucket,
    PenLine,
    Shadow,
    Align,
    Move,
    Front,
    Back,
    Group,
    Swap,
    Magnifier,
    Layers,
    Select,
    Picture,
    Star,
    Chart,
    Container,
    Callout,
    Link,
    Symbol,
    Palette,
    Resize,
    Gear,
    Window,
    Eye,
    Fit,
    Spelling,
    Book,
    Globe,
    Bubble,
    Ruler,
    Grid,
    Magnet,
    Database,
    Refresh,
    Table,
    Play,
    Pause,
    Stop,
    Help,
    Person,
    Bold,
    Italic,
    Underline,
    Strike,
    FontUp,
    FontDown,
    CaseAa,
    FontColor,
    Bullets,
    TextLeft,
    TextCenter,
    TextRight,
    TextJustify,
    TextTop,
    TextMiddle,
    TextBottom,
    IndentLess,
    IndentMore,
    TextTurn,
    ArrowLeft,
    ArrowRight,
    Undo,
    Redo,
    Save,
    FolderOpen,
    Collapse,
    Triangle,
    Diamond,
    Pentagon,
    Hexagon,
    Octagon,
    RightTriangle,
    Parallelogram,
    Trapezoid,
    Cross,
    Arrow,
    Cylinder,
    Square,
    Circle,
    Plus,
    Minus,
    Mark,
    /// A shape turned a quarter to the left or to the right (Rotate Left, Rotate Right).
    TurnLeft,
    TurnRight,
    /// A shape and its mirror image across a vertical or a horizontal line (Flip Horizontal, Flip Vertical).
    FlipH,
    FlipV,
    /// Two bars lined up on a line, on the centre, the right, the top, the middle or the bottom (the left is [`Base::Align`]).
    AlignCenter,
    AlignRight,
    AlignTop,
    AlignMiddle,
    AlignBottom,
    /// A printer: a body with a tray of paper over it and a sheet coming out (Print).
    Printer,
    /// A sheet held upright and a sheet held on its side (Page Setup's Orientation).
    PagePortrait,
    PageLandscape,
    /// The effects of a shape beside its shadow ([`Base::Shadow`]): reflection, glow, soft edges, bevel and 3-D rotation.
    Reflection,
    Glow,
    SoftEdges,
    Bevel,
    Rotation3d,
    /// A square whose outline is drawn twice, a little off, as a pen does (Hand-Drawn).
    HandDrawn,
}

/// A drawing: a base and a badge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Icon {
    pub base: Base,
    pub badge: Badge,
}

type P = (f32, f32);

impl Icon {
    /// The base drawing alone.
    pub const fn of(base: Base) -> Icon {
        Icon { base, badge: Badge::None }
    }

    /// The same drawing with `badge` in its corner.
    pub const fn with(self, badge: Badge) -> Icon {
        Icon { base: self.base, badge }
    }
}

/// Paints `icon` into `rect`. `enabled` false draws it quiet, from the disabled colours.
pub fn paint(painter: &Painter, rect: Rect, icon: Icon, t: &Tokens, enabled: bool) {
    let (ink, acc, fill) =
        if enabled { (t.icon_ink, t.icon_accent, t.icon_fill) } else { (t.icon_ink_disabled, t.icon_ink_disabled, t.icon_fill_disabled) };
    // The drawing sits in the middle of the box, a little in from its edge.
    let side = rect.width().min(rect.height());
    let square = Rect::from_center_size(rect.center(), egui::vec2(side, side)).shrink(side * 0.06);
    let w = (side / 16.0).clamp(1.0, 1.5);
    let pen = Pen { p: painter, r: square, ink, acc, fill, on_acc: t.accent_text, w };
    draw_base(&pen, icon.base);
    icon.badge.draw(&pen, if enabled { t.text_dim } else { t.text_disabled });
}

/// Original stencil-only geometry, optically balanced within a 34-point tile figure.
/// The ribbon keeps its own geometry, colours, fills and stroke weight in [`paint`].
pub(crate) fn paint_stencil(painter: &Painter, rect: Rect, base: Base, t: &Tokens, enabled: bool) {
    let ink = if enabled { t.stencil_ink } else { t.stencil_ink_disabled };
    let stroke = Stroke::new(STENCIL_STROKE_WIDTH, ink);
    let scale = rect.width().min(rect.height()) / 34.0;
    let at = |(x, y): P| rect.center() + egui::vec2(x, y) * scale;
    let polygon = |points: &[P]| {
        painter.add(Shape::closed_line(points.iter().copied().map(at).collect(), stroke));
    };
    match base {
        Base::Rect | Base::Square => {
            let (w, h) = if base == Base::Square { (21.0, 21.0) } else { (26.0, 18.0) };
            painter.rect(Rect::from_center_size(rect.center(), egui::vec2(w, h) * scale), 0.5, t.stencil_fill, stroke, StrokeKind::Middle);
        }
        Base::Circle => {
            painter.circle(rect.center(), 11.5 * scale, t.stencil_fill, stroke);
        }
        Base::Ellipse => {
            painter.add(Shape::ellipse_stroke(rect.center(), egui::vec2(13.0, 9.0) * scale, stroke));
        }
        Base::Triangle => polygon(&[(0.0, -13.0), (13.0, 10.0), (-13.0, 10.0)]),
        Base::RightTriangle => polygon(&[(-11.0, -12.0), (-11.0, 11.0), (12.0, 11.0)]),
        Base::Diamond => polygon(&[(0.0, -14.0), (13.0, 0.0), (0.0, 14.0), (-13.0, 0.0)]),
        Base::Pentagon => polygon(&[(0.0, -13.0), (12.36, -4.02), (7.64, 10.52), (-7.64, 10.52), (-12.36, -4.02)]),
        Base::Hexagon => polygon(&[(-6.5, -11.25), (6.5, -11.25), (13.0, 0.0), (6.5, 11.25), (-6.5, 11.25), (-13.0, 0.0)]),
        Base::Octagon => {
            polygon(&[(-4.76, -11.5), (4.76, -11.5), (11.5, -4.76), (11.5, 4.76), (4.76, 11.5), (-4.76, 11.5), (-11.5, 4.76), (-11.5, -4.76)])
        }
        Base::Parallelogram => polygon(&[(-7.5, -9.0), (13.0, -9.0), (7.5, 9.0), (-13.0, 9.0)]),
        Base::Trapezoid => polygon(&[(-7.5, -9.0), (7.5, -9.0), (13.0, 9.0), (-13.0, 9.0)]),
        Base::Cylinder => {
            painter.add(Shape::ellipse_stroke(at((0.0, -8.0)), egui::vec2(11.5, 4.0) * scale, stroke));
            painter.line_segment([at((-11.5, -8.0)), at((-11.5, 8.0))], stroke);
            painter.line_segment([at((11.5, -8.0)), at((11.5, 8.0))], stroke);
            let bottom = (0..=32)
                .map(|i| {
                    let angle = i as f32 * std::f32::consts::PI / 32.0;
                    at((11.5 * angle.cos(), 8.0 + 4.0 * angle.sin()))
                })
                .collect();
            painter.add(Shape::line(bottom, stroke));
        }
        _ => {
            let side = rect.width().min(rect.height());
            let pen = Pen {
                p: painter,
                r: Rect::from_center_size(rect.center(), egui::vec2(side, side)).shrink(side * 0.06),
                ink,
                acc: ink,
                fill: t.stencil_fill,
                on_acc: ink,
                w: STENCIL_STROKE_WIDTH,
            };
            draw_shapes(&pen, base);
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/icons/tests.rs"]
mod tests;
