//! The colours, the line, the fill, the hand-drawn look and the corners of a scene's elements.
use diacraft_color::Rgba;

use super::place::{BoxKind, px};
use crate::paint;
use crate::scene::Element;
use crate::setting::Setting;
use crate::tables::{self, Dash, WIDEST_STROKE};

const TRANSPARENT: &str = "transparent";
/// The width of a line that a drawing gives none, and the least one that is written, px.
const THIN_PX: f64 = 1.;
const LEAST_PX: f64 = 0.5;
/// The `SketchLineChange` from which a sketch of the amount a scene opens with is written with `roughness` 2: the middle of the two changes that a `roughness` of 1
/// and of 2 open with.
const SCENE_ROUGH_FROM: f64 = (tables::SKETCH_LINE_CHANGE + tables::SKETCH_ROUGH_LINE_CHANGE) / 2.;
/// The same for a sketch of any other amount: the changes of `shape.sketch` are under it, so that one it turns on is written with `roughness` 1.
const ROUGH_FROM: f64 = 0.275;

/// A colour, and how much of what is behind it shows through, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ink {
    pub colour: Rgba,
    pub transparency: f64,
}
/// How an element is drawn. `None` for no line, and for no fill.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Look {
    pub line: Option<Ink>,
    pub fill: Option<Ink>,
    /// The width of the line as it is drawn, px.
    pub width: f64,
    pub dash: Dash,
    /// How strong the hand-drawn look is: 0 for clean lines, then 1 and 2.
    pub roughness: u8,
    /// The marks of the fill. One with no fill is written `solid`.
    pub fill_style: FillStyle,
}

/// What the fill of an element is drawn with: `fillStyle`. The source editor's `zigzag` is never written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FillStyle {
    #[default]
    Solid,
    Hachure,
    CrossHatch,
}

impl Look {
    /// Write the look into the fields of `element`.
    pub(super) fn apply(&self, element: &mut Element) {
        // What nobody sees is no line and no fill.
        let seen = |ink: Option<Ink>| ink.map(|ink| Ink { transparency: held(ink.transparency), ..ink }).filter(|ink| alpha(ink.transparency) > 0);
        let shown = [self.line, self.fill].map(seen);
        let dash = if shown[0].is_some() { self.dash } else { Dash::Solid };
        let mut each = shown.iter().flatten().map(|ink| ink.transparency);
        let first = each.next().unwrap_or(0.);
        // One transparency for all the element draws is its opacity; two are each colour's own.
        let whole = each.all(|t| (t - first).abs() < 1e-9);
        let marks = if shown[1].is_some() { self.fill_style } else { FillStyle::Solid };
        let [line, fill] = shown.map(|ink| Setting::Text(ink.map_or_else(|| TRANSPARENT.to_owned(), |ink| colour(ink, whole))));
        element.stroke = line;
        element.background = fill;
        element.opacity = Setting::Number(f64::from(if whole { opacity(first) } else { 100 }));
        element.stroke_width = Setting::Number(stroke_width(self.width, dash));
        element.stroke_style = Setting::Text(dash.name().to_owned());
        element.fill_style = Setting::Text(style_name(marks).to_owned());
        element.roughness = Setting::Number(f64::from(self.roughness.min(2)));
    }
}

fn style_name(style: FillStyle) -> &'static str {
    match style {
        FillStyle::Solid => "solid",
        FillStyle::Hachure => "hachure",
        FillStyle::CrossHatch => "cross-hatch",
    }
}

/// The `roughness` of a sketch of the `SketchAmount` `amount` whose `SketchLineChange` and `SketchFillChange` are `line` and `fill`, shares of 0 to 1:
/// 0 for one that moves neither. An amount is a whole number, so one that rounds to a scene's is a scene's.
pub fn roughness(amount: f64, line: f64, fill: f64) -> u8 {
    let [line, fill] = [line, fill].map(held);
    let rough_from = if (amount - f64::from(tables::SKETCH_AMOUNT)).abs() < 0.5 { SCENE_ROUGH_FROM } else { ROUGH_FROM };
    if line <= 0. && fill <= 0. {
        0
    } else if line < rough_from {
        1
    } else {
        2
    }
}

/// The hatch that the `FillPattern` `pattern` is written as, and whether it is only the nearest the source editor has; `None` for a pattern that is no
/// hatch.
pub fn hatch(pattern: f64) -> Option<(FillStyle, bool)> {
    match pattern {
        // Slanted lines, then a grid and a lattice.
        2. | 5. | 15. | 16. => Some((FillStyle::Hachure, false)),
        3. | 4. => Some((FillStyle::CrossHatch, false)),
        // Level and upright lines, which the source editor has not.
        6. | 7. | 13. | 14. => Some((FillStyle::Hachure, true)),
        _ => None,
    }
}

/// A share within 0 to 1, a transparency or a change; one that is no number is none.
fn held(share: f64) -> f64 {
    if share.is_nan() { 0. } else { share.clamp(0., 1.) }
}
/// The `opacity` of an element of one transparency: 100 for none.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a transparency held to 0 to 1 by the caller rounds to 0 to 100")]
pub(super) fn opacity(transparency: f64) -> u8 {
    (100. * (1. - transparency)).round() as u8
}
/// The alpha of a colour of its own transparency: 255 for none.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a transparency held to 0 to 1 by the caller rounds to 0 to 255")]
pub(super) fn alpha(transparency: f64) -> u8 {
    (255. * (1. - transparency)).round() as u8
}
fn colour(ink: Ink, opaque: bool) -> String {
    let Rgba { r, g, b, .. } = ink.colour;
    match alpha(ink.transparency) {
        _ if opaque => format!("#{r:02x}{g:02x}{b:02x}"),
        255 => format!("#{r:02x}{g:02x}{b:02x}"),
        alpha => format!("#{r:02x}{g:02x}{b:02x}{alpha:02x}"),
    }
}

/// The `strokeWidth` that is drawn `width` px wide: a dashed or dotted line is drawn a little wider than it says.
pub(super) fn stroke_width(width: f64, dash: Dash) -> f64 {
    let said = px(if dash == Dash::Solid { width } else { width - paint::DASH_EXTRA_PX });
    if said >= LEAST_PX { said.min(WIDEST_STROKE) } else { THIN_PX }
}

/// Whether the corners of a box element are drawn with the radius `radius`, px, and as it is here: a rectangle's of at most a quarter of its shorter side. The source editor rounds a
/// diamond's corners by other sides.
pub fn corner_is_kept(kind: BoxKind, width: f64, height: f64, radius: f64) -> bool {
    kind == BoxKind::Rectangle
        && paint::radius_on(width.min(height), 3., Some(radius)).is_some_and(|drawn| (drawn - radius).abs() <= 1e-6 * radius.max(1.))
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/scenejson/src/write/look/kani_proofs.rs"]
mod kani_proofs;
