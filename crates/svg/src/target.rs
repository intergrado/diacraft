//! The SVG writer: a [`Target`] that writes what the walk of a page says as SVG elements.
//!
//! Every path is written in output units (CSS pixels, y down) with the page's transform applied, so an element needs no transform of its
//! own; a gradient, a picture and a text run carry the one matrix they need. A clip is a `clipPath` with a `<g>` around what it clips, a
//! blurred shadow is a `<g>` with a `feGaussianBlur` filter whose region is the shadow's own box, and a picture is a PNG in a data URI. A
//! moved drawing (a reflection's mirrored copy) is a `<g>` with a `transform`: what is inside is written where it would be unmoved, and the
//! group moves it, with the clips, masks and gradients of what it holds.
//! Strokes are uniform in scale (the page transform is a scale and a flip), so a width or a dash in paper inches is the same number times
//! the scale.

mod gradient;
mod hidden;
mod images;
mod link;

use std::collections::HashSet;
use std::fmt::Write as _;
use std::ops::Range;
use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_render::export::{ExportError, TextMode};
use diacraft_render::{ImageCell, Layer, Paint, Pixmap, ShapeLabel, Target, TextRun, without_points};
use kurbo::{Affine, BezPath, Cap, Join, PathEl, Rect, Stroke};

use crate::html::HtmlLinks;
use crate::num::{coord, hex, matrix, num, opacity};
use hidden::{Finished, Hidden};

/// A shape's group in the file carries the SVG standard's own title and description. The group's `<title>` is the alt text's title and its `<desc>` the
/// description, written as they are; **a shape with no alt text at all gets its name as the `<title>`** (so that every shape has an accessible name, and a file read by a program that knows no
/// alt text lists the shapes by their names). This departs, which writes no group and no name for a shape with no alt text: to flip it, set this to `false`.
const NAME_FALLBACK: bool = true;

/// The most characters of a shape's name written as its title.
const MAX_NAME_CHARS: usize = 1_024;

/// A group opened and not yet closed.
enum Open {
    Clip,
    /// A group with a `transform`: the transform in force before it.
    Moved {
        before: Affine,
    },
    /// A shape's group: `written` says whether a `<g>` was opened for it (a shape with nothing to say of itself has none, and is closed as nothing), and `linked`
    /// whether an `<a>` was opened around it (a web page's link, closed after the group).
    Shape {
        written: bool,
        linked: bool,
    },
    /// A blurred layer: what was in the body when it opened (the layer's own content is written in a fresh body), its deviation in
    /// output units, and the box of what has been drawn in it.
    Blur {
        outer: String,
        sigma: f64,
        bbox: Option<Rect>,
        /// The transform in force when it opened.
        at: Affine,
    },
    /// The mask of a masked layer, written in a fresh body as a blur's content is.
    Mask {
        outer: String,
        layer: Layer,
    },
    /// The content of a masked layer, in the group that wears the mask.
    Masked,
    /// A shape a layer hides: what was in the body and the definitions when it opened, its own content being written in fresh ones.
    Hidden {
        body: String,
        defs: String,
    },
}

pub(crate) struct SvgTarget {
    /// The page to output units. Elements are written through it; a `transform` in force moves what they are in.
    to_px: Affine,
    /// The transforms in force ([`Target::push_transform`]), together: paper inches to paper inches.
    moved: Affine,
    size: (f64, f64),
    /// Output units to a paper inch.
    scale: f64,
    defs: String,
    body: String,
    next_id: u32,
    open: Vec<Open>,
    pub(crate) text: TextMode,
    /// Bytes written so far, the held ones in `Open::Blur` included.
    bytes: usize,
    /// The most bytes the file may be.
    cap: usize,
    overflow: bool,
    /// The first picture that could not be encoded: the file would lack it, so the export fails and says so.
    failed: Option<ExportError>,
    /// What an SVG that stands inline in a web page adds; `None` for a file of its own.
    inline: Option<Inline>,
    hidden: Hidden,
}

