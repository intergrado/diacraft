//! A shape's text: the runs read from its cells, laid out by `diacraft_text`, and drawn as glyph outlines.
//!
//! **Where the text sits**: the layout works in the text block's own frame, paper inches
//! with the origin at the block's lower left, and `block_to_paper` takes it to the page. A shape's flip is in both its transform and the
//! block's, so it cancels and text is never mirrored; nothing here flips a glyph. A group's flip reaches a member's text through
//! the shape's transform only, so the walk carries the groups' flips down ([`Flips`]) and the block's transform cancels them too (in `docs/commands/text.md`).
//! **Cost.** The renderer keeps the glyph outlines it parsed and the layouts it made
//! across frames ([`Caches`]). A layout is kept beside its input ([`LayoutInput`]), so that only the same text uses it. The renderer counts each
//! frame's characters against a budget before it lays any out, and stops laying out when the frame's text time is spent.

pub(super) mod automatic;

mod block_format;
mod caches;
mod glyph_outlines;
mod group_words;
mod layout_input;
mod owned_source;
mod paint_run;
mod runs;
mod tab_rows;
mod text_fit;
mod text_measurer;
pub(super) mod words_cells;

pub use text_fit::TextFit;
pub use text_measurer::TextMeasurer;

use block_format::block_format;
pub(crate) use caches::Caches;
use layout_input::LayoutInput;
use owned_source::OwnedSource;
use runs::{Markers, body_of, record_places, take_piece};
use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::Arc;
use tab_rows::TabRows;

use diacraft_color::Rgba;
use diacraft_doc::block_pin::laid_local_pin;
use diacraft_doc::lang;
use diacraft_doc::{SheetRef, Text, TextPart};
use diacraft_fonts::FontDb;
use diacraft_geom::finite_or_zero;
use diacraft_text::{BlockFormat, CharFormat, Laid, Note, ParaFormat, Run, TabStop, lay_out};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Vec2};

use crate::cells::layers::LayerColour;
use crate::cells::read::Cx;
use crate::frames::frame::{Flips, Frame};
use crate::frames::limits::MAX_GLYPHS_PER_BLOCK;
use crate::frames::skips::SkipKind;
use crate::lettering::face::{face_name, row_cell, run_font};
use crate::lettering::shape_text::ShapeText;
use crate::painting::effects::three_d::{Homography, TextMove};
use crate::painting::target::{Paint, Refused, Target, TextSource};

/// The most characters of one block that are laid out (the layout takes more, up to 262,144; the largest real text in the census holds
/// 8,197). A block past it is cut and the frame says so.
pub(crate) const MAX_BLOCK_CHARS: usize = 16_384;

/// How far past its origin a glyph's ink may reach, in its em: for the box of a block, which only has to hold the ink.
const INK_PER_EM: f64 = 1.2;

/// The text of a shape, laid out and ready to paint.
#[derive(Clone)]
pub(crate) struct TextBlock {
    laid: Arc<Laid>,
    /// The block's frame to paper inches.
    to_paper: Affine,
    runs: Arc<Vec<Run>>,
    /// The block's size in its own frame, in paper inches.
    size: (f64, f64),
    /// Where a 3-D turn in perspective carries what `to_paper` puts on the page.
    post: Option<Arc<Homography>>,
    /// Whether the block is where its shape's frame puts it, so that a target may write its letters as text: not one that a 3-D turn moved or
    /// turned.
    plain: bool,
}

impl TextBlock {
    /// A box, in paper inches, that holds what the block paints: its background, its letters and bullets, and their lines. `None` for a block
    /// that paints nothing.
    pub(crate) fn bounds(&self) -> Option<Rect> {
        let mut held: Option<Rect> = self.laid.background.as_ref().map(|background| background.rect);
        let mut hold = |r: Rect| held = Some(held.map_or(r, |old| old.union(r)));
        for line in &self.laid.lines {
            for run in line.runs.iter().chain(line.bullet.iter()).filter(|run| run.opacity > 0.0) {
                let em = INK_PER_EM * run.size * run.x_scale.max(1.0);
                for g in run.glyphs.iter().take(MAX_GLYPHS_PER_BLOCK) {
                    hold(Rect::new(g.x, g.y, g.x, g.y).inflate(em, em));
                }
            }
            for d in line.decorations.iter().filter(|d| d.opacity > 0.0) {
                hold(d.rect());
            }
        }
        let on_page = |r: Rect| match &self.post {
            None => self.to_paper.transform_rect_bbox(r),
            Some(warp) => {
                let corners = [(r.x0, r.y0), (r.x1, r.y0), (r.x1, r.y1), (r.x0, r.y1)].map(|c| warp.apply(self.to_paper * Point::from(c)));
                corners.into_iter().map(|p| Rect::from_points(p, p)).reduce(|a, b| a.union(b)).unwrap_or(r)
            }
        };
        held.map(on_page).filter(|r| [r.x0, r.y0, r.x1, r.y1].iter().all(|c| c.is_finite()))
    }

