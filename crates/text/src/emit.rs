//! A measured line to what a renderer draws: glyph runs in visual order with every glyph's place, the lines through and under the
//! text, and the bullet.
//!
//! Clusters of one face, size, colour and style share a run, so a format change is a new run and nothing else is. A cluster's
//! glyphs keep the order the shaper gave them, which is already visual, and the clusters are put in visual order by the
//! bidirectional algorithm (rule L2). Decorations take their place and thickness from the face's own tables.

use std::ops::Range;

use diacraft_fonts::{FontSlot, Stroke, is_ignorable};

use crate::bidi::{Edge, edge_of, reset_edges, visual_order};
use crate::formats::{Decor, RunStyle, japanese_or_korean, no_name};
use crate::laid::{Decoration, DecorationKind, Drawn, GlyphRun, Line, PlacedGlyph, RightOf};
use crate::model::Rgba;
use crate::place::{LinePlan, ParaPlan, draws_own};
use crate::prepare::{Cell, Kind, Paragraph};
use crate::shape::{Cluster, FaceEntry};
use crate::vertical::band_middle;

/// The shear of a made-up italic, as the tangent of 12 degrees (the angle is this project's, no source's).
pub(crate) const SYNTHETIC_SLANT_DEGREES: f64 = 12.0;
/// The stroke that makes a face with no bold bolder, as a share of the size (the weight is this project's).
pub(crate) const SYNTHETIC_BOLD_EM: f64 = 0.03;
/// The lines a face doesn't recommend (a project rule): an underline's top below the baseline and a strikeout's above it,
/// and the thickness of both, as shares of the em.
const DEFAULT_UNDERLINE: (f64, f64) = (-0.1, 0.05);
const DEFAULT_STRIKE: (f64, f64) = (0.3, 0.05);
const DEFAULT_THICKNESS: f64 = 0.05;

/// What a line is emitted from.
pub(crate) struct Env<'a, 'r> {
    pub para: &'a ParaPlan,
    pub cells: &'a Paragraph,
    pub entries: &'a [FaceEntry],
    pub styles: &'a [RunStyle<'r>],
    /// The layout is the one across of vertical text, which is turned afterwards (`vertical.rs`).
    pub vertical: bool,
}

/// What makes two clusters one run: everything a renderer sets once for a run of glyphs.
#[derive(Clone, Copy, PartialEq)]
struct RunKey {
    face: usize,
    size: u64,
    x_scale: u64,
    y_off: u64,
    color: Rgba,
    opacity: u64,
    decor: Decor,
    /// The run's underline goes on the right of a column of vertical text (see [`on_the_right`]): it parts a run at a change of language, which nothing else does.
    right: bool,
}

struct Open<'r> {
    key: RunKey,
    run: GlyphRun,
    x0: f64,
    y_off: f64,
    decor: Decor,
    asked: &'r str,
}

struct LineBuilder<'a, 'r> {
    env: &'a Env<'a, 'r>,
    plan: &'a LinePlan,
    baseline: f64,
    runs: Vec<GlyphRun>,
    decorations: Vec<Decoration>,
    open: Option<Open<'r>>,
}

impl<'a, 'r> LineBuilder<'a, 'r> {
    fn close(&mut self, x1: f64) {
        if let Some(open) = self.open.take() {
            if open.decor != Decor::default() {
                decorations(&open, x1, self.baseline, open.key.right, &mut self.decorations);
            }
            if !open.run.glyphs.is_empty() {
                self.runs.push(open.run);
            }
        }
    }