/// What an SVG inside a web page is made with (`html.rs`): the prefix of every id it defines, so that the pages of one file never share an id, and the links and anchors of the
/// shapes, which the caller checked.
struct Inline {
    prefix: String,
    /// The page this picture is of. A background page is drawn behind the pages that use it, and a shape of it has its anchor's `id` only in its own page's picture.
    page: u32,
    links: Arc<HtmlLinks>,
    /// The shapes, by page and `ID`, whose link the writer refused to write (an address its own check does not take, or a link inside a link). Each is counted once, however many
    /// pictures draw it: a background page is drawn behind each page that uses it.
    dropped: HashSet<(u32, u32)>,
}

impl SvgTarget {
    pub(crate) fn new(to_px: Affine, size: (f64, f64), text: TextMode, cap: usize) -> SvgTarget {
        let scale = to_px.determinant().abs().sqrt();
        SvgTarget {
            to_px,
            moved: Affine::IDENTITY,
            size,
            scale,
            defs: String::new(),
            body: String::new(),
            next_id: 1,
            open: Vec::new(),
            text,
            bytes: 0,
            cap,
            overflow: false,
            failed: None,
            inline: None,
            hidden: Hidden::default(),
        }
    }

    /// A target for the SVG of page `page` inside a web page: ids start with `p<page>-`, the picture's address is `href` (HTML has no `xlink`), and the shapes in `links` are wrapped in a link.
    pub(crate) fn inline(to_px: Affine, size: (f64, f64), text: TextMode, cap: usize, page: u32, links: Arc<HtmlLinks>) -> SvgTarget {
        let mut target = SvgTarget::new(to_px, size, text, cap);
        target.inline = Some(Inline { prefix: format!("p{page}-"), page, links, dropped: HashSet::new() });
        target
    }

    /// Asks the walk for the shapes a layer hides, written in groups that are not drawn.
    pub(crate) fn ask_hidden(&mut self, asked: bool) {
        self.hidden.asked = asked;
    }

    /// Output units to a paper inch.
    pub(crate) fn scale(&self) -> f64 {
        self.scale
    }

    pub(crate) fn to_px_matrix(&self) -> Affine {
        self.to_px
    }

    /// Appends to the body, unless the file is already past its cap.
    pub(crate) fn put(&mut self, text: &str) {
        if self.fits(text) {
            self.body.push_str(text);
        }
    }

    fn fits(&mut self, text: &str) -> bool {
        if self.in_hidden() {
            // What a layer hides goes first when the file would pass its bytes, so it is counted apart.
            return self.hidden.hold(text.len(), self.cap.saturating_sub(self.bytes));
        }
        self.bytes = self.bytes.saturating_add(text.len());
        if self.bytes.saturating_add(self.hidden.bytes()) > self.cap {
            self.hidden.give_up();
        }
        self.overflow |= self.bytes > self.cap;
        self.bytes <= self.cap
    }

    fn in_hidden(&self) -> bool {
        self.open.iter().any(|open| matches!(open, Open::Hidden { .. }))
    }

    /// Takes back the bytes of text set aside to be written again.
    fn release(&mut self, len: usize) {
        if self.in_hidden() {
            self.hidden.release(len);
        } else {
            self.bytes = self.bytes.saturating_sub(len);
        }
    }

    fn put_def(&mut self, text: &str) {
        if self.fits(text) {
            self.defs.push_str(text);
        }
    }

    fn id(&mut self, prefix: &str) -> String {
        let id = format!("{}{prefix}{}", self.inline.as_ref().map_or("", |i| i.prefix.as_str()), self.next_id);
        self.next_id = self.next_id.saturating_add(1);
        id
    }