    /// The middle of the block, on the page.
    pub(crate) fn middle(&self) -> Point {
        self.to_paper * Point::new(self.size.0 / 2.0, self.size.1 / 2.0)
    }

    /// The same block moved by `by`, as it is when a 3-D turn keeps it flat: letters that may still be text.
    pub(crate) fn shifted(&self, by: Vec2) -> TextBlock {
        TextBlock { to_paper: Affine::translate(by) * self.to_paper, ..self.clone() }
    }

    /// The same block carried by a 3-D turn: by the straight map `affine`, or in perspective by the homography `warp`. Its letters are outlines.
    pub(crate) fn carried(&self, affine: Affine, warp: Option<Homography>) -> TextBlock {
        match warp {
            Some(warp) => TextBlock { post: Some(Arc::new(warp)), plain: false, ..self.clone() },
            None => TextBlock { to_paper: affine * self.to_paper, plain: false, ..self.clone() },
        }
    }
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// Draws the text of the shape at `at`. `affine` takes the shape's frame to the page's drawing units, `groups` are the flips of the groups
    /// above the shape (not its own), and `scale` takes drawing units to paper inches. `turn` is how a 3-D turn of the shape places the text.
    pub(crate) fn draw_text(
        &mut self,
        at: &diacraft_doc::ShapeRef,
        (affine, groups, scale): (Affine, Flips, f64),
        layer: Option<&LayerColour>,
        turn: Option<&TextMove>,
        who: &dyn Fn() -> String,
    ) {
        if let Some(block) = self.text_block(at, affine, groups, scale, layer, who) {
            self.paint_text(&block, turn, who);
        }
    }

    /// Paints a shape's block as a 3-D turn places it, if it places it (`TextMove::of`).
    pub(crate) fn paint_text(&mut self, block: &TextBlock, turn: Option<&TextMove>, who: &dyn Fn() -> String) {
        let placed = match turn {
            Some(turn) => turn.of(block),
            None => Some(Cow::Borrowed(block)),
        };
        if let Some(placed) = placed {
            self.paint_block(&placed, who);
        }
    }

    /// The text block of the shape at `at`, with the arguments of [`Frame::draw_text`], laid out and with what the layout has to say noted.
    /// `None` when the shape shows no text, or the frame has no room left to lay it out.
    pub(crate) fn text_block(
        &mut self,
        at: &diacraft_doc::ShapeRef,
        affine: Affine,
        groups: Flips,
        scale: f64,
        layer: Option<&LayerColour>,
        who: &dyn Fn() -> String,
    ) -> Option<TextBlock> {
        let cx = self.cx;
        let text = text_of(cx, at)?;
        if text.parts.is_empty() {
            return None;
        }
        let sheet = crate::cells::read::sheet_of(at);
        // `HideText` 1 draws none of the text, and no background of its block. The cell is read
        // for the shape that is drawn, as every other cell is, so a master's formula that reads its group's cell has the answer of that shape's own instance. A
        // cell that is 0, or that no sheet holds, hides nothing.
        if cx.flag(&sheet, "HideText", false) {
            return None;
        }
        let (runs, chars, cut) = build_runs(cx, &sheet, &text, layer, &[], MAX_BLOCK_CHARS, None);
        if cut {
            cx.note(SkipKind::TextNote, || format!("{}: part of the text block exceeds the layout limit", who()));
        }
        if chars == 0 {
            return None;
        }
        // The block: its size is in drawing units, its text in paper inches.
        let (tw, th) = (cx.num(&sheet, "TxtWidth"), cx.num(&sheet, "TxtHeight"));
        let width = tw * scale;
        let height = th * scale;
        let block = BlockFormat { handwritten: self.writes_by_hand(at), ..block_format(cx, &sheet, height.is_finite().then_some(height)) };
        let runs = Arc::new(runs);
        let input = LayoutInput { runs: Arc::clone(&runs), block, width };
        let laid = match self.caches.layout(&input) {
            Some(known) => known,
            None => {
                if self.text_chars.saturating_add(chars) > self.limits.max_text_chars {
                    cx.note(SkipKind::TextCharBudget, who);
                    return None;
                }
                if self.limits.text_time.is_some_and(|limit| self.text_time > limit) {
                    cx.note(SkipKind::TextBudget, who);
                    return None;
                }
                self.text_chars += chars;
                let started = self.clock.now();
                let laid = Arc::new(lay_out(&input.runs, &input.block, width.is_finite().then_some(width), self.fonts));
                self.caches.laid_out = self.caches.laid_out.saturating_add(1);
                self.text_time += self.clock.since(started);
                self.caches.keep_layout(input, &laid);
                laid
            }
        };
        self.note_text(&laid, who);
        let size = if width.is_finite() && height.is_finite() { (width.max(0.0), height.max(0.0)) } else { (0.0, 0.0) };
        Some(TextBlock { laid, to_paper: block_to_paper(cx, &sheet, affine, groups, scale), runs, size, post: None, plain: true })
    }