    /// The run to add a cluster's glyphs to: the open one if the cluster has its key, else a new one.
    fn run_for(&mut self, c: &Cluster, pen: f64) -> Option<&mut Open<'r>> {
        let entry = self.env.entries.get(c.face)?;
        let style = self.env.styles.get(c.run as usize)?;
        let key = run_key(c, style, self.env.vertical);
        if self.open.as_ref().is_none_or(|o| o.key != key) {
            self.close(pen);
            let run = glyph_run(entry, c.size, c.x_scale, style.color, style.opacity, Vec::new());
            let named = match c.slot {
                FontSlot::Asian => style.asian,
                FontSlot::Complex => style.complex,
                FontSlot::Latin => "",
            };
            let asked = if no_name(named) { style.font } else { named };
            self.open = Some(Open { key, run, x0: pen, y_off: c.y_off, decor: style.decor, asked });
        }
        self.open.as_mut()
    }

    /// The source characters the clusters from `c` to `last` draw.
    fn source(&self, c: &Cluster, last: &Cluster) -> Range<usize> {
        let cells = &self.env.cells.cells;
        let first = cells.get(c.cells.start).map_or(0, |x| x.src as usize);
        let last = last.cells.end.checked_sub(1).and_then(|i| cells.get(i)).map_or(first, |x| x.src as usize);
        first..last + 1
    }

    /// Add a text cluster's glyphs, which draw the letters of the clusters `joined` too, and move the pen past them.
    fn text(&mut self, c: &Cluster, joined: &[Cluster], rtl: bool, pen: f64, gap: bool) -> f64 {
        let (src, baseline, extra) = (self.source(c, joined.last().unwrap_or(c)), self.baseline, self.plan.extra_per_space);
        // The glyphs live in the paragraph, not in `self`, so borrowing them doesn't hold `self` while a run is opened.
        let env = self.env;
        let glyphs = env.para.shaped.glyphs.get(c.glyphs.clone()).unwrap_or(&[]);
        let mut drawn = drawn_letters(&env.cells.cells, c, joined, glyphs.len());
        let mut x = pen;
        if let Some(open) = self.run_for(c, pen) {
            for g in glyphs {
                open.run.glyphs.push(PlacedGlyph {
                    gid: g.gid,
                    x: x + g.dx,
                    y: baseline + c.y_off + g.dy,
                    advance: g.adv,
                    chars: src.clone(),
                    drawn: std::mem::replace(&mut drawn, Drawn::Rest),
                    rtl,
                });
                x += g.adv;
            }
        } else {
            x += glyphs.iter().map(|g| g.adv).sum::<f64>();
        }
        x += c.letterspace;
        if c.space {
            x += extra;
        }
        if gap {
            x += self.plan.extra_per_letter;
        }
        x
    }

    /// A tab: no glyph, but a decoration runs across it when the text on both sides has one.
    fn tab(&mut self, c: &Cluster, pen: f64, adv: f64) -> f64 {
        if c.size > 0.0 {
            self.run_for(c, pen);
        }
        pen + adv
    }

    /// The hyphen a line cut at a soft hyphen ends with, in the cluster's own face.
    fn hyphen(&mut self, c: &Cluster, rtl: bool, pen: f64, gap: bool) -> f64 {
        let src = self.source(c, c);
        let (baseline, gid) = (self.baseline, self.env.entries.get(c.face).map_or(0, |e| e.face.glyph_for('-')));
        if let Some(open) = self.run_for(c, pen) {
            let drawn = Drawn::Letter('-');
            open.run.glyphs.push(PlacedGlyph { gid, x: pen, y: baseline + c.y_off, advance: c.hyphen, chars: src, drawn, rtl });
        }
        let mut x = pen + c.hyphen;
        if gap {
            x += self.plan.extra_per_letter;
        }
        x
    }
}

/// The clusters after the one at `at` that its glyphs draw too: letters with no glyph of their own, because the shaper joined them to that one (a ligature).
fn joined_to<'c>(line: &'c [Cluster], cells: &[Cell], at: usize) -> &'c [Cluster] {
    let rest = line.get(at + 1..).unwrap_or(&[]);
    if line.get(at).is_none_or(|c| c.glyphs.is_empty()) {
        return &[];
    }
    let bare = rest.iter().take_while(|c| c.kind == Kind::Text && c.size > 0.0 && c.glyphs.is_empty());
    // A character that draws nothing in any face (a zero-width space) is no letter of the ligature.
    let letters = bare.map(|c| cells.get(c.cells.clone()).unwrap_or(&[]).iter().any(|cell| !is_ignorable(cell.ch)));
    let end = letters.enumerate().filter(|(_, letter)| *letter).last().map_or(0, |(i, _)| i + 1);
    rest.get(..end).unwrap_or(&[])
}