    /// The path data of `path` (paper inches) in output units.
    fn path_data(&self, path: &BezPath) -> String {
        let mut d = String::new();
        let at = |d: &mut String, letter: char, points: &[kurbo::Point]| {
            d.push(letter);
            for (i, p) in points.iter().enumerate() {
                let q = self.to_px * *p;
                if i > 0 {
                    d.push(' ');
                }
                let _ = write!(d, "{} {}", coord(q.x), coord(q.y)); // Writing to a String does not fail.
            }
        };
        for el in path.elements() {
            match *el {
                PathEl::MoveTo(p) => at(&mut d, 'M', &[p]),
                PathEl::LineTo(p) => at(&mut d, 'L', &[p]),
                PathEl::QuadTo(a, p) => at(&mut d, 'Q', &[a, p]),
                PathEl::CurveTo(a, b, p) => at(&mut d, 'C', &[a, b, p]),
                PathEl::ClosePath => d.push('Z'),
            }
        }
        d
    }

    /// Grows the box of the blurred layer being drawn, if there is one, by `path` (paper inches) and half a stroke width (output units).
    fn grow_blur_box(&mut self, path: &BezPath, half_width: f64) {
        let (to_px, moved) = (self.to_px, self.moved);
        if let Some(Open::Blur { bbox, at, .. }) = self.open.iter_mut().rev().find(|o| matches!(o, Open::Blur { .. })) {
            // The box is in the units of the filtered group: moved by the transforms opened inside it, not by those around it.
            let within = to_px * at.inverse() * moved;
            let b = within.transform_rect_bbox(path.control_box()).inflate(half_width, half_width);
            *bbox = Some(bbox.map_or(b, |old| old.union(b)));
        }
    }

    /// The attributes that paint with `paint` as `fill` or `stroke` (`attr`), or `None` for a colour with no ink. A gradient is written to
    /// the definitions; `to_space` takes the gradient's own space to paper inches.
    fn paint_attrs(&mut self, attr: &str, paint: &Paint, to_space: Affine) -> Option<String> {
        match paint {
            Paint::Solid(c) => solid_attrs(attr, *c),
            Paint::Gradient(g) => {
                let id = self.gradient(g, self.to_px * to_space);
                Some(format!("{attr}=\"url(#{id})\""))
            }
        }
    }

    fn fill_with(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        let d = self.path_data(path);
        if d.is_empty() {
            return;
        }
        let Some(attrs) = self.paint_attrs("fill", paint, paint_transform) else { return };
        self.grow_blur_box(path, 0.0);
        let rule = if even_odd { " fill-rule=\"evenodd\"" } else { "" };
        self.put(&format!("<path d=\"{d}\" {attrs}{rule}/>\n"));
    }

    /// Closes the innermost group.
    fn close_top(&mut self) {
        match self.open.pop() {
            Some(Open::Clip | Open::Masked) => self.put("</g>\n"),
            Some(Open::Moved { before }) => {
                self.moved = before;
                self.put("</g>\n");
            }
            // A mask cut short is dropped with what it was to be: its group was never opened.
            Some(Open::Mask { outer, .. }) => {
                let inner = std::mem::replace(&mut self.body, outer);
                self.release(inner.len());
            }
            Some(Open::Hidden { body, defs }) => self.close_hidden(body, defs),
            Some(Open::Shape { written, linked }) => {
                if written {
                    self.put("</g>\n");
                }
                if linked {
                    self.put("</a>\n");
                }
            }
            Some(Open::Blur { outer, sigma, bbox, .. }) => {
                let inner = std::mem::replace(&mut self.body, outer);
                // Bytes held for the layer were counted when written; the layer's content is put back in the body whole.
                self.release(inner.len());
                let Some(b) = bbox else {
                    return;
                };
                let id = self.id("b");
                // The filter's region is the shadow's own box and three deviations around it, where the blur has faded.
                let r = b.inflate(3.0 * sigma + 2.0, 3.0 * sigma + 2.0);
                self.put_def(&format!(
                    "<filter id=\"{id}\" filterUnits=\"userSpaceOnUse\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" color-interpolation-filters=\"sRGB\"><feGaussianBlur stdDeviation=\"{}\"/></filter>\n",
                    coord(r.x0),
                    coord(r.y0),
                    coord(r.width()),
                    coord(r.height()),
                    num(sigma, 4)
                ));
                self.put(&format!("<g filter=\"url(#{id})\">\n"));
                self.put(&inner);
                self.put("</g>\n");
            }
            None => {}
        }
    }