    /// Paints a shape's block. A target that writes letters as text is given the characters the glyphs stand for, unless a 3-D turn moved the
    /// block.
    pub(crate) fn paint_block(&mut self, block: &TextBlock, who: &dyn Fn() -> String) {
        let owned = self.canvas.wants_text().then(|| OwnedSource::of(&block.runs));
        if let Some(owned) = &owned {
            self.canvas.begin_words(owned.borrow().text);
        }
        let source = owned.as_ref().filter(|_| block.plain).map(OwnedSource::borrow);
        self.paint_laid_through(&block.laid, (block.to_paper, block.post.as_deref()), source, who);
        if owned.is_some() {
            self.canvas.end_words();
        }
    }

    /// Paints a shape's block as outlines, as a reflection copies it.
    pub(crate) fn paint_block_outlined(&mut self, block: &TextBlock, who: &dyn Fn() -> String) {
        self.paint_laid_through(&block.laid, (block.to_paper, block.post.as_deref()), None, who);
    }

    /// The text of the shape at `at` laid out for the window's editor (`shape_text.rs`), with the arguments of [`Frame::draw_text`]: the layout a frame draws, made though
    /// `HideText` hides it, as one empty line when the shape shows no character, and across the block when `TextDirection` is 1. `None` for a block whose size or place is not
    /// a number or the formatted layout cannot cover the complete text. The editor's one block is not held to a frame's budgets of text.
    pub(crate) fn edited_text(
        &mut self,
        at: &diacraft_doc::ShapeRef,
        affine: Affine,
        groups: Flips,
        scale: f64,
        layer: Option<&LayerColour>,
    ) -> Option<ShapeText> {
        let cx = self.cx;
        let sheet = crate::cells::read::sheet_of(at);
        let text = text_of(cx, at);
        let mut chars = Vec::new();
        let (mut runs, total, cut) = match &text {
            Some(text) => build_runs(cx, &sheet, text, layer, &[], MAX_BLOCK_CHARS, Some(&mut chars)),
            None => {
                chars.push(0);
                (Vec::new(), 0, false)
            }
        };
        if cut {
            return None;
        }
        if total == 0 {
            // The complete block fit above, including its markers. Use the format the first character typed would have.
            let (mut cp, mut pp, mut tp) = (0, 0, 0);
            for part in text.iter().flat_map(|text| text.parts.iter()) {
                match part {
                    TextPart::Cp(ix) => cp = *ix,
                    TextPart::Pp(ix) => pp = *ix,
                    TextPart::Tp(ix) => tp = *ix,
                    _ => break,
                }
            }
            let para = para_format(cx, &sheet, pp, TabRows::default().stops(cx, &sheet, tp));
            runs = vec![Run::new(String::new(), Arc::new(char_format(cx, &sheet, cp, layer, &lang::LineLetters::default())), Arc::new(para))];
        }
        let (width, height) = (cx.num(&sheet, "TxtWidth") * scale, cx.num(&sheet, "TxtHeight") * scale);
        if !(width.is_finite() && height.is_finite()) {
            return None;
        }
        let block = BlockFormat { text_direction: 0, handwritten: self.writes_by_hand(at), ..block_format(cx, &sheet, Some(height)) };
        let to_paper = block_to_paper(cx, &sheet, affine, groups, scale);
        if !to_paper.as_coeffs().iter().all(|c| c.is_finite()) {
            return None;
        }
        let laid = Arc::new(lay_out(&runs, &block, Some(width), self.fonts));
        self.caches.laid_out = self.caches.laid_out.saturating_add(1);
        Some(ShapeText { shape: at.clone(), laid, size: (width.max(0.0), height.max(0.0)), to_paper, chars, runs: Arc::new(runs) })
    }

