//! Letters as PDF text, in an embedded subset of the face they were laid out in.
//!
//! **Where the font allows**: a run is text when its face may be embedded (`Face::may_embed`), the writer can read it and its letters stand on one baseline (not
//! one under another). A letter no face draws is outlines by itself ([`stretches`]). The glyphs are placed one by one where the layout put them, a raised accent
//! above the baseline, so that ligatures, joined and right-to-left scripts and marks come out as laid out, each carrying its characters so that the text can be
//! selected, searched and copied. **A letter built from its base and marks**: a span round the base says the letter (`/ActualText`), and one round the marks says
//! nothing ([`Characters`]). In one span round them all, a reader takes the letter to end where its last mark does, and finds a space after it. The glyphs keep the
//! characters they are elsewhere ([`name_parts`]), since a font's map (`/ToUnicode`) holds one meaning for a glyph and some readers know nothing else.
//! **A made-up bold or slant** stays text in the embedded regular face: the bold is fill-then-stroke as wide as the renderer's, with round
//! joins, and the slant a shear of the text's matrix. A bold run that is not opaque is filled as text and its stroke drawn as outlines, as the renderer composes
//! the two; Krilla would stroke it apart and fill the letters a second time.
//! **Where it sits**: as in `diacraft-svg`, the text's frame is the block's turned to run along x with y down, in points; `FontScale` stretches it across.

mod characters;
mod run_frame;

use std::ops::Range;

use craft_pdf::write::backend as krilla;
use diacraft_render::{PlacedGlyph, TextCluster, TextRun};
use krilla::color::rgb;
use krilla::geom::Point;
use krilla::paint::{Fill, FillRule, LineCap, LineJoin, Stroke};
use krilla::surface::Surface;
use krilla::text::{Font, GlyphId, KrillaGlyph};
use kurbo::Affine;

use crate::target::PdfTarget;
use characters::Characters;
use run_frame::RunFrame;

/// The most glyphs one run may hold to be written as text; the walk budgets glyphs far lower, so this is a second wall.
const MAX_RUN_GLYPHS: usize = 100_000;

/// The largest font size in points a run is written at (Krilla's sizes are 32-bit, and a page is 14,400 points in most readers).
const MAX_FONT_SIZE: f64 = 100_000.0;

/// How far apart two heights in inches are one baseline.
const SAME_HEIGHT: f64 = 1.0e-9;

/// What the stroke of a made-up bold costs a glyph when it is drawn as the glyph's outline (a run that is not opaque), in bytes: an outline of
/// about 32 path elements.
const BYTES_PER_STROKED_OUTLINE: u64 = 1_024;

/// What a letter built from its base and marks costs besides its glyphs, in bytes: its spans, and a place for each height in it.
const BYTES_PER_BUILT_LETTER: u64 = 384;

/// What `draw` writes: the glyphs from their start, and how they are painted.
struct Drawn<'a> {
    start: Point,
    glyphs: &'a [KrillaGlyph],
    text: &'a str,
    font: Font,
    font_size: f32,
    paint: krilla::paint::Paint,
    opacity: krilla::num::NormalizedF32,
    stroke: Option<Stroke>,
    stroke_as_outlines: bool,
}

/// The stretches of `run` that are text: all of it but the letters no face draws, and none of it in a face that may not or cannot be embedded, or where the
/// letters stand on no one baseline.
pub(crate) fn stretches(target: &mut PdfTarget<'_>, run: &TextRun<'_>) -> Vec<Range<usize>> {
    if unseen(target, run) {
        return run.whole();
    }
    if target.font_of(run.face).is_none() || baseline(run).is_none() {
        return Vec::new();
    }
    let strict = target.marks().is_some_and(|marks| marks.is_strict());
    run.stretches(|cluster| writable(run, cluster, strict), |_, _| true)
}