    /// The file, or why there is none, the shapes whose link was left out (by page and `ID`): the address is not one a web page may hold, or the link would stand inside another, and
    /// how many hidden shapes it holds. A target made by [`SvgTarget::inline`] gives the root element alone, with no
    /// XML declaration, for a web page to hold; any other gives the file of its own.
    pub(crate) fn finish_with(mut self, title: Option<&str>, description: Option<&str>) -> Result<Finished, ExportError> {
        self.rewind(0);
        if let Some(e) = self.failed.take() {
            return Err(e);
        }
        if self.overflow {
            return Err(ExportError::TooLarge(format!("the file would pass {} bytes", self.cap)));
        }
        let (w, h) = self.size;
        let mut out = String::with_capacity(self.defs.len() + self.body.len() + 512);
        if self.inline.is_some() {
            let _ = writeln!(
                out,
                "<svg xmlns=\"http://www.w3.org/2000/svg\" role=\"img\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">",
                w = coord(w),
                h = coord(h)
            );
        } else {
            out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
            let _ = writeln!(
                out,
                "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\" version=\"1.1\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">",
                w = coord(w),
                h = coord(h)
            );
        }
        // A title or a description with nothing but white space is never written (SVG 2, 5.7).
        if let Some(title) = title.filter(|t| !is_blank(t)) {
            let _ = writeln!(out, "<title>{}</title>", diacraft_report::html::escape(title));
        }
        if let Some(description) = description.filter(|d| !is_blank(d)) {
            let _ = writeln!(out, "<desc>{}</desc>", diacraft_report::html::escape(description));
        }
        // The head and the foot of the file take room of their own: the hidden shapes are given up first.
        let drawn = out.len() + self.defs.len() + self.body.len() + "<defs>\n</defs>\n</svg>\n".len();
        if drawn.saturating_add(self.hidden.bytes()) > self.cap {
            self.hidden.give_up();
        }
        if !self.defs.is_empty() || self.hidden.has_defs() {
            out.push_str("<defs>\n");
            out.push_str(&self.defs);
            self.hidden.write_defs(&mut out);
            out.push_str("</defs>\n");
        }
        self.hidden.write_body(&self.body, &mut out);
        out.push_str("</svg>\n");
        let totals = self.hidden.totals();
        Ok((out, self.inline.map_or_else(HashSet::new, |i| i.dropped), totals))
    }
}

impl Target for SvgTarget {
    fn to_px(&self) -> Affine {
        self.to_px * self.moved
    }

    /// The file's own box, and for a shape a layer hides the page too: a picture of a part holds the page's hidden shapes.
    fn pixel_rect(&self) -> Rect {
        let (width, height) = self.size();
        let shown = Rect::new(0.0, 0.0, width, height);
        self.hidden.page.map_or(shown, |page| page.union(shown))
    }

    fn size(&self) -> (f64, f64) {
        self.size
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        self.fill_with(path, paint, even_odd, Affine::IDENTITY);
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, paint_transform: Affine) {
        self.fill_with(path, paint, even_odd, paint_transform);
    }

