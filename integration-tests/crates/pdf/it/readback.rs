//! Reading a PDF back with the shared reader and interpreter, which know nothing of the writer: what was painted, in device points (y down,
//! the origin at the page's top-left corner), with what colour, and what text each glyph stands for.

use std::sync::Arc;

use craft_pdf::interpret::font::Glyph;
use craft_pdf::interpret::{
    BlendMode, ClipPath, Context, Device, GlyphDrawMode, Image, ImageData, InterpreterCache, InterpreterSettings, Paint, PathDrawMode, SoftMask,
    TransformExt,
};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _};

/// The marked content something was painted in, which says where in the structure tree it belongs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// None: a file with no structure tree.
    None,
    /// An artifact, which a reader that reads aloud passes over.
    Artifact,
    /// Content of the element that holds this number on the page.
    Element(i32),
}

/// One path the page painted.
#[derive(Clone, Debug)]
pub struct PaintedPath {
    /// Its box in device points.
    pub bbox: Rect,
    /// Its colour as straight RGBA bytes when it was painted with a colour; `None` when with a pattern (a gradient).
    pub rgba: Option<[u8; 4]>,
    pub stroked: bool,
    /// For a stroke, the width in points and the dash array.
    pub width: f32,
    pub dashes: Vec<f32>,
    pub even_odd: bool,
    pub mark: Mark,
}

/// One glyph the page painted.
#[derive(Clone, Debug)]
pub struct PaintedGlyph {
    /// The characters the file says it stands for.
    pub text: String,
    pub gid: u32,
    /// Where its origin is, in device points.
    pub origin: Point,
    /// How many device points a unit of its outline (font units) is, along x and along y.
    pub scale: (f64, f64),
    pub rgba: [u8; 4],
    /// Whether the font is embedded (its program is in the file).
    pub embedded: bool,
    /// Whether the outline has any elements (a space has none).
    pub drawn: bool,
    /// The box of the outline, in device points.
    pub ink: Rect,
    /// The glyph's outline (font units, y up) to device points, all six numbers: a lean shows in the third.
    pub matrix: [f64; 6],
    pub mark: Mark,
}

/// One glyph the page stroked as text (text render mode 1 or 2): a made-up bold.
#[derive(Clone, Debug)]
pub struct StrokedGlyph {
    /// The characters the file says it stands for.
    pub text: String,
    /// The stroke's width in device points.
    pub width: f64,
    pub rgba: [u8; 4],
    /// The line join, as the reader names it.
    pub join: String,
}

/// One picture the page (or a mask of it) painted.
#[derive(Clone, Debug)]
pub struct PaintedPicture {
    /// Where it lies, in device points.
    pub bbox: Rect,
    pub width: u32,
    pub height: u32,
    /// Its colour samples: one a pixel for a grey picture, three for a colour one.
    pub samples: Vec<u8>,
    pub grey: bool,
    /// The picture's own soft mask, one sample a pixel.
    pub alpha: Option<Vec<u8>>,
}

/// A soft mask the page drew through, and what its group holds.
#[derive(Debug)]
pub struct SeenMask {
    /// The reader's name of the mask, so that one set twice is kept once.
    name: String,
    pub inside: Box<Seen>,
}

#[derive(Default, Debug)]
pub struct Seen {
    pub paths: Vec<PaintedPath>,
    pub glyphs: Vec<PaintedGlyph>,
    /// The glyphs stroked as text, in order.
    pub glyph_strokes: Vec<StrokedGlyph>,
    pub images: Vec<Affine>,
    /// The matrix of each shading pattern a path was painted with.
    pub shadings: Vec<Affine>,
    /// The centre, in device points, of each radial shading pattern a path was painted with.
    pub radial_centers: Vec<Point>,
    /// The pictures painted, with their samples.
    pub pictures: Vec<PaintedPicture>,
    /// The soft masks drawn through, in order.
    pub masks: Vec<SeenMask>,
    /// The opacities below 1 of the transparency groups, in order.
    pub opacities: Vec<f32>,
    /// The boxes of the clips pushed, in device points, in order.
    pub clips: Vec<Rect>,
    pub open_clips: i32,
    pub pages: usize,
    pub size: (f64, f64),
    /// The text a reader takes out of the page: what each glyph stands for, and for a span that says what it stands for (`/ActualText`), that.
    pub taken: String,
    /// The marked content that is open, and whether each says what it stands for.
    spans: Vec<bool>,
    /// The mark each of them is, the outermost first.
    marks: Vec<Mark>,
    /// The most marks of the structure tree that were open at one time.
    pub marks_at_once: usize,
}

impl PaintedPicture {
    /// The grey sample (of a grey picture) nearest the device point `at`.
    pub fn at(&self, at: Point) -> u8 {
        assert!(self.grey, "a grey picture");
        self.sample(&self.samples, at)
    }

