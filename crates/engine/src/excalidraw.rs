//! Editable scene output at 96 pixels per paper inch. The public file envelope is described at
//! <https://docs.excalidraw.com/docs/codebase/json-schema>.

use std::collections::BTreeSet;
use std::io::{self, Write};

use diacraft_color::Rgba;
use diacraft_doc::Document;
use diacraft_render::export::{PageLayout, draw_page};
use diacraft_render::{Paint, Pixmap, Renderer, ShapeLabel, Target, TextRun};
use kurbo::{Affine, BezPath, CubicBez, ParamCurve, PathEl, Point, QuadBez, Rect, Stroke, Vec2};
use serde::Serialize;

const PPI: f64 = 96.0;
const MAX_ELEMENTS: usize = 10_000;
const MAX_SCENE_POINTS: usize = 160_000;
const MAX_PATH_POINTS: usize = 4_096;
const MAX_TEXT_BYTES: usize = 1 << 20;
const MAX_FILE_BYTES: usize = 16 << 20;
const CURVE_STEPS: u32 = 24;
const TRANSPARENT: &str = "transparent";

/// A page written as an editable scene and the limitations encountered while writing it.
#[derive(Debug)]
pub struct Exported {
    /// UTF-8 scene JSON.
    pub bytes: Vec<u8>,
    /// Width of the source page in CSS pixels, rounded up.
    pub width: u32,
    /// Height of the source page in CSS pixels, rounded up.
    pub height: u32,
    /// Number of editable elements written.
    pub elements: usize,
    /// What was approximated or omitted.
    pub notes: Vec<String>,
}

/// Exports one page without changing the drawing. Global element, text and byte limits refuse the
/// export; individual paths outside this slice and renderer findings are reported in the notes.
pub fn export_page(renderer: &mut Renderer, doc: &Document, page: u32) -> Result<Exported, String> {
    let file = FileMetadata { version: 2, source: "https://diacraft.dev", app_state: AppState { grid_size: None, view_background_color: "#ffffff" } };
    write_scene(renderer, doc, page, "excalidraw", Some(file))
}

/// Copies one whole page as editable scene JSON for the clipboard.
pub fn copy_page(renderer: &mut Renderer, doc: &Document, page: u32) -> Result<Exported, String> {
    write_scene(renderer, doc, page, "excalidraw/clipboard", None)
}