    /// Lays out the runs of a label the renderer makes itself (`placeholder.rs`), **within budgets of its own** (`Limits::max_label_chars`, `Limits::label_time`: a
    /// flood of placeholders must not spend the characters and the time the file's own text has) and through the cache the file's text uses: a label at one size is
    /// laid out once however many frames hold it. `None` when the labels have no characters or time left, and the label is left off; nothing is noted, since the
    /// label is no text of the file's. (A flood of labels at sizes of their own can still fill the shared cache before the file's text is laid out: the texts there is no room for are laid
    /// out again in each frame, within the file's own budget.)
    pub(crate) fn lay_out_label(&mut self, runs: &Arc<Vec<Run>>, block: &BlockFormat, width: f64, chars: usize) -> Option<Arc<Laid>> {
        let input = LayoutInput { runs: Arc::clone(runs), block: block.clone(), width };
        if let Some(known) = self.caches.layout(&input) {
            return Some(known);
        }
        if self.label_chars.saturating_add(chars) > self.limits.max_label_chars || self.limits.label_time.is_some_and(|limit| self.label_time > limit)
        {
            return None;
        }
        self.label_chars += chars;
        let started = self.clock.now();
        let laid = Arc::new(lay_out(runs, block, Some(width).filter(|w| w.is_finite()), self.fonts));
        self.caches.laid_out = self.caches.laid_out.saturating_add(1);
        self.label_time += self.clock.since(started);
        self.caches.keep_layout(input, &laid);
        Some(laid)
    }

    pub(crate) fn note_text(&self, laid: &Laid, who: &dyn Fn() -> String) {
        for note in &laid.notes {
            match note {
                Note::MissingGlyphs { clusters } => {
                    self.cx.note_n(SkipKind::MissingGlyphs, *clusters, || format!("{}: letters no face draws", who()))
                }
                // A face the file names that the machine lacks: the faces are named in the list the window shows (`SkipKind::FaceStandIn`).
                Note::StandIn { requested, used } => self.cx.note_face(requested, used),
                Note::StandInsOmitted { .. } => self.cx.note_faces_unnamed(),
                other => self.cx.note(SkipKind::TextNote, || format!("{}: {other:?}", who())),
            }
        }
    }

    /// Paints a laid-out block through `to_paper`, which takes the block's frame to paper inches. With a `source` the runs are first offered
    /// to the target as text ([`Target::text_stretches`]); what it cannot write is drawn as outlines.
    pub(crate) fn paint_laid(&mut self, laid: &Laid, to_paper: Affine, source: Option<TextSource<'_>>, who: &dyn Fn() -> String) {
        self.paint_laid_through(laid, (to_paper, None), source, who);
    }

    /// [`Frame::paint_laid`] with what a 3-D turn in perspective does to the page after `to_paper`: each outline is carried by `post`. A block
    /// so carried is painted as outlines (a `source` is for blocks that are not).
    fn paint_laid_through(
        &mut self,
        laid: &Laid,
        (to_paper, post): (Affine, Option<&Homography>),
        source: Option<TextSource<'_>>,
        who: &dyn Fn() -> String,
    ) {
        let source = source.filter(|_| post.is_none());
        // Where an outline of the block lands: on the page, and carried. `None` for one that cannot be carried.
        let on_page = |path: BezPath| match post {
            None => Some(path),
            Some(warp) => warp.warp(&path),
        };
        if let Some(bg) = &laid.background {
            let rect: Rect = bg.rect;
            if let Some(path) = on_page(to_paper * rect.to_path(0.1)) {
                self.fill_checked(&path, Rgba { a: alpha_of(bg.color.a, bg.opacity), ..bg.color }, who);
            }
        }
        let mut glyphs = 0usize;
        for line in &laid.lines {
            for (n, run) in line.runs.iter().chain(line.bullet.iter()).enumerate() {
                if run.opacity <= 0.0 {
                    continue;
                }
                // A bullet's glyphs stand for no characters of the text: only the runs are offered.
                let source = source.filter(|_| n < line.runs.len());
                if !self.paint_run(run, source, (to_paper, post), &mut glyphs, who) {
                    return;
                }
            }
            for d in &line.decorations {
                if d.opacity <= 0.0 {
                    continue;
                }
                if let Some(path) = on_page(to_paper * d.rect().to_path(0.1)) {
                    self.fill_checked(&path, Rgba { a: alpha_of(d.color.a, d.opacity), ..d.color }, who);
                }
            }
        }
    }