/// What the first of the `glyphs` glyphs of `c` draws, with the clusters `joined` to it.
fn drawn_letters(cells: &[Cell], c: &Cluster, joined: &[Cluster], glyphs: usize) -> Drawn {
    let own = |c: &Cluster| cells.get(c.cells.clone()).unwrap_or(&[]);
    match (own(c), joined, glyphs) {
        (_, _, 0) => Drawn::Nothing,
        ([one], [], 1) => Drawn::Letter(one.ch),
        _ => Drawn::Cluster(std::iter::once(c).chain(joined).flat_map(own).map(|cell| cell.ch).collect::<String>().into()),
    }
}

/// Does a run's underline go on the right of its column? In vertical text, for a run of Japanese or Korean; every
/// other run keeps the baseline's side, and text across is never touched.
fn on_the_right(style: &RunStyle<'_>, vertical: bool) -> bool {
    vertical && (style.decor.underline || style.decor.double_underline) && japanese_or_korean(style.lang)
}

fn run_key(c: &Cluster, style: &RunStyle<'_>, vertical: bool) -> RunKey {
    RunKey {
        face: c.face,
        size: c.size.to_bits(),
        x_scale: c.x_scale.to_bits(),
        y_off: c.y_off.to_bits(),
        color: style.color,
        opacity: style.opacity.to_bits(),
        decor: style.decor,
        right: on_the_right(style, vertical),
    }
}

fn glyph_run(entry: &FaceEntry, size: f64, x_scale: f64, color: Rgba, opacity: f64, glyphs: Vec<PlacedGlyph>) -> GlyphRun {
    GlyphRun {
        face: entry.face.clone(),
        size,
        x_scale,
        embolden: if entry.bold { size * SYNTHETIC_BOLD_EM } else { 0.0 },
        slant: if entry.italic { SYNTHETIC_SLANT_DEGREES.to_radians().tan() } else { 0.0 },
        color,
        opacity,
        turned: false,
        by_hand: entry.by_hand,
        glyphs,
    }
}

/// One line through or under a run: a rectangle from `x0` to `x1` whose top edge is `top` and which is `thickness` tall.
fn bar(kind: DecorationKind, span: (f64, f64), top: f64, thickness: f64, run: &GlyphRun) -> Decoration {
    Decoration { kind, x0: span.0, x1: span.1, top, thickness, color: run.color, opacity: run.opacity, vertical: false, right_of: None }
}

/// An underline, which is put on the right of the column when its run asks for that: `outward` is how far beyond the first line it is.
fn underline(kind: DecorationKind, span: (f64, f64), top: f64, thickness: f64, run: &GlyphRun, right: Option<f64>) -> Decoration {
    Decoration {
        right_of: right.map(|outward| RightOf { em: run.size, outward, middle: band_middle(&run.face, run.size) }),
        ..bar(kind, span, top, thickness, run)
    }
}

/// The lines a run asks for, placed from its face's tables.
fn decorations(open: &Open<'_>, x1: f64, baseline: f64, right: bool, out: &mut Vec<Decoration>) {
    let (face, size) = (&open.run.face, open.run.size);
    let y = baseline + open.y_off;
    let under = face.underline_line(open.asked).unwrap_or(Stroke { top: DEFAULT_UNDERLINE.0, thickness: DEFAULT_UNDERLINE.1, middle: false });
    let anchor = if under.middle { under.top - under.thickness / 2.0 } else { under.top };
    let strike = face.strikeout().map_or(DEFAULT_STRIKE, |s| (s.top, s.thickness));
    let (d, span, run) = (open.decor, (open.x0, x1), &open.run);
    // A double line beats the single one: two lines, not three, each a third thick.
    if d.double_underline {
        let thickness = under.thickness / 3.0;
        let mut first = under.top + thickness;
        let mut second = first - 2.0 * under.thickness;
        let floor = -under.thickness / 2.0;
        if first > floor {
            let down = floor - first;
            first += down;
            second += down;
        }
        for top in [first, second] {
            let outward = right.then_some((anchor - top) * size);
            out.push(underline(DecorationKind::DoubleUnderline, span, y + top * size, thickness * size, run, outward));
        }
    } else if d.underline {
        let outward = right.then_some((anchor - under.top) * size);
        out.push(underline(DecorationKind::Underline, span, y + under.top * size, under.thickness * size, run, outward));
    }
    if d.overline {
        let t = face.underline().map_or(DEFAULT_THICKNESS, |s| s.thickness);
        out.push(bar(DecorationKind::Overline, span, y + (face.ascent_share().max(0.0) + t) * size, t * size, run));
    }
    if d.double_strike {
        for step in [-1.0, 1.0] {
            out.push(bar(DecorationKind::DoubleStrikethrough, span, y + (strike.0 - step * strike.1) * size, strike.1 * size, run));
        }
    } else if d.strike {
        out.push(bar(DecorationKind::Strikethrough, span, y + strike.0 * size, strike.1 * size, run));
    }
}

