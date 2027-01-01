//! The sheets of a report painted onto their pages: the letters and rules, the pictures, and then the links over them.
//!
//! One surface belongs to one page, so the letters and a picture share one `PdfTarget`; what a page draws is counted as a print's sheet is, and marked for a screen reader as it
//! is drawn: a text is one marked sequence, a picture one, and what a reader passes over is an artifact.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use craft_pdf::write::{Writer, backend as krilla};
use diacraft_render::export::ExportError;
use diacraft_render::print::draw_sheet;
use diacraft_render::{Paint, SkipKind, Skipped, Target as _, TextRun, TextSource, merge_skipped};
use diacraft_report::{Anchor, Outline, Report};
use diacraft_text::{GlyphRun, Laid, Note, Rgba};
use krilla::geom::Size;
use krilla::page::{Page, PageSettings};
use krilla::tagging::{Artifact, ArtifactType, ContentTag, TagTree};
use krilla::text::Font;
use kurbo::{Affine, BezPath, Cap, Join, Point, Rect, Shape as _, Stroke, Vec2};

use super::lay::Place;
use super::links::{self, BYTES_PER_LINK};
use super::shape_links::MOST_IN_LINK_WORDS;
use super::sheet::{Item, LinkTo, Part, Sheet, Tag};
use super::tags::Tags;
use super::write::Pictures;
use crate::publish::Links;
use crate::target::labels::LinkBox;
use crate::target::{PdfTarget, Pictures as Embedded};
use crate::{POINTS_PER_INCH, TextMode};

/// What is kept from sheet to sheet.
pub(super) struct Painter<'a, 'p> {
    pictures: &'a mut Pictures<'p>,
    /// The pictures of the file, each made once however many sheets draw it.
    embedded: Embedded,
    /// The faces of the file, each read once.
    fonts: HashMap<u64, Option<Font>>,
    tags: Tags<'a>,
    places: &'a BTreeMap<Anchor, Place>,
    /// What a screen reader says of a link to a heading.
    headings: HashMap<Anchor, String>,
    /// The shapes whose boxes the walk of a picture keeps, and those of them whose words alone are linked.
    charged: Links,
    words_alone: BTreeSet<(u32, u32)>,
    /// The boxes of the linked shapes of the sheet's pictures, each with its figure's element, until the page takes them.
    boxes: Vec<(usize, Vec<LinkBox>)>,
    /// The links of shapes left out so far.
    links_dropped: usize,
    /// What the pictures and the letters left out or drew by a stand-in.
    skipped: Vec<Skipped>,
    /// The bytes drawn so far, and the most there may be.
    spent: u64,
    limit: u64,
}

/// A link of a sheet, and the element of the tag tree it belongs to.
struct Followed<'s> {
    element: usize,
    rects: &'s [Rect],
    to: &'s LinkTo,
}

impl<'a, 'p> Painter<'a, 'p> {
    /// The painter of `report`, whose headings stand where `places` says. `limit` is the most bytes its sheets may draw.
    pub(super) fn new(report: &'a Report, pictures: &'a mut Pictures<'p>, places: &'a BTreeMap<Anchor, Place>, limit: u64) -> Painter<'a, 'p> {
        let headings: HashMap<Anchor, String> = Outline::of(report)
            .entries()
            .iter()
            .map(|entry| (entry.anchor.clone(), format!("{} {}", entry.number, entry.text).chars().take(MOST_IN_LINK_WORDS).collect()))
            .collect();
        let (charged, words_alone) = (pictures.links.charged(), pictures.links.of_words_alone());
        Painter {
            pictures,
            embedded: Embedded::default(),
            fonts: HashMap::new(),
            tags: Tags::new(report),
            places,
            headings,
            charged,
            words_alone,
            boxes: Vec::new(),
            links_dropped: 0,
            skipped: Vec::new(),
            spent: 0,
            limit,
        }
    }