    /// Fills `path` if it is a drawable one that reaches the view; true when it was filled.
    fn fill_checked(&mut self, path: &BezPath, color: Rgba, who: &dyn Fn() -> String) -> bool {
        match self.canvas.check(path, 0.0) {
            Ok(true) => {
                self.canvas.fill(path, &Paint::Solid(color), false);
                true
            }
            Ok(false) => false,
            Err(Refused::OutOfRange) => {
                self.cx.note(SkipKind::OutOfRange, || format!("{}: text", who()));
                false
            }
        }
    }
}

/// The text a shape shows: its own `Text`, or when it has none its master shape's, **each field of it showing the shape's own `Field` row**
/// (the characters stored in the master's `fld` are the master's displayed form; `diacraft_calc::inherited_parts`, the one reader
/// the engine's readers share). An own `Text` with nothing in it is the shape's text and shows nothing: the master's plays no part.
pub(super) fn text_of(cx: &Cx<'_, '_>, at: &diacraft_doc::ShapeRef) -> Option<Arc<Text>> {
    let shape = cx.res.shape(at)?;
    if let Some(own) = &shape.text {
        return Some(Arc::clone(own));
    }
    let master = match cx.res.master_step(at) {
        Ok(Some(step)) => cx.res.shape(&step.shape).and_then(|m| m.text.clone()),
        _ => None,
    }?;
    // Each field shows the shape's own answer for its `Value`: a cell that follows a call that answers for the shape is worked out for it, as for any other reader. A block's text is at most four bytes to the character.
    Some(diacraft_calc::inherited_text_with(&cx.res, at, &master, MAX_BLOCK_CHARS * 4, &mut |sheet, addr| cx.worked_value(sheet, addr)))
}

fn char_format(cx: &Cx<'_, '_>, at: &SheetRef, ix: u32, layer: Option<&LayerColour>, letters: &lang::LineLetters) -> CharFormat {
    let cell = |name: &str| row_cell("Character", ix, name);
    // The face is read by the function the readers of `FaceReader` use too (`face.rs`): what the window shows is what is drawn.
    let font = run_font(cx, at, ix);
    let defaults = CharFormat::default();
    let (language, line_lang) = run_language(cx, at, ix, letters);
    let (color, transparency) = match layer {
        // A layer's colour is laid over the text of a shape on that one layer.
        Some(l) => (l.color, l.trans),
        None => {
            let colour = automatic::drawn_colour(cx, at, &cell("Color")).or_else(|| cx.colour_at(at, &cell("Color")));
            (colour.unwrap_or(Rgba::BLACK), cx.num_at(at, &cell("ColorTrans"), 0.0))
        }
    };
    CharFormat {
        font,
        asian_font: face_name(cx, at, &cell("AsianFont")),
        complex_font: face_name(cx, at, &cell("ComplexScriptFont")),
        size: cx.num_at(at, &cell("Size"), defaults.size),
        complex_size: cx.num_at(at, &cell("ComplexScriptSize"), defaults.complex_size),
        style: cx.num_at(at, &cell("Style"), 0.0).clamp(0.0, 255.0) as u8,
        case: cx.num_at(at, &cell("Case"), 0.0).clamp(0.0, 255.0) as u8,
        pos: cx.num_at(at, &cell("Pos"), 0.0).clamp(0.0, 255.0) as u8,
        scale: cx.num_at(at, &cell("FontScale"), 1.0),
        letterspace: cx.num_at(at, &cell("Letterspace"), 0.0),
        color,
        transparency,
        double_underline: cx.flag_at(at, &cell("DblUnderline"), false),
        overline: cx.flag_at(at, &cell("Overline"), false),
        strikethrough: cx.flag_at(at, &cell("Strikethru"), false),
        double_strikethrough: cx.flag_at(at, &cell("DoubleStrikethrough"), false),
        lang: language,
        line_lang,
    }
}