/// The bullet of a paragraph's first line, or `None`.
fn bullet_run(env: &Env<'_, '_>, plan: &LinePlan, baseline: f64) -> Option<GlyphRun> {
    let mark = env.para.bullet.as_ref()?;
    let entry = env.entries.get(mark.face)?;
    let mut x = plan.bullet_x?;
    let mut glyphs = Vec::with_capacity(mark.glyphs.len());
    for (gid, adv) in &mark.glyphs {
        glyphs.push(PlacedGlyph { gid: *gid, x, y: baseline, advance: *adv, chars: 0..0, drawn: Drawn::Nothing, rtl: false });
        x += adv;
    }
    Some(glyph_run(entry, mark.size, 1.0, mark.color, mark.opacity, glyphs))
}

/// Emit one line of a paragraph with its baseline at `baseline`.
pub(crate) fn emit_line(env: &Env<'_, '_>, plan: &LinePlan, baseline: f64) -> Line {
    let span = &plan.span;
    let slice = env.para.shaped.clusters.get(span.start..span.end).unwrap_or(&[]);
    let mut levels: Vec<u8> = slice.iter().map(|c| c.level).collect();
    if levels.iter().any(|l| *l != 0) {
        let edges: Vec<Edge> =
            slice.iter().map(|c| edge_of(env.cells.cells.get(c.cells.clone()).unwrap_or(&[]).iter().map(|cell| cell.ch))).collect();
        reset_edges(&mut levels, &edges, u8::from(env.para.style.rtl));
    }
    let order = visual_order(&levels);
    let own: Vec<bool> = slice
        .iter()
        .enumerate()
        .map(|(at, c)| if c.kind == Kind::SoftHyphen { span.hyphen && span.start + at + 1 == span.end } else { draws_own(c, &env.para.shaped) })
        .collect();
    let last_drawn = order.iter().rev().copied().find(|at| own.get(*at).copied().unwrap_or(false));
    let mut b = LineBuilder { env, plan, baseline, runs: Vec::new(), decorations: Vec::new(), open: None };
    let mut pen = plan.x;
    for idx in order {
        let Some(c) = slice.get(idx) else { continue };
        let rtl = levels.get(idx).is_some_and(|level| level % 2 == 1);
        let gap = plan.extra_per_letter != 0.0 && own.get(idx).copied().unwrap_or(false) && last_drawn != Some(idx);
        pen = match c.kind {
            Kind::Tab => b.tab(c, pen, env.para.tab_adv.get(span.start + idx).copied().unwrap_or(0.0)),
            Kind::SoftHyphen if span.hyphen && span.start + idx + 1 == span.end => b.hyphen(c, rtl, pen, gap),
            Kind::Text if c.size > 0.0 => b.text(c, joined_to(slice, &env.cells.cells, idx), rtl, pen, gap),
            _ => pen,
        };
    }
    b.close(pen);
    Line {
        paragraph: 0,
        chars: plan.chars.clone(),
        baseline,
        top: baseline + plan.tall.above,
        bottom: baseline - plan.tall.below,
        height: plan.tall.height,
        x: plan.x,
        width: plan.width,
        rtl: env.para.style.rtl,
        hyphenated: span.hyphen,
        vertical: false,
        runs: b.runs,
        decorations: b.decorations,
        bullet: bullet_run(env, plan, baseline),
    }
}