    fn stroke_with_paint_transform(&mut self, path: &BezPath, stroke: &Stroke, paint: &Paint, paint_transform: Affine) {
        let path = &*without_points(path);
        let d = self.path_data(path);
        if d.is_empty() {
            return;
        }
        let Some(attrs) = self.paint_attrs("stroke", paint, paint_transform) else { return };
        self.grow_blur_box(path, stroke.width * self.scale / 2.0 * stroke.miter_limit.clamp(1.0, 10.0));
        let cap = match stroke.start_cap {
            Cap::Butt => "butt",
            Cap::Square => "square",
            Cap::Round => "round",
        };
        let join = match stroke.join {
            Join::Bevel => "bevel",
            Join::Miter => "miter",
            Join::Round => "round",
        };
        let mut s = format!(
            "<path d=\"{d}\" fill=\"none\" {attrs} stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\"",
            num(stroke.width * self.scale, 4)
        );
        if stroke.join == Join::Miter {
            let _ = write!(s, " stroke-miterlimit=\"{}\"", num(stroke.miter_limit.max(1.0), 3));
        }
        if !stroke.dash_pattern.is_empty() {
            let dashes: Vec<String> = stroke.dash_pattern.iter().map(|d| num(d * self.scale, 4)).collect();
            let _ = write!(s, " stroke-dasharray=\"{}\"", dashes.join(" "));
            if stroke.dash_offset != 0.0 {
                let _ = write!(s, " stroke-dashoffset=\"{}\"", num(stroke.dash_offset * self.scale, 4));
            }
        }
        s.push_str("/>\n");
        self.put(&s);
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, sigma: f64, draw: F) {
        let depth = self.open.len();
        self.push_blur(sigma);
        draw(self);
        self.rewind(depth);
    }

    fn push_blur(&mut self, sigma: f64) {
        let outer = std::mem::take(&mut self.body);
        self.open.push(Open::Blur { outer, sigma: sigma * self.scale, bbox: None, at: self.moved });
    }

    fn pop_blur(&mut self) {
        if matches!(self.open.last(), Some(Open::Blur { .. })) {
            self.close_top();
        }
    }

    fn can_mask(&self) -> bool {
        true
    }

    fn push_mask(&mut self, layer: &Layer) {
        let outer = std::mem::take(&mut self.body);
        self.open.push(Open::Mask { outer, layer: *layer });
    }