    /// The sample of `plane` (one a pixel) nearest the device point `at`.
    pub fn sample(&self, plane: &[u8], at: Point) -> u8 {
        let index = |p: f64, from: f64, long: f64, n: u32| (((p - from) / long * f64::from(n)).floor().max(0.0) as u32).min(n - 1) as usize;
        let x = index(at.x, self.bbox.x0, self.bbox.width(), self.width);
        let y = index(at.y, self.bbox.y0, self.bbox.height(), self.height);
        plane[y * self.width as usize + x]
    }

    pub fn pixels(&self) -> u64 {
        u64::from(self.width) * u64::from(self.height)
    }
}

impl Seen {
    /// The paths painted with this colour.
    pub fn with_colour(&self, rgb: [u8; 3]) -> Vec<&PaintedPath> {
        self.paths.iter().filter(|p| p.rgba.is_some_and(|c| c[..3] == rgb && c[3] > 0)).collect()
    }

    /// The pictures inside the soft masks, however deeply they are nested.
    pub fn mask_pictures(&self) -> Vec<&PaintedPicture> {
        let mut out = Vec::new();
        for mask in &self.masks {
            out.extend(mask.inside.pictures.iter());
            out.extend(mask.inside.mask_pictures());
        }
        out
    }

    /// Every picture of the file's page: those painted and those of its masks.
    pub fn every_picture(&self) -> Vec<&PaintedPicture> {
        self.pictures.iter().chain(self.mask_pictures()).collect()
    }

    /// How many stretches of marked content the page began and did not end.
    pub fn marks_left_open(&self) -> usize {
        self.marks.len()
    }

    /// The mark that what is painted now is in.
    fn mark(&self) -> Mark {
        self.marks.iter().copied().rfind(|mark| *mark != Mark::None).unwrap_or(Mark::None)
    }

    fn note_mask(&mut self, mask: Option<SoftMask<'_>>) {
        let Some(mask) = mask else { return };
        let name = format!("{mask:?}");
        if self.masks.iter().any(|m| m.name == name) {
            return;
        }
        let mut inside = Seen::default();
        mask.interpret(&mut inside);
        self.masks.push(SeenMask { name, inside: Box::new(inside) });
    }

    /// The characters of every glyph by the font's own map (`/ToUnicode`), in order: what a reader that knows no `/ActualText` finds.
    pub fn text(&self) -> String {
        self.glyphs.iter().map(|g| g.text.as_str()).collect()
    }
}

