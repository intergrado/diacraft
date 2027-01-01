//! A master's art as a tile paints it: in the Shapes window, the strip, the flyout of an AutoConnect arrow, the help and the lists of shapes.

mod art_of;
pub(crate) mod line_art;
pub(super) mod set_for_tile;

use egui::{Color32, CornerRadius, Painter, Rect, Stroke, StrokeKind, pos2, vec2};

use super::{Art, Figure, accents, tile_ends};
use crate::edit::geom::P;
use crate::window::icons;
use crate::window::theme::Tokens;

/// The margin of a figure at each side, as a share of the side of the square it is painted in.
pub(super) const MARGIN: f32 = 0.12;

/// Where a tile of the Shapes window paints `art` within its rectangle `tile`: the line of a line pattern runs across the tile, anything else stands in a square in its middle, `share` of its width.
pub(super) fn art_rect(art: &Art, tile: Rect, share: f32) -> Rect {
    match art {
        Art::Line(_) => tile.shrink(tile.width() / 12.0),
        _ => Rect::from_center_size(tile.center(), vec2(share, share) * tile.width()),
    }
}

/// Paints `art` into `rect`: a figure as thin graphite outlines, with the parts, the broken lines and the letters that tell it apart (`accents`); bitmap icons keep their own appearance.
pub(crate) fn paint_art(painter: &Painter, rect: Rect, art: &Art, t: &Tokens, enabled: bool) {
    let ink = if enabled { t.stencil_ink } else { t.stencil_ink_disabled };
    let side = rect.width().min(rect.height());
    let pen = Stroke::new(icons::STENCIL_STROKE_WIDTH, ink);
    match art {
        Art::Icon(base) => icons::paint_stencil(painter, rect, *base, t, enabled),
        Art::Image(texture, (w, h)) => {
            // The icon keeps its proportions inside the square, and its own colours (a quiet one is dimmed).
            let fit = side / w.max(*h).max(1.0);
            let shown = Rect::from_center_size(rect.center(), vec2(w * fit, h * fit));
            let tint = if enabled { t.image_tint } else { t.image_tint_disabled };
            painter.image(*texture, shown, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), tint);
        }
        Art::Box(w, h) => {
            let longest = w.max(*h).max(1.0e-6);
            let size = vec2((w / longest) as f32, (h / longest) as f32) * side * 0.76;
            painter.rect(Rect::from_center_size(rect.center(), size), CornerRadius::same(2), t.stencil_fill, pen, StrokeKind::Inside);
        }
        Art::Outline(figure) => paint_figure(painter, rect, figure, ink, t.stencil_fill),
        Art::Line(picture) => line_art::paint(painter, rect, picture, ink),
    }
}

/// A figure in `ink`: what it shows (`Figure::shown`) fits a square with a margin, its longer side is that square's side, and y runs up. The inside of a hollow line end takes `fill`.
fn paint_figure(painter: &Painter, rect: Rect, figure: &Figure, ink: Color32, fill: Color32) {
    let figure = figure.accents.simpler.as_deref().unwrap_or(figure);
    let side = rect.width().min(rect.height());
    let pen = Stroke::new(figure.accents.pen.width(), ink);
    let (origin, scale) = figure.placed_in(Rect::from_center_size(rect.center(), vec2(side, side)).shrink(side * MARGIN));
    // A line that runs far past the square is cut at `rect`, and runs over nothing around the picture.
    let painter = &painter.with_clip_rect(rect);
    let at = |p: &P| pos2(origin.x + (p.0 * scale) as f32, origin.y - (p.1 * scale) as f32);
    accents::paint::paint_fills(painter, figure, &at, ink);
    for (area, (points, _)) in figure.areas.iter().enumerate() {
        if figure.separate_strokes {
            // This contour already repeats its first point. Separate edges prevent
            // acute shoulder joins from meeting across gaps in compact previews.
            for pair in points.windows(2) {
                if let [a, b] = pair {
                    painter.line_segment([at(a), at(b)], pen);
                }
            }
            continue;
        }
        painter.extend(accents::paint::outline(figure, area, points, &at, pen, painter.pixels_per_point()));
    }
    // The lines as the master's pattern says, and the marks of its line ends (`tile_ends.rs`).
    tile_ends::paint(painter, figure, &at, pen, fill);
    accents::paint::paint_written(painter, figure, &at, scale as f32, pen);
    accents::paint::paint_words(painter, figure, &at, scale as f32, ink);
}