    /// Writes the mask to the definitions and opens the group that wears it. A mask counts by lightness here: white shows and black hides, so
    /// outside a shape the ground is white and the shape black on it.
    fn mask_content(&mut self) {
        match self.open.pop() {
            Some(Open::Mask { outer, layer }) => {
                let inner = std::mem::replace(&mut self.body, outer);
                self.release(inner.len());
                let id = self.id("m");
                let r = self.to_px.transform_rect_bbox(layer.area);
                let place = format!("x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"", coord(r.x0), coord(r.y0), coord(r.width()), coord(r.height()));
                let ground = if layer.outside { format!("<rect {place} fill=\"#ffffff\"/>\n") } else { String::new() };
                self.put_def(&format!("<mask id=\"{id}\" maskUnits=\"userSpaceOnUse\" {place}>\n{ground}{inner}</mask>\n"));
                let fade = if layer.opacity < 1.0 { format!(" opacity=\"{}\"", num(layer.opacity.max(0.0), 4)) } else { String::new() };
                self.put(&format!("<g mask=\"url(#{id})\"{fade}>\n"));
                self.open.push(Open::Masked);
            }
            Some(other) => self.open.push(other),
            None => {}
        }
    }

    fn pop_mask(&mut self) {
        if matches!(self.open.last(), Some(Open::Masked)) {
            self.close_top();
        }
    }

    /// A group whose `transform` takes what is written in it, unmoved, to where `transform` puts it. A mask, a clip and a gradient of what is
    /// inside are in the group's own units, so they move with it.
    fn push_transform(&mut self, transform: Affine) {
        let m = self.to_px * transform * self.to_px.inverse();
        let m = if m.as_coeffs().iter().all(|c| c.is_finite()) { m } else { Affine::IDENTITY };
        self.put(&format!("<g transform=\"{}\">\n", matrix(m.as_coeffs())));
        self.open.push(Open::Moved { before: self.moved });
        self.moved *= transform;
    }

    fn pop_transform(&mut self) {
        if matches!(self.open.last(), Some(Open::Moved { .. })) {
            self.close_top();
        }
    }

    fn push_clip(&mut self, path: &BezPath) {
        let id = self.id("c");
        let d = self.path_data(path);
        // Clipped by the odd-crossings rule, as the fills the clips are made of are drawn.
        self.put_def(&format!("<clipPath id=\"{id}\"><path d=\"{d}\" clip-rule=\"evenodd\"/></clipPath>\n"));
        self.put(&format!("<g clip-path=\"url(#{id})\">\n"));
        self.open.push(Open::Clip);
    }

    fn pop_clip(&mut self) {
        self.close_top();
    }

    fn image(&mut self, image: &Arc<Pixmap>, place: Affine) {
        self.write_image(image, place);
    }

    fn image_cells(&mut self, image: &Arc<Pixmap>, cells: &[ImageCell]) {
        self.write_cells(image, cells);
    }

    fn shares_images(&self) -> bool {
        true
    }

    fn mark(&self) -> usize {
        self.open.len()
    }

    fn rewind(&mut self, mark: usize) {
        while self.open.len() > mark {
            self.close_top();
        }
    }

    fn wants_labels(&self) -> bool {
        true
    }

    fn wants_hidden(&self) -> bool {
        self.hidden.asked
    }

    fn begin_hidden(&mut self, paper: Rect) {
        self.hidden.page = Some(self.to_px().transform_rect_bbox(paper));
        self.open_hidden();
    }

    fn end_hidden(&mut self) {
        self.hidden.page = None;
        // A clip or a layer a drawing cut short left above it is closed first.
        let Some(at) = self.open.iter().rposition(|open| matches!(open, Open::Hidden { .. })) else {
            return;
        };
        self.rewind(at + 1);
        self.close_top();
    }

    fn begin_shape(&mut self, label: &ShapeLabel<'_>) {
        let title = (!is_blank(label.title)).then_some(label.title);
        let description = (!is_blank(label.description)).then_some(label.description);
        let name = || {
            let end = label.name.char_indices().nth(MAX_NAME_CHARS).map_or(label.name.len(), |(at, _)| at);
            label.name.get(..end).filter(|n| !is_blank(n))
        };
        let title = match (title, description) {
            (None, None) if NAME_FALLBACK => name(),
            (title, _) => title,
        };
        // In a web page a shape may be the target of a link (an anchor, which needs its own group) and may itself be a link (its group is inside an `<a>`).
        let (link, anchor) = self.page_link(label);
        if title.is_none() && description.is_none() && link.is_none() && anchor.is_none() {
            self.open.push(Open::Shape { written: false, linked: false });
            return;
        }
        let mut head = String::new();
        if let Some(link) = &link {
            head.push_str(link);
        }
        let grouped = title.is_some() || description.is_some() || anchor.is_some();
        if grouped {
            match anchor {
                Some(id) => {
                    let _ = writeln!(head, "<g id=\"{id}\">");
                }
                None => head.push_str("<g>\n"),
            }
            if let Some(title) = title {
                let _ = writeln!(head, "<title>{}</title>", diacraft_report::html::escape(title));
            }
            if let Some(description) = description {
                let _ = writeln!(head, "<desc>{}</desc>", diacraft_report::html::escape(description));
            }
        }
        self.put(&head);
        self.open.push(Open::Shape { written: grouped, linked: link.is_some() });
    }

    fn end_shape(&mut self) {
        // The innermost shape's group: a clip or a layer a drawing cut short left above it is closed first.
        let Some(at) = self.open.iter().rposition(|o| matches!(o, Open::Shape { .. })) else {
            return;
        };
        self.rewind(at + 1);
        self.close_top();
    }

    fn wants_text(&self) -> bool {
        self.text == TextMode::AsText
    }

    fn text_stretches(&mut self, run: &TextRun<'_>) -> Vec<Range<usize>> {
        crate::text::stretches(run)
    }

    fn text_run(&mut self, run: &TextRun<'_>) -> bool {
        crate::text::write_run(self, run)
    }
}

/// Whether a text holds nothing but white space (Unicode's `White_Space`).
fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

fn solid_attrs(attr: &str, c: Rgba) -> Option<String> {
    if c.a == 0 {
        return None;
    }
    let mut s = format!("{attr}=\"{}\"", hex(c));
    if let Some(o) = opacity(c.a) {
        let _ = write!(s, " {attr}-opacity=\"{o}\"");
    }
    Some(s)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/svg/src/target/tests.rs"]
mod tests;