/// Writes `run` as text; `false` and nothing written when it cannot be.
#[expect(clippy::cast_possible_truncation, reason = "font size and embolden width are finite from 0 to 100,000 points after the checks above")]
pub(crate) fn write_run(target: &mut PdfTarget<'_>, run: &TextRun<'_>) -> bool {
    if run.glyphs.is_empty() || run.glyphs.len() > MAX_RUN_GLYPHS {
        return false;
    }
    if !(run.embolden.is_finite() && run.embolden >= 0.0 && run.slant.is_finite()) {
        return false;
    }
    if unseen(target, run) {
        // Nothing can be seen, so nothing is written, and nothing is left to draw.
        return true;
    }
    let bold = run.embolden > 0.0;
    // A bold run that is not opaque has its stroke drawn as outlines (see the module's documentation).
    let stroke_as_outlines = bold && run.color.a != 255;
    let per_glyph = crate::target::BYTES_PER_GLYPH + if stroke_as_outlines { BYTES_PER_STROKED_OUTLINE } else { 0 };
    if !target.charge(per_glyph.saturating_mul(run.glyphs.len() as u64)) {
        return true;
    }
    let k = target.scale();
    let font_size = run.size * k;
    let stroke_width = run.embolden * k;
    if !(k.is_finite()
        && k > 0.0
        && run.x_scale.is_finite()
        && run.x_scale > 0.0
        && font_size.is_finite()
        && font_size > 0.0
        && font_size <= MAX_FONT_SIZE
        && stroke_width.is_finite()
        && stroke_width <= MAX_FONT_SIZE)
    {
        return false;
    }
    let strict = target.marks().is_some_and(|marks| marks.is_strict());
    if !run.clusters().all(|cluster| writable(run, &cluster, strict)) {
        return false;
    }
    let Some(baseline) = baseline(run) else { return false };
    let Some(m) = text_transform(target, run, k, baseline) else { return false };
    let Some(font) = target.font_of(run.face) else { return false };
    let Some(characters) = Characters::of(run) else { return false };
    let Some((start, glyphs)) = (RunFrame { run, k, font_size, baseline }).glyphs(characters.ranges) else { return false };
    if !target.charge(BYTES_PER_BUILT_LETTER.saturating_mul(characters.built.len() as u64)) {
        return true;
    }
    target.mark_letters();
    if !characters.built.is_empty() {
        name_parts(target.surface(), &font, &characters.built);
    }
    let color = run.color;
    let opacity = krilla::num::NormalizedF32::new(f32::from(color.a) / 255.0).unwrap_or(krilla::num::NormalizedF32::ONE);
    let paint: krilla::paint::Paint = rgb::Color::new(color.r, color.g, color.b).into();
    // The made-up bold's stroke, in the text's frame (points), with the renderer's round joins and caps.
    let stroke = bold.then(|| Stroke {
        paint: paint.clone(),
        width: stroke_width as f32,
        line_cap: LineCap::Round,
        line_join: LineJoin::Round,
        opacity,
        ..Stroke::default()
    });
    let drawn =
        Drawn { start, glyphs: &glyphs, text: run.source.text, font, font_size: font_size as f32, paint, opacity, stroke, stroke_as_outlines };
    draw(target.surface(), m, drawn);
    target.widen_run(run);
    true
}

/// Can nothing of `run` be seen?
fn unseen(target: &PdfTarget<'_>, run: &TextRun<'_>) -> bool {
    !target.visible() || run.color.a == 0
}

/// Can `cluster` of `run` be text: are its glyphs drawn, and are its characters known? When `strict`, does each of them have a meaning of its own too?
fn writable(run: &TextRun<'_>, cluster: &TextCluster<'_>, strict: bool) -> bool {
    let characters = run.source.slice(&cluster.chars());
    cluster.is_drawn() && characters.is_some_and(|characters| !strict || (!characters.is_empty() && characters.chars().all(has_meaning)))
}

/// Whether `c` means the same everywhere: a character of the private use area means what its font makes of it, and the others here are no characters of a text.
fn has_meaning(c: char) -> bool {
    !matches!(c, '\0' | '\u{feff}' | '\u{fffe}' | '\u{e000}'..='\u{f8ff}' | '\u{f0000}'..='\u{ffffd}' | '\u{100000}'..='\u{10fffd}')
}