    /// Writes `sheet`, the sheet of that number of `of`, as a page of the file.
    #[expect(clippy::cast_possible_truncation, reason = "a report sheet is A4 or Letter, at most 842 points along a side")]
    pub(super) fn sheet(&mut self, writer: &mut Writer, sheet: &Sheet, of: usize) -> Result<(), ExportError> {
        let (width, height) = (sheet.width * POINTS_PER_INCH, sheet.height * POINTS_PER_INCH);
        let size = Size::from_wh(width as f32, height as f32)
            .ok_or_else(|| ExportError::TooLarge(format!("a sheet of {} by {} inches", sheet.width, sheet.height)))?;
        let mut page = writer.document_mut().start_page_with(PageSettings::new(size));
        let left = self.limit.saturating_sub(self.spent);
        let mut embedded = std::mem::take(&mut self.embedded);
        // The paper of a sheet is in inches, y up: the top of the sheet is at its height.
        let to_px = Affine::new([POINTS_PER_INCH, 0.0, 0.0, -POINTS_PER_INCH, 0.0, height]);
        let paper = Rect::new(0.0, 0.0, sheet.width, sheet.height);
        let (charged, words_alone) = (std::mem::take(&mut self.charged), std::mem::take(&mut self.words_alone));
        let (painted, written, finished) = {
            let mut target = PdfTarget::new(page.surface(), to_px, (width, height), TextMode::AsText, &mut embedded)
                .with_print_limits(paper, left)
                .with_links(&charged, None)
                .with_words_alone(&words_alone);
            target.swap_fonts(&mut self.fonts);
            let painted = self.items(&mut target, sheet);
            target.swap_fonts(&mut self.fonts);
            (painted, target.written(), target.finish())
        };
        (self.charged, self.words_alone) = (charged, words_alone);
        self.embedded = embedded;
        self.spent = self.spent.saturating_add(written);
        let followed = painted?;
        match finished {
            Ok(()) => {}
            Err(ExportError::TooLarge(_)) => return Err(self.too_large(sheet.number, of)),
            Err(other) => return Err(other),
        }
        self.follow(&mut page, &followed);
        self.follow_shapes(&mut page);
        if self.spent > self.limit {
            return Err(self.too_large(sheet.number, of));
        }
        page.finish();
        Ok(())
    }

    /// The tag tree in the language `lang`, what was left out and the number of links of shapes left out.
    pub(super) fn finish(self, lang: Option<String>) -> (TagTree, Vec<Skipped>, usize) {
        (self.tags.tree(lang), self.skipped, self.links_dropped)
    }

    /// Draws every item of `sheet`, and gives back its links.
    fn items<'s>(&mut self, target: &mut PdfTarget<'_>, sheet: &'s Sheet) -> Result<Vec<Followed<'s>>, ExportError> {
        let mut followed = Vec::new();
        // The element of the words above, which a link over them belongs to.
        let mut over = 0;
        for item in &sheet.items {
            match item {
                Item::Text { laid, source, at, tag } => over = self.words(target, (laid, source), sheet.height, *at, *tag).unwrap_or(over),
                Item::Fill { rect, color } => artifact(target, |target| {
                    target.fill(&flipped(*rect, sheet.height), &Paint::Solid(*color), false);
                }),
                Item::Stroke { rect, color, width } => artifact(target, |target| {
                    target.stroke(&flipped(*rect, sheet.height), &Stroke::new(*width), &Paint::Solid(*color));
                }),
                Item::Picture { slot, rect, tag } => over = self.figure(target, *slot, *rect, *tag)?,
                Item::Link { rects, to } => followed.push(Followed { element: over, rects, to }),
                Item::Destination { .. } => {}
            }
        }
        Ok(followed)
    }

    /// Draws a text of the sheet. Gives the element it went into, or `None` for what a reader passes over.
    fn words(&mut self, target: &mut PdfTarget<'_>, (laid, source): (&Laid, &str), height: f64, at: Point, tag: Tag) -> Option<usize> {
        self.note_missing(laid);
        if tag.part == Part::Decoration {
            let mut outlines = 0;
            artifact(target, |target| outlines = text(target, laid, source, at, height));
            self.note(SkipKind::TextAsOutlines, outlines, "letters of the report written as outlines");
            return None;
        }
        let leaf = target.surface().start_tagged(ContentTag::Other);
        let outlines = text(target, laid, source, at, height);
        target.surface().end_tagged();
        self.note(SkipKind::TextAsOutlines, outlines, "letters of the report written as outlines");
        Some(self.tags.content(tag, source, leaf))
    }