/// The language the run of `Character` row `ix` is drawn in: what its `LangID` means in this drawing (`lang::effective`), as the tag the shaper and `Case`
/// read, and empty for no language; and the language its lines end by where that is another (`lang::LineLetters`). A run with no cell anywhere on its chain is
/// in the document's language, and a value that says none (`x-none`, `zxx`, empty, 0) is in none. The text measure (`diacraft_calc`, `TEXTWIDTH` and
/// `TEXTHEIGHT`) reads both by the same functions, so that a text measured is the text drawn.
fn run_language(cx: &Cx<'_, '_>, at: &SheetRef, ix: u32, letters: &lang::LineLetters) -> (String, Option<&'static str>) {
    let (saved, stated) = lang::saved_value_stated(&cx.res, at, &row_cell("Character", ix, "LangID"));
    let language = lang::shaping_tag(saved, cx.document_language());
    let line_lang = letters.line_language(ix, stated, saved.map(|_| language.as_str()), cx.document_language());
    (language, line_lang)
}

fn para_format(cx: &Cx<'_, '_>, at: &SheetRef, ix: u32, tabs: Vec<TabStop>) -> ParaFormat {
    let cell = |name: &str| row_cell("Paragraph", ix, name);
    let d = ParaFormat::default();
    let byte = |name: &str, default: u8| cx.num_at(at, &cell(name), f64::from(default)).clamp(0.0, 255.0) as u8;
    ParaFormat {
        bullet: byte("Bullet", d.bullet),
        bullet_font: face_name(cx, at, &cell("BulletFont")),
        bullet_size: cx.num_at(at, &cell("BulletFontSize"), d.bullet_size),
        bullet_string: cx.text_at(at, &cell("BulletStr")).map(|t| t.to_string()).unwrap_or_default(),
        flags: byte("Flags", d.flags),
        halign: byte("HorzAlign", d.halign),
        ind_first: cx.num_at(at, &cell("IndFirst"), 0.0),
        ind_left: cx.num_at(at, &cell("IndLeft"), 0.0),
        ind_right: cx.num_at(at, &cell("IndRight"), 0.0),
        sp_after: cx.num_at(at, &cell("SpAfter"), 0.0),
        sp_before: cx.num_at(at, &cell("SpBefore"), 0.0),
        sp_line: cx.num_at(at, &cell("SpLine"), d.sp_line),
        text_pos_after_bullet: cx.num_at(at, &cell("TextPosAfterBullet"), 0.0),
        tabs,
    }
}

/// The runs of a text, with the formats in force for each stretch, their character count and whether the block was cut. The runs of a `Character` row named in
/// `sizes` take that size in place of the cell's.
/// `places`, when given, takes for each character of the text's characters (its fields and markers left out, which are what an editor edits) the laid character it starts at, and
/// one more entry for the end: where [`crate::ShapeText::chars`] comes from.
fn build_runs(
    cx: &Cx<'_, '_>,
    at: &SheetRef,
    text: &Text,
    layer: Option<&LayerColour>,
    sizes: &[(u32, f64)],
    max_chars: usize,
    mut places: Option<&mut Vec<usize>>,
) -> (Vec<Run>, usize, bool) {
    let mut markers = Markers { cp: 0, pp: 0, tp: 0 };
    let mut chars: HashMap<u32, Arc<CharFormat>> = HashMap::new();
    // The sizes of `sizes` by their row, the first of a row's entries winning: found once, not looked for again at every row of characters.
    let mut size_of_row: HashMap<u32, f64> = HashMap::new();
    for &(row, size) in sizes {
        size_of_row.entry(row).or_insert(size);
    }
    let mut paras: HashMap<(u32, u32), Arc<ParaFormat>> = HashMap::new();
    let mut tabs = TabRows::default();
    let letters = lang::LineLetters::of(&text.parts, max_chars);
    let mut runs = Vec::new();
    let mut total = 0;
    // Allow a character, paragraph and tab marker for every character. Hidden words and empty parts need a bound even though they draw nothing.
    let max_parts = max_chars.saturating_mul(4);
    let mut cut = text.parts.len() > max_parts;
    // A full block of four-byte UTF-8 characters must fit.
    let mut bytes_left = max_chars.saturating_mul(4);
    for part in text.parts.iter().take(max_parts) {
        let Some(body) = body_of(part, &mut markers) else { continue };
        if body.is_empty() {
            continue;
        }
        let piece = take_piece(body, &mut bytes_left, max_chars, total);
        if record_places(places.as_deref_mut(), part, &piece, total, max_chars) {
            cut = true;
            break;
        }
        if piece.taken > 0 {
            let char_fmt = Arc::clone(chars.entry(markers.cp).or_insert_with(|| {
                let mut format = char_format(cx, at, markers.cp, layer, &letters);
                if let Some(size) = size_of_row.get(&markers.cp) {
                    format.size = *size;
                }
                Arc::new(format)
            }));
            let para_fmt = Arc::clone(
                paras.entry((markers.pp, markers.tp)).or_insert_with(|| Arc::new(para_format(cx, at, markers.pp, tabs.stops(cx, at, markers.tp)))),
            );
            runs.push(Run::new(piece.text, char_fmt, para_fmt));
            total += piece.taken;
        }
        if piece.cut_here {
            cut = true;
            break;
        }
    }
    if let Some(places) = places {
        places.push(total);
    }
    (runs, total, cut)
}