/// The height every letter of `run` has a glyph at, in the block's frame, or `None` for letters that stand one under another. A letter's marks may stand above and below it.
fn baseline(run: &TextRun<'_>) -> Option<f64> {
    let stands = |glyphs: &[PlacedGlyph], y: f64| glyphs.iter().any(|g| (g.y - y).abs() < SAME_HEIGHT);
    let first = run.clusters().next()?;
    first.glyphs().iter().map(|g| g.y).find(|y| run.clusters().all(|cluster| stands(cluster.glyphs(), *y)))
}

/// The matrix of the run's text frame, or `None` when its entries are not finite or too large for a content stream.
fn text_transform(target: &PdfTarget<'_>, run: &TextRun<'_>, k: f64, baseline: f64) -> Option<Affine> {
    // The element's frame: x right in points over the stretch, y down in points; the block's frame is x right and y up in inches. `lean`
    // shears the block's frame about the run's one baseline by the made-up slant: a point `y` above it moves right by `slant * y`.
    let to_local = Affine::new([run.x_scale / k, 0.0, 0.0, -1.0 / k, 0.0, 0.0]);
    let lean = Affine::new([1.0, 0.0, run.slant, 1.0, -run.slant * baseline, 0.0]);
    let m = target.to_px_matrix() * run.to_paper * lean * to_local;
    let [a, b, c, d, e, f] = m.as_coeffs();
    [a, b, c, d, e, f].iter().all(|v| v.is_finite() && v.abs() < 1.0e9).then_some(m)
}

/// Gives each glyph of the letters `built` the characters it stands for by itself in the map of `font`, before the letters are written: the writer keeps the first
/// characters a glyph is given, and would give a base the whole letter, which a reader of the map alone then finds for that base everywhere in the file. It is
/// done by a drawing that is thrown away.
fn name_parts(surface: &mut Surface<'_>, font: &Font, built: &[(&[PlacedGlyph], Vec<String>)]) {
    let (mut text, mut glyphs) = (String::new(), Vec::new());
    for (placed, parts) in built {
        for (g, part) in placed.iter().zip(parts) {
            let from = text.len();
            text.push_str(part);
            glyphs.push(KrillaGlyph::new(GlyphId::new(g.gid), 0.0, 0.0, 0.0, 0.0, from..text.len(), None));
        }
    }
    let mut aside = surface.stream_builder();
    aside.surface().draw_glyphs(Point::from_xy(0.0, 0.0), &glyphs, font.clone(), &text, 1.0, false);
}

/// Writes the run's glyphs to `surface` with its transform, fill and stroke.
#[expect(clippy::cast_possible_truncation, reason = "matrix entries are finite with magnitude below 1e9 after text_transform")]
fn draw(surface: &mut Surface<'_>, m: Affine, drawn: Drawn<'_>) {
    let [a, b, c, d, e, f] = m.as_coeffs();
    surface.push_transform(&krilla::geom::Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32));
    surface.set_fill(Some(Fill { paint: drawn.paint, opacity: drawn.opacity, rule: FillRule::NonZero }));
    match drawn.stroke {
        Some(stroke) if drawn.stroke_as_outlines => {
            // Filled as text, then the outlines stroked with no fill.
            surface.set_stroke(None);
            surface.draw_glyphs(drawn.start, drawn.glyphs, drawn.font.clone(), drawn.text, drawn.font_size, false);
            surface.set_fill(None);
            surface.set_stroke(Some(stroke));
            surface.draw_glyphs(drawn.start, drawn.glyphs, drawn.font, drawn.text, drawn.font_size, true);
        }
        stroke => {
            // With a stroke, one text object in the render mode fill-then-stroke.
            surface.set_stroke(stroke);
            surface.draw_glyphs(drawn.start, drawn.glyphs, drawn.font, drawn.text, drawn.font_size, false);
        }
    }
    surface.set_stroke(None);
    surface.pop();
}