    /// Draws the picture of `slot` into `rect`, the proportions of the drawing kept and the drawing centred. Gives the element of the figure.
    fn figure(&mut self, target: &mut PdfTarget<'_>, slot: u32, rect: Rect, tag: Tag) -> Result<usize, ExportError> {
        let drawings = self.pictures.sheets;
        let drawing = usize::try_from(slot).ok().and_then(|slot| drawings.get(slot)).ok_or_else(|| super::write::missing(slot, drawings.len()))?;
        let leaf = target.surface().start_tagged(ContentTag::Other);
        let element = self.tags.content(tag, "", leaf);
        let scale = (rect.width() / drawing.width).min(rect.height() / drawing.height);
        let drawn = if scale.is_finite() && scale > 0.0 {
            let shown = Vec2::new(drawing.width, drawing.height) * scale;
            let origin = rect.center() - shown * 0.5;
            let to_px = Affine::scale(POINTS_PER_INCH) * Affine::translate(origin.to_vec2()) * Affine::scale(scale) * drawing.to_sheet;
            let (renderer, doc) = (&mut *self.pictures.renderer, self.pictures.doc);
            target.with_frame(to_px, drawing.clip_rect_in_page(), |target| draw_sheet(renderer, doc, drawing, target))
        } else {
            Ok(Vec::new())
        };
        let boxes = target.take_link_boxes();
        target.surface().end_tagged();
        let skipped = drawn?;
        if !boxes.is_empty() {
            self.boxes.push((element, boxes));
        }
        if skipped.iter().any(|skip| skip.kind == SkipKind::Cancelled) {
            return Err(ExportError::Encode("the report was stopped".to_owned()));
        }
        merge_skipped(&mut self.skipped, skipped);
        Ok(element)
    }

    /// Adds the links of a sheet to its page, and each to the tag tree.
    fn follow(&mut self, page: &mut Page<'_>, followed: &[Followed<'_>]) {
        for link in followed {
            let words = match link.to {
                LinkTo::Address(address) => address.chars().take(MOST_IN_LINK_WORDS).collect(),
                LinkTo::Anchor(anchor) => self.headings.get(anchor).cloned().unwrap_or_else(|| anchor.as_str().to_owned()),
            };
            if let Some(leaf) = links::add(page, link.rects, link.to, self.places, &words) {
                self.tags.link(link.element, leaf);
                let address = match link.to {
                    LinkTo::Address(address) => address.len() as u64,
                    LinkTo::Anchor(_) => 0,
                };
                self.spent = self.spent.saturating_add(BYTES_PER_LINK.saturating_add(address));
            }
        }
    }

    /// Adds the links over the shapes of the sheet's pictures to its page, each in its figure's element.
    fn follow_shapes(&mut self, page: &mut Page<'_>) {
        let table = self.pictures.links;
        for (figure, boxes) in std::mem::take(&mut self.boxes) {
            let (placed, dropped) = table.placed(boxes, self.places, &self.headings);
            self.links_dropped = self.links_dropped.saturating_add(dropped);
            for link in placed {
                if let Some(leaf) = links::add(page, &[link.rect], &link.to, self.places, &link.words) {
                    self.tags.link(figure, leaf);
                }
            }
        }
    }

    /// Counts the letters of `laid` that no face draws.
    fn note_missing(&mut self, laid: &Laid) {
        let missing = laid.notes.iter().map(|note| match note {
            Note::MissingGlyphs { clusters } => *clusters,
            _ => 0,
        });
        self.note(SkipKind::MissingGlyphs, missing.fold(0, usize::saturating_add), "letters of the report that no face draws");
    }

    fn note(&mut self, kind: SkipKind, count: usize, words: &str) {
        if count > 0 {
            merge_skipped(&mut self.skipped, vec![Skipped { kind, count, first: words.to_owned() }]);
        }
    }

    fn too_large(&self, sheet: usize, of: usize) -> ExportError {
        ExportError::TooLarge(format!(
            "the report passed the {} it may hold, at sheet {sheet} of {of}; leave out some of its pages or elements",
            crate::print::size_in_words(self.limit)
        ))
    }
}

/// Draws what `draw` draws as an artifact, which a screen reader passes over.
fn artifact(target: &mut PdfTarget<'_>, draw: impl FnOnce(&mut PdfTarget<'_>)) {
    let _ = target.surface().start_tagged(ContentTag::Artifact(Artifact::with_kind(ArtifactType::Other)));
    draw(target);
    target.surface().end_tagged();
}

/// A rectangle of the sheet (from its top left, y down) as a path on the paper (y up).
fn flipped(rect: Rect, height: f64) -> BezPath {
    Rect::new(rect.x0, height - rect.y1, rect.x1, height - rect.y0).to_path(0.1)
}