impl<'a> Device<'a> for Seen {
    fn set_soft_mask(&mut self, mask: Option<SoftMask<'a>>) {
        self.note_mask(mask);
    }
    fn set_blend_mode(&mut self, _: BlendMode) {}
    fn draw_path(&mut self, path: &BezPath, transform: Affine, paint: &Paint<'_>, mode: &PathDrawMode) {
        let rgba = match paint {
            Paint::Color(c) => Some(c.to_rgba().to_rgba8()),
            Paint::Pattern(pattern) => {
                if let craft_pdf::interpret::pattern::Pattern::Shading(shading) = pattern.as_ref() {
                    self.shadings.push(shading.matrix);
                    if let craft_pdf::interpret::shading::ShadingType::RadialAxial { coords, axial: false, .. } =
                        shading.shading.shading_type.as_ref()
                    {
                        self.radial_centers.push(shading.matrix * Point::new(f64::from(coords[0]), f64::from(coords[1])));
                    }
                }
                None
            }
        };
        let bbox = (transform * path.clone()).bounding_box();
        let mark = self.mark();
        match mode {
            PathDrawMode::Fill(rule) => self.paths.push(PaintedPath {
                bbox,
                rgba,
                stroked: false,
                width: 0.0,
                dashes: Vec::new(),
                even_odd: format!("{rule:?}").contains("EvenOdd"),
                mark,
            }),
            PathDrawMode::Stroke(props) => self.paths.push(PaintedPath {
                bbox,
                rgba,
                stroked: true,
                width: props.line_width,
                dashes: props.dash_array.to_vec(),
                even_odd: false,
                mark,
            }),
        }
    }
    fn push_clip_path(&mut self, clip: &ClipPath) {
        self.open_clips += 1;
        self.clips.push(clip.path.bounding_box());
    }
    fn push_transparency_group(&mut self, opacity: f32, mask: Option<SoftMask<'a>>, _: BlendMode) {
        if opacity < 1.0 {
            self.opacities.push(opacity);
        }
        self.note_mask(mask);
    }
    fn draw_glyph(&mut self, glyph: &Glyph<'_>, transform: Affine, glyph_transform: Affine, paint: &Paint<'_>, mode: &GlyphDrawMode) {
        let Glyph::Outline(outline) = glyph else {
            return;
        };
        let rgba = match paint {
            Paint::Color(c) => c.to_rgba().to_rgba8(),
            Paint::Pattern(_) => [0, 0, 0, 0],
        };
        let text = match glyph.as_unicode() {
            Some(craft_pdf::interpret::hayro_cmap::BfString::Char(c)) => c.to_string(),
            Some(craft_pdf::interpret::hayro_cmap::BfString::String(s)) => s,
            None => String::new(),
        };
        match mode {
            GlyphDrawMode::Fill => {
                if !self.spans.contains(&true) {
                    self.taken.push_str(&text);
                }
            }
            GlyphDrawMode::Stroke(props) => {
                // The width is in user space, which the current matrix takes to the device.
                let width = f64::from(props.line_width) * transform.determinant().abs().sqrt();
                self.glyph_strokes.push(StrokedGlyph { text, width, rgba, join: format!("{:?}", props.line_join) });
                return;
            }
            _ => return,
        }
        let m = transform * glyph_transform;
        let c = m.as_coeffs();
        let mark = self.mark();
        self.glyphs.push(PaintedGlyph {
            text,
            gid: outline.glyph_id().to_u32(),
            origin: m * Point::new(0.0, 0.0),
            scale: (c[0].hypot(c[1]), c[2].hypot(c[3])),
            rgba,
            embedded: outline.font_data().is_some(),
            drawn: !outline.outline().elements().is_empty(),
            ink: (m * outline.outline()).bounding_box(),
            matrix: c,
            mark,
        });
    }
    fn draw_image(&mut self, image: Image<'a, '_>, transform: Affine) {
        self.images.push(transform);
        let Image::Raster(raster) = image else { return };
        raster.with_rgba(
            |data, alpha| {
                let (width, height) = (data.width(), data.height());
                let (samples, grey) = match data {
                    ImageData::Luma(l) => (l.data, true),
                    ImageData::Rgb(c) => (c.data, false),
                };
                let bbox = transform.transform_rect_bbox(Rect::new(0.0, 0.0, f64::from(width), f64::from(height)));
                self.pictures.push(PaintedPicture { bbox, width, height, samples, grey, alpha: alpha.map(|a| a.data) });
            },
            None,
        );
    }
    fn pop_clip_path(&mut self) {
        self.open_clips -= 1;
    }
    fn pop_transparency_group(&mut self) {}
    fn begin_marked_content(&mut self, tag: &[u8], number: Option<i32>) {
        self.spans.push(false);
        self.marks.push(match number {
            Some(number) => Mark::Element(number),
            None if tag == b"Artifact" => Mark::Artifact,
            None => Mark::None,
        });
        self.marks_at_once = self.marks_at_once.max(self.marks.iter().filter(|mark| **mark != Mark::None).count());
    }
    fn actual_text(&mut self, text: &[u8]) {
        // Inside a span that has said what it stands for, nothing more is taken.
        if !self.spans.contains(&true) {
            self.taken.push_str(&text_string(text));
        }
        if let Some(open) = self.spans.last_mut() {
            *open = true;
        }
    }
    fn end_marked_content(&mut self) {
        self.spans.pop();
        self.marks.pop();
    }
}

/// A PDF text string (ISO 32000-1 7.9.2.2): UTF-16 after its byte order mark, else a byte a character (the tests write ASCII so).
pub fn text_string(bytes: &[u8]) -> String {
    match bytes.strip_prefix(&[0xFE, 0xFF]) {
        Some(utf16) => {
            let units: Vec<u16> = utf16.as_chunks::<2>().0.iter().map(|pair| u16::from_be_bytes(*pair)).collect();
            String::from_utf16(&units).expect("UTF-16")
        }
        None => bytes.iter().copied().map(char::from).collect(),
    }
}

/// Reads page 1 of `bytes`.
pub fn read(bytes: &[u8]) -> Seen {
    read_page(bytes, 0)
}

/// Reads page `n` (from 0) of `bytes`.
pub fn read_page(bytes: &[u8], n: usize) -> Seen {
    let pdf = craft_pdf::open(Arc::new(bytes.to_vec()), None).expect("the PDF opens");
    let pages = pdf.pages();
    let page = &pages[n];
    let (w, h) = page.render_dimensions();
    let cache = InterpreterCache::new();
    let mut context = Context::new(
        page.initial_transform(true).to_kurbo(),
        Rect::new(0.0, 0.0, f64::from(w), f64::from(h)),
        &cache,
        page.xref(),
        InterpreterSettings::default(),
    );
    let mut seen = Seen { pages: pages.len(), size: (f64::from(w), f64::from(h)), ..Seen::default() };
    craft_pdf::interpret::interpret_page(page, &mut context, &mut seen);
    seen
}
