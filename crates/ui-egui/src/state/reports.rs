//! What the last frame drew on the drawing area, kept for tests and for `ui.inspect`.

use egui::Rect;

/// What the drawing area drew in a frame: for tests and for `ui.inspect`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CanvasReport {
    /// The page's rectangle on the screen, in points.
    pub page: Option<Rect>,
    /// How many grid lines were drawn, across and down.
    pub grid_lines: (usize, usize),
    /// The grid drawn on each axis (`[x, y]`): its finest lines, how many make a major and which gray each takes; `None` on an axis
    /// with no line, or with the grid off.
    pub grid: [Option<diacraft_engine::snap::GridLook>; 2],
    /// Whether the rulers were drawn.
    pub rulers: bool,
    /// How many page break lines were drawn, across the page and down it.
    pub page_breaks: (usize, usize),
    /// The picture of the page that was laid over the grid, if there was one.
    pub picture: Option<PictureReport>,
    /// The picture is the preview of a theme or a variant under the pointer, drawn from a copy of the drawing (`theme_preview.rs`), and not the page's own.
    pub preview: bool,
}

/// The picture of a page, as the last frame laid it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PictureReport {
    /// Its size in pixels.
    pub size: [usize; 2],
    /// How many of its pixels are not clear.
    pub lit: usize,
    /// It was drawn within the short limits of a view that was moving, and is to be drawn again at rest.
    pub rough: bool,
}