/// Draws the lines of `laid`, whose frame has its origin `at` on the sheet, with their underlines. Gives the number of runs, or parts of runs, that are outlines.
fn text(target: &mut PdfTarget<'_>, laid: &Laid, source: &str, at: Point, height: f64) -> usize {
    let byte_at: Vec<usize> = source.char_indices().map(|(byte, _)| byte).chain([source.len()]).collect();
    let source = TextSource { text: source, byte_at: &byte_at };
    let to_paper = Affine::translate((at.x, height - at.y));
    let mut outlines = 0usize;
    for line in &laid.lines {
        for (n, run) in line.runs.iter().chain(line.bullet.iter()).enumerate() {
            if run.opacity > 0.0 {
                // A bullet's glyphs stand for no characters of the text.
                outlines = outlines.saturating_add(letters(target, run, (n < line.runs.len()).then_some(source), to_paper));
            }
        }
        for line_through in line.decorations.iter().filter(|decoration| decoration.opacity > 0.0) {
            let path = to_paper * line_through.rect().to_path(0.1);
            target.fill(&path, &Paint::Solid(faded(line_through.color, line_through.opacity)), false);
        }
    }
    outlines
}

/// Draws `run` as text where the file can hold it as text, and as outlines elsewhere. Gives the number of stretches that are outlines.
fn letters(target: &mut PdfTarget<'_>, run: &GlyphRun, source: Option<TextSource<'_>>, to_paper: Affine) -> usize {
    let all = run.glyphs.len();
    let Some(text) = source.and_then(|source| offered(run, source, to_paper)) else {
        return outlined(target, run, 0..all, to_paper);
    };
    let (mut painted, mut outlines) = (0, 0usize);
    for stretch in target.text_stretches(&text) {
        if stretch.start < painted || stretch.end > all || stretch.is_empty() {
            continue;
        }
        outlines = outlines.saturating_add(outlined(target, run, painted..stretch.start, to_paper));
        painted = stretch.start;
        if target.text_run(&text.part(stretch.clone())) {
            painted = stretch.end;
        }
    }
    outlines.saturating_add(outlined(target, run, painted..all, to_paper))
}

/// `run` as letters that a target may write; `None` for one that no target writes, such as one that lies on its side.
fn offered<'r>(run: &'r GlyphRun, source: TextSource<'r>, to_paper: Affine) -> Option<TextRun<'r>> {
    let plain = !run.turned
        && run.embolden.is_finite()
        && run.embolden >= 0.0
        && run.slant.is_finite()
        && run.x_scale.is_finite()
        && run.x_scale > 0.0
        && run.size.is_finite()
        && run.size > 0.0;
    (plain && !run.face.is_null() && !run.glyphs.is_empty()).then(|| TextRun {
        face: &run.face,
        size: run.size,
        x_scale: run.x_scale,
        embolden: run.embolden,
        slant: run.slant,
        color: faded(run.color, run.opacity),
        by_hand: run.by_hand,
        glyphs: &run.glyphs,
        source,
        to_paper,
    })
}

/// Fills the outlines of the glyphs of `range`. Gives 1 when there were any, else 0.
fn outlined(target: &mut PdfTarget<'_>, run: &GlyphRun, range: std::ops::Range<usize>, to_paper: Affine) -> usize {
    let Some(placed) = run.glyphs.get(range).filter(|placed| !placed.is_empty()) else { return 0 };
    let scale = run.size / run.face.units_per_em().max(1.0);
    let shear = Affine::new([1.0, 0.0, run.slant, 1.0, 0.0, 0.0]);
    let mut outlines = BezPath::new();
    for glyph in placed {
        let Some(outline) = run.face.outline(glyph.gid) else { continue };
        let place = Affine::translate((glyph.x, glyph.y)) * shear * Affine::scale_non_uniform(scale * run.x_scale, scale);
        outlines.extend((place * outline).elements().iter().copied());
    }
    if outlines.elements().is_empty() {
        return 0;
    }
    let paper = to_paper * outlines;
    let paint = Paint::Solid(faded(run.color, run.opacity));
    target.fill(&paper, &paint, false);
    if run.embolden > 0.0 {
        target.stroke(&paper, &Stroke::new(run.embolden).with_join(Join::Round).with_caps(Cap::Round), &paint);
    }
    1
}

/// `color` with the opacity of its run.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a byte times an opacity clamped to 0 to 1 is 0 to 255 after rounding")]
fn faded(color: Rgba, opacity: f64) -> Rgba {
    Rgba { a: (f64::from(color.a) * opacity.clamp(0.0, 1.0)).round() as u8, ..color }
}