fn write_scene(renderer: &mut Renderer, doc: &Document, page: u32, kind: &'static str, file: Option<FileMetadata>) -> Result<Exported, String> {
    let layout = PageLayout::of(doc, page, PPI).map_err(|why| why.to_string())?;
    let mut target = SceneTarget::new(layout);
    let skipped = draw_page(renderer, doc, page, None, &mut target).map_err(|why| why.to_string())?;
    if let Some(reason) = target.limit {
        return Err(reason.to_owned());
    }
    let scene = Scene { kind, elements: &target.elements, files: Empty {}, file };
    let mut output = BoundedBytes(Vec::new());
    serde_json::to_writer(&mut output, &scene).map_err(|why| format!("could not write the editable scene: {why}"))?;
    let (width, height) = layout.whole();
    let mut notes: Vec<_> = target.notes.into_iter().map(str::to_owned).collect();
    if doc.pages.len() > 1 {
        notes.push("Only the selected page and the backgrounds it shows were exported.".to_owned());
    }
    if let Some(page) = doc.page(page) {
        if !page.connects.is_empty() {
            notes.push("Connector paths remain editable, but their attachment bindings are not exported.".to_owned());
        }
        if page.shapes.iter().any(|shape| !shape.children.is_empty()) {
            notes.push("Groups were exported as separate editable elements.".to_owned());
        }
    }
    notes.extend(skipped.into_iter().map(|skip| format!("Renderer finding: {:?} ({}).", skip.kind, skip.count)));
    Ok(Exported { bytes: output.0, width, height, elements: target.elements.len(), notes })
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Scene<'a> {
    #[serde(rename = "type")]
    kind: &'static str,
    elements: &'a [Element],
    files: Empty,
    #[serde(flatten)]
    file: Option<FileMetadata>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FileMetadata {
    version: u8,
    source: &'static str,
    app_state: AppState,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppState {
    grid_size: Option<u32>,
    view_background_color: &'static str,
}

#[derive(Serialize)]
struct Empty {}

struct BoundedBytes(Vec<u8>);

impl Write for BoundedBytes {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if bytes.len() > MAX_FILE_BYTES.saturating_sub(self.0.len()) {
            return Err(io::Error::other("the scene exceeds the 16 MiB output limit"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[derive(Clone, Copy, PartialEq, Serialize)]
struct Frame {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
    angle: f64,
}

impl Frame {
    fn from_bounds(bounds: Rect) -> Self {
        Self { x: bounds.x0, y: bounds.y0, width: bounds.width(), height: bounds.height(), angle: 0.0 }
    }

    fn rotated(center: Point, width: f64, height: f64, angle: f64) -> Self {
        Self { x: center.x - width / 2.0, y: center.y - height / 2.0, width, height, angle: angle.rem_euclid(std::f64::consts::TAU) }
    }
}

#[derive(PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "lowercase", rename_all_fields = "camelCase")]
enum Geometry {
    Rectangle,
    Ellipse,
    Diamond,
    Line {
        points: Vec<[f64; 2]>,
        start_binding: Option<()>,
        end_binding: Option<()>,
        start_arrowhead: Option<()>,
        end_arrowhead: Option<()>,
        last_committed_point: Option<()>,
    },
    Text {
        text: String,
        original_text: String,
        font_size: f64,
        font_family: u8,
        text_align: &'static str,
        vertical_align: &'static str,
        line_height: f64,
        container_id: Option<()>,
        auto_resize: bool,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Element {
    id: String,
    #[serde(flatten)]
    frame: Frame,
    #[serde(flatten)]
    geometry: Geometry,
    stroke_color: String,
    background_color: String,
    fill_style: &'static str,
    stroke_width: f64,
    stroke_style: &'static str,
    roughness: u8,
    opacity: u8,
    seed: u32,
    version: u32,
    version_nonce: u32,
    updated: u64,
    is_deleted: bool,
    group_ids: [(); 0],
    bound_elements: [(); 0],
    frame_id: Option<()>,
    roundness: Option<()>,
    link: Option<()>,
    locked: bool,
}

#[derive(Clone, Copy)]
enum Ink {
    Fill(Rgba),
    Stroke { color: Rgba, width: f64, style: &'static str },
}

impl Ink {
    fn opacity(self) -> u8 {
        let color = match self {
            Self::Fill(color) | Self::Stroke { color, .. } => color,
        };
        ((u16::from(color.a) * 100 + 127) / 255) as u8
    }

    fn complements(self, item: &Element) -> bool {
        item.opacity == self.opacity()
            && match self {
                Self::Fill(_) => item.background_color == TRANSPARENT && item.stroke_color != TRANSPARENT,
                Self::Stroke { .. } => item.stroke_color == TRANSPARENT && item.background_color != TRANSPARENT,
            }
    }

    fn apply(self, item: &mut Element) {
        let hex = |color: Rgba| format!("#{:02x}{:02x}{:02x}", color.r, color.g, color.b);
        match self {
            Self::Fill(color) => item.background_color = hex(color),
            Self::Stroke { color, width, style } => {
                item.stroke_color = hex(color);
                item.stroke_width = width;
                item.stroke_style = style;
            }
        }
    }
}

struct SceneTarget {
    layout: PageLayout,
    elements: Vec<Element>,
    notes: BTreeSet<&'static str>,
    clip_depth: usize,
    can_merge: bool,
    points: usize,
    text_bytes: usize,
    limit: Option<&'static str>,
}

impl SceneTarget {
    fn new(layout: PageLayout) -> Self {
        Self { layout, elements: Vec::new(), notes: BTreeSet::new(), clip_depth: 0, can_merge: false, points: 0, text_bytes: 0, limit: None }
    }

    fn add(&mut self, frame: Frame, geometry: Geometry, ink: Ink) {
        if ink.opacity() == 0 || self.limit.is_some() {
            return;
        }
        if self.can_merge
            && let Some(last) = self.elements.last_mut()
            && last.frame == frame
            && last.geometry == geometry
            && ink.complements(last)
        {
            ink.apply(last);
            self.can_merge = false;
            return;
        }
        if self.elements.len() >= MAX_ELEMENTS {
            self.limit = Some("the scene exceeds the 10,000 element limit");
            return;
        }
        if let Geometry::Line { points, .. } = &geometry {
            if points.len() > MAX_SCENE_POINTS.saturating_sub(self.points) {
                self.limit = Some("the scene exceeds the 160,000 path point limit");
                return;
            }
            self.points += points.len();
        }
        let serial = self.elements.len() as u32 + 1;
        let mut item = Element {
            id: format!("dia-{serial:x}"),
            frame,
            geometry,
            stroke_color: TRANSPARENT.to_owned(),
            background_color: TRANSPARENT.to_owned(),
            fill_style: "solid",
            stroke_width: 1.0,
            stroke_style: "solid",
            roughness: 0,
            opacity: ink.opacity(),
            seed: serial,
            version: 1,
            version_nonce: serial,
            updated: 0,
            is_deleted: false,
            group_ids: [],
            bound_elements: [],
            frame_id: None,
            roundness: None,
            link: None,
            locked: false,
        };
        ink.apply(&mut item);
        self.elements.push(item);
        self.can_merge = true;
    }

    fn color(&mut self, paint: &Paint) -> Option<Rgba> {
        match paint {
            Paint::Solid(color) => Some(*color),
            Paint::Gradient(gradient) => {
                self.notes.insert("Gradients were exported as solid colors.");
                gradient.stops.iter().find(|stop| stop.color.a != 0).map(|stop| stop.color)
            }
        }
    }

    fn path(&mut self, path: &BezPath, ink: Ink) {
        if self.limit.is_some() || self.clip_depth != 0 {
            self.can_merge = false;
            return;
        }
        let Some(contours) = contours(path, self.layout.to_px) else {
            self.notes.insert("An oversized path was omitted.");
            self.can_merge = false;
            return;
        };
        if matches!(ink, Ink::Fill(_)) && contours.len() > 1 {
            self.notes.insert("Compound fills with multiple contours were omitted; available strokes were retained.");
            self.can_merge = false;
            return;
        }
        for contour in contours {
            let close = matches!(ink, Ink::Fill(_)) || contour.closed;
            if let Some((frame, geometry)) = contour.element(close) {
                if contour.curved && matches!(geometry, Geometry::Line { .. }) {
                    self.notes.insert("Curves outside simple ellipses were approximated with editable line points.");
                }
                self.add(frame, geometry, ink);
            }
        }
    }

    fn text(&mut self, run: &TextRun<'_>) -> bool {
        self.can_merge = false;
        if self.limit.is_some() || self.clip_depth != 0 || run.glyphs.is_empty() {
            return true;
        }

        let mut start = usize::MAX;
        let mut end = 0;
        let mut left = f64::INFINITY;
        let mut right = f64::NEG_INFINITY;
        let first = run.glyphs.first().map_or(0.0, |glyph| glyph.y);
        for glyph in run.glyphs {
            start = start.min(glyph.chars.start);
            end = end.max(glyph.chars.end);
            left = left.min(glyph.x);
            right = right.max(glyph.x + glyph.advance);
            if (first - glyph.y).abs() > 1.0e-5 {
                return false;
            }
        }
        let Some(text) = run.source.slice(&(start..end)) else {
            return false;
        };
        if text.trim().is_empty() {
            return true;
        }
        if text.len() > MAX_TEXT_BYTES.saturating_sub(self.text_bytes) {
            self.limit = Some("the scene exceeds the 1 MiB text limit");
            return true;
        }

        let transform = self.layout.to_px * run.to_paper;
        let [a, b, c, d, _, _] = transform.as_coeffs();
        let x_axis = Vec2::new(a, b);
        let y_axis = Vec2::new(-c, -d);
        let x_scale = x_axis.hypot();
        let y_scale = y_axis.hypot();
        if x_scale <= 0.0 || y_scale <= 0.0 || b * c - a * d <= 0.0 || x_axis.dot(y_axis).abs() > x_scale * y_scale * 1.0e-6 {
            return false;
        }
        let font_size = run.size * y_scale;
        let width = (right - left) * x_scale;
        let height = font_size * 1.25;
        let top_left = transform * Point::new(left, first + run.size * 0.85);
        let center = top_left + x_axis * (width / (2.0 * x_scale)) + y_axis * (height / (2.0 * y_scale));
        if !center.is_finite() || !(font_size.is_finite() && font_size > 0.0 && width.is_finite() && width > 0.0) {
            return false;
        }
        let frame = Frame::rotated(center, width, height, b.atan2(a));
        let content: String = text.chars().map(|ch| if ch.is_control() { ' ' } else { ch }).collect();
        let geometry = Geometry::Text {
            original_text: content.clone(),
            text: content,
            font_size,
            font_family: 2,
            text_align: "left",
            vertical_align: "top",
            line_height: 1.25,
            container_id: None,
            auto_resize: true,
        };
        self.text_bytes += text.len();
        self.notes.insert("Editable text uses a standard sans face; original font metrics and formatting may differ.");
        self.add(frame, geometry, Ink::Stroke { color: run.color, width: 1.0, style: "solid" });
        self.can_merge = false;
        true
    }
}

impl Target for SceneTarget {
    fn to_px(&self) -> Affine {
        self.layout.to_px
    }

    fn size(&self) -> (f64, f64) {
        (self.layout.width, self.layout.height)
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, _even_odd: bool) {
        if let Some(color) = self.color(paint) {
            self.path(path, Ink::Fill(color));
        }
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _paint_transform: Affine) {
        self.fill(path, paint, even_odd);
    }

    fn stroke(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint) {
        let Some(color) = self.color(paint) else { return };
        let style = if stroke.dash_pattern.is_empty() {
            "solid"
        } else {
            self.notes.insert("Dash patterns were reduced to the editor's dashed line style.");
            "dashed"
        };
        let width = stroke.width * PPI;
        if width.is_finite() {
            self.path(path, Ink::Stroke { color, width: width.max(0.01), style });
        } else {
            self.notes.insert("An invalid stroke width was omitted.");
            self.can_merge = false;
        }
    }

    fn can_blur(&self) -> bool {
        false
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, _sigma: f64, draw: F) {
        draw(self);
    }

    fn push_clip(&mut self, _path: &BezPath) {
        self.clip_depth = self.clip_depth.saturating_add(1);
        self.can_merge = false;
        self.notes.insert("Clipped artwork was omitted.");
    }

    fn pop_clip(&mut self) {
        self.clip_depth = self.clip_depth.saturating_sub(1);
        self.can_merge = false;
    }

    fn image(&mut self, _image: &std::sync::Arc<Pixmap>, _place: Affine) {
        self.can_merge = false;
        self.notes.insert("Raster pictures were omitted.");
    }

    fn mark(&self) -> usize {
        self.clip_depth
    }

    fn rewind(&mut self, mark: usize) {
        self.clip_depth = self.clip_depth.min(mark);
        self.can_merge = false;
    }

    fn wants_labels(&self) -> bool {
        true
    }

    fn begin_shape(&mut self, _label: &ShapeLabel<'_>) {
        self.can_merge = false;
    }

    fn end_shape(&mut self) {
        self.can_merge = false;
    }

    fn wants_text(&self) -> bool {
        true
    }

    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        self.text(run)
    }
}

#[derive(Default)]
struct Contour {
    points: Vec<Point>,
    closed: bool,
    curved: bool,
}

impl Contour {
    fn element(&self, close: bool) -> Option<(Frame, Geometry)> {
        let first = *self.points.first()?;
        let bounds = self.points.iter().skip(1).fold(Rect::from_points(first, first), |bounds, &point| bounds.union_pt(point));
        let width = bounds.width();
        let height = bounds.height();
        if self.points.len() < 2 || !bounds.is_finite() || width == 0.0 && height == 0.0 {
            return None;
        }
        let mut frame = Frame::from_bounds(bounds);
        if close && width > 0.0 && height > 0.0 {
            if self.diamond(bounds) {
                return Some((frame, Geometry::Diamond));
            }
            if let Some(rect) = self.rectangle(bounds) {
                return Some((rect, Geometry::Rectangle));
            }
            if self.ellipse(bounds) {
                return Some((frame, Geometry::Ellipse));
            }
        }
        frame.x = first.x;
        frame.y = first.y;
        let mut points: Vec<_> = self.points.iter().map(|point| [point.x - first.x, point.y - first.y]).collect();
        if close {
            points.push([0.0, 0.0]);
        }
        let geometry =
            Geometry::Line { points, start_binding: None, end_binding: None, start_arrowhead: None, end_arrowhead: None, last_committed_point: None };
        Some((frame, geometry))
    }

    fn rectangle(&self, bounds: Rect) -> Option<Frame> {
        let [a, b, c, d] = self.points.as_slice() else { return None };
        let x = *b - *a;
        let y = *d - *a;
        let width = x.hypot();
        let height = y.hypot();
        let epsilon = 1.0e-6;
        if width <= epsilon || height <= epsilon || x.dot(y).abs() > width * height * epsilon || (*a + x + y).distance(*c) > epsilon {
            return None;
        }
        if x.x.abs() <= epsilon || x.y.abs() <= epsilon {
            return Some(Frame::from_bounds(bounds));
        }
        Some(Frame::rotated(a.midpoint(*c), width, height, x.y.atan2(x.x)))
    }

    fn diamond(&self, bounds: Rect) -> bool {
        let [a, b, c, d] = self.points.as_slice() else { return false };
        let center = bounds.center();
        if a.midpoint(*c).distance(center) > 1.0e-6 || b.midpoint(*d).distance(center) > 1.0e-6 {
            return false;
        }
        let sides =
            [Point::new(bounds.x0, center.y), Point::new(center.x, bounds.y0), Point::new(bounds.x1, center.y), Point::new(center.x, bounds.y1)];
        sides.into_iter().all(|side| self.points.iter().any(|point| point.distance(side) < 1.0e-6))
    }

    fn ellipse(&self, bounds: Rect) -> bool {
        if !self.closed || !self.curved || self.points.len() < 16 {
            return false;
        }
        let center = bounds.center();
        let rx = bounds.width() * 0.5;
        let ry = bounds.height() * 0.5;
        let scaled = |point: &Point| Vec2::new((point.x - center.x) / rx, (point.y - center.y) / ry);
        self.points.iter().zip(self.points.iter().cycle().skip(1)).all(|(point, next)| {
            let point = scaled(point);
            (point.hypot2() - 1.0).abs() < 0.0025 && (point - scaled(next)).hypot2() < 0.04
        })
    }
}

/// Bounded sampling: at most 24 segments per curve, retaining every original endpoint.
fn contours(path: &BezPath, to_px: Affine) -> Option<Vec<Contour>> {
    if path.elements().len() > MAX_PATH_POINTS {
        return None;
    }
    let mut room = MAX_PATH_POINTS;
    let mut all = Vec::new();
    let mut contour = Contour::default();
    let mut pen = Point::ORIGIN;
    for element in path.elements() {
        let cost = match element {
            PathEl::QuadTo(..) | PathEl::CurveTo(..) => CURVE_STEPS as usize,
            PathEl::MoveTo(..) | PathEl::LineTo(..) => 1,
            PathEl::ClosePath => 0,
        };
        room = room.checked_sub(cost)?;
        match *element {
            PathEl::MoveTo(point) => {
                finish(&mut all, std::mem::take(&mut contour));
                pen = to_px * point;
                contour.points.push(pen);
            }
            PathEl::LineTo(point) => {
                pen = to_px * point;
                contour.points.push(pen);
            }
            PathEl::QuadTo(control, point) => {
                let end = to_px * point;
                let curve = QuadBez::new(pen, to_px * control, end);
                append_curve(&mut contour, curve);
                pen = end;
            }
            PathEl::CurveTo(first, second, point) => {
                let end = to_px * point;
                let curve = CubicBez::new(pen, to_px * first, to_px * second, end);
                append_curve(&mut contour, curve);
                pen = end;
            }
            PathEl::ClosePath => {
                contour.closed = true;
                if let Some(first) = contour.points.first() {
                    pen = *first;
                }
            }
        }
    }
    finish(&mut all, contour);
    Some(all)
}

fn append_curve(contour: &mut Contour, curve: impl ParamCurve) {
    contour.curved = true;
    contour.points.extend((1..=CURVE_STEPS).map(|step| curve.eval(f64::from(step) / f64::from(CURVE_STEPS))));
}

fn finish(all: &mut Vec<Contour>, mut contour: Contour) {
    contour.points.dedup();
    if let [first, .., last] = contour.points.as_slice()
        && first.distance(*last) < 1.0e-6
    {
        contour.closed = true;
        contour.points.pop();
    }
    if contour.points.len() > 1 {
        all.push(contour);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    use serde_json::Value;

    fn lines(mut shape: ShapeBuilder, points: &[(f64, f64)]) -> ShapeBuilder {
        for (index, (x, y)) in points.iter().enumerate() {
            let row = RowKey::Ix(index as u32);
            let kind = if index == 0 { "MoveTo" } else { "LineTo" };
            shape = shape.row_type("Geometry", Some(0), row.clone(), kind).row_cell("Geometry", Some(0), row.clone(), "X", &x.to_string()).row_cell(
                "Geometry",
                Some(0),
                row,
                "Y",
                &y.to_string(),
            );
        }
        shape
    }

    fn drawing() -> Document {
        let block = lines(
            ShapeBuilder::new(1)
                .cell("Width", "2")
                .cell("Height", "1")
                .cell("PinX", "1")
                .cell("PinY", "1")
                .cell("FillPattern", "1")
                .cell("FillForegnd", "#336699")
                .cell("LinePattern", "1")
                .cell("LineColor", "#112233")
                .cell("LineWeight", "0.02")
                .row_cell("Character", None, RowKey::Ix(0), "Size", "0.16")
                .text("First block"),
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0), (0.0, 0.0)],
        );
        let bent = lines(
            ShapeBuilder::new(2)
                .cell("Width", "2")
                .cell("Height", "2")
                .cell("PinX", "4")
                .cell("PinY", "1")
                .cell("FillPattern", "0")
                .cell("LinePattern", "1")
                .cell("LineColor", "#000000")
                .cell("LineWeight", "0.015"),
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (2.0, 1.0)],
        );
        DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "8").cell("PageHeight", "6").shape(block).shape(bent)).build()
    }

    #[test]
    fn native_paths_and_text_become_editable_scene_elements() {
        let output = export_page(&mut Renderer::default(), &drawing(), 1).expect("a native page exports");
        assert_eq!((output.width, output.height), (768, 576));
        let scene: Value = serde_json::from_slice(&output.bytes).expect("scene JSON");
        assert_eq!(scene["type"], "excalidraw");
        assert_eq!(scene["version"], 2);
        let elements = scene["elements"].as_array().expect("elements");
        assert_eq!(elements.len(), output.elements);
        assert!(output.notes.iter().any(|note| note.contains("standard sans")));
        let rectangles: Vec<_> = elements.iter().filter(|item| item["type"] == "rectangle").collect();
        assert_eq!(rectangles.len(), 1, "the outline and fill make one editable rectangle: {elements:?}");
        assert_eq!(rectangles[0]["backgroundColor"], "#336699");
        assert_eq!(rectangles[0]["strokeColor"], "#112233");
        assert_eq!(rectangles[0]["width"], 192.0);
        let line = elements.iter().find(|item| item["type"] == "line").expect("editable bent path");
        assert_eq!(line["points"], serde_json::json!([[0.0, 0.0], [96.0, 0.0], [96.0, -96.0], [192.0, -96.0]]));
        assert!(elements.iter().any(|item| item["type"] == "text" && item["text"] == "First block"), "{elements:?}");
    }

    #[test]
    fn a_missing_page_is_refused_in_words() {
        let error = export_page(&mut Renderer::default(), &drawing(), 2).expect_err("missing page");
        assert!(error.contains("page") && error.contains('2'), "{error}");
    }

    #[test]
    fn ellipse_and_diamond_have_native_editable_shape_types() {
        use kurbo::{Ellipse, Shape as _};
        let layout = PageLayout::of(&drawing(), 1, PPI).unwrap();
        let mut target = SceneTarget::new(layout);
        target.fill(&Ellipse::new((2.0, 3.0), (1.0, 0.5), 0.0).to_path(0.001), &Paint::Solid(Rgba::BLACK), false);
        let mut diamond = BezPath::new();
        diamond.move_to((3.0, 3.0));
        diamond.line_to((4.0, 4.0));
        diamond.line_to((5.0, 3.0));
        diamond.line_to((4.0, 2.0));
        diamond.close_path();
        target.fill(&diamond, &Paint::Solid(Rgba::BLACK), false);
        assert!(matches!(target.elements.first().map(|item| &item.geometry), Some(Geometry::Ellipse)));
        assert!(matches!(target.elements.get(1).map(|item| &item.geometry), Some(Geometry::Diamond)));
    }

    #[test]
    fn unsupported_clips_are_not_leaked_as_unclipped_artwork() {
        use kurbo::Shape as _;
        let layout = PageLayout::of(&drawing(), 1, PPI).unwrap();
        let mut target = SceneTarget::new(layout);
        let clip = Rect::new(0.1, 0.1, 0.2, 0.2).to_path(0.1);
        let block = Rect::new(0.0, 0.0, 2.0, 2.0).to_path(0.1);
        target.push_clip(&clip);
        target.fill(&block, &Paint::Solid(Rgba::BLACK), false);
        target.pop_clip();
        assert!(target.elements.is_empty());
        assert!(target.notes.contains("Clipped artwork was omitted."));
        target.fill(&block, &Paint::Solid(Rgba::BLACK), false);
        assert_eq!(target.elements.len(), 1);
    }

    #[test]
    fn the_writer_refuses_an_append_beyond_its_byte_limit() {
        let mut output = BoundedBytes(vec![0; MAX_FILE_BYTES - 1]);
        let error = output.write(&[1, 2]).expect_err("past the byte limit");
        assert!(error.to_string().contains("16 MiB"));
        assert_eq!(output.0.len(), MAX_FILE_BYTES - 1);
    }

    #[test]
    fn clipboard_uses_its_own_envelope_with_the_same_editable_elements() {
        let doc = drawing();
        let mut renderer = Renderer::default();
        let page: Value = serde_json::from_slice(&export_page(&mut renderer, &doc, 1).unwrap().bytes).unwrap();
        let clipboard: Value = serde_json::from_slice(&copy_page(&mut renderer, &doc, 1).unwrap().bytes).unwrap();
        assert_eq!(clipboard["type"], "excalidraw/clipboard");
        assert_eq!(clipboard["elements"], page["elements"]);
        assert_eq!(clipboard["files"], serde_json::json!({}));
        let keys = clipboard.as_object().unwrap();
        assert_eq!(keys.len(), 3, "the clipboard has no file-only metadata");
    }
}