/// Calls `read` with a measurer of the text of `doc` in the faces `fonts`.
pub fn with_text_measurer<R>(doc: &diacraft_doc::Document, fonts: &FontDb, read: impl FnOnce(&TextMeasurer<'_, '_, '_>) -> R) -> R {
    let mut ctx = crate::cells::read::eval_ctx();
    let cx = Cx::new(doc, &mut ctx);
    read(&TextMeasurer { cx: &cx, fonts })
}

/// Take the longest whole-scalar prefix that fits the remaining input-byte allowance.
fn take_run_prefix<'a>(body: &'a str, bytes_left: &mut usize) -> (&'a str, bool) {
    let end = body.floor_char_boundary(*bytes_left);
    let prefix = body.get(..end).unwrap_or_default();
    *bytes_left -= end;
    (prefix, end < body.len())
}

/// Takes the frame of a shape's text block (paper inches, origin at its lower left, y up) to the page's paper inches, with the shape's own flips; the block's units are
/// paper inches, and the shape's drawing units. `affine` takes the shape's frame to the page's drawing units, `groups` are the flips of the groups above the shape and `scale`
/// takes drawing units to paper inches. The flips of the groups above are cancelled in the same place, about the same point, the block's local pin, and in the same way:
/// the shape's flip is in `affine` once and in the block's transform once, a group's flip is in `affine` only, so the block's transform takes it too.
/// Two flips of one axis, at any two levels, are none. On a mirrored axis the local pin is the one that mirrors the whole block with the shape ([`laid_local_pin`]).
fn block_to_paper(cx: &Cx<'_, '_>, sheet: &SheetRef, affine: Affine, groups: Flips, scale: f64) -> Affine {
    let flipped = Flips::of(cx, sheet).then(groups);
    let flip_x = if flipped.x { -1.0 } else { 1.0 };
    let flip_y = if flipped.y { -1.0 } else { 1.0 };
    let inverse_scale = if scale > 0.0 { 1.0 / scale } else { 1.0 };
    let num = |name| finite_or_zero(cx.num(sheet, name));
    let local_x = finite_or_zero(laid_local_pin(num("TxtLocPinX"), num("TxtWidth"), flipped.x));
    let local_y = finite_or_zero(laid_local_pin(num("TxtLocPinY"), num("TxtHeight"), flipped.y));
    let to_shape = Affine::translate((num("TxtPinX"), num("TxtPinY")))
        * Affine::rotate(num("TxtAngle"))
        * Affine::scale_non_uniform(flip_x, flip_y)
        * Affine::translate((-local_x, -local_y));
    Affine::scale(scale) * affine * to_shape * Affine::scale(inverse_scale)
}

fn alpha_of(alpha: u8, opacity: f64) -> u8 {
    (f64::from(alpha) * opacity.clamp(0.0, 1.0)).round().clamp(0.0, 255.0) as u8
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/render/src/lettering/text/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/render/src/lettering/text/kani_proofs.rs"]
mod kani_proofs;
