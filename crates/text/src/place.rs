//! Where a paragraph's lines start across the block and how tall each is.
//!
//! A line's near limit `a` is the area's near edge plus `IndLeft`, plus `IndFirst` on a paragraph's first line, and its far limit `z` is the
//! area's far edge less `IndRight`; a place outside the block moves to the nearest point on its edge (on the area's, where a negative margin
//! takes the area past the block), and an `IndRight` too large for the room gives way to `IndLeft`. Text aligned to
//! the start begins at `a`, to the end finishes at `z`, and centred sits between them, by the line's width without its trailing spaces.
//! Justified text stretches the gaps of every line but a paragraph's last. A bullet sits at `a` on the first line and pushes that line's text
//! in to where [`bullet_gap`](crate::bullet_gap) says. **A right-to-left paragraph** (`Flags` 1) is the mirror image:
//! its near edge is the block's right, so `IndLeft` is on the right, a bullet stands at the right and tab stops count from
//! the right edge ([`align`]). Any other `Flags` is left to right.

use std::ops::Range;

use diacraft_fonts::script::script_of;

use crate::breaking::{EPS, LineSpan, Measure};
use crate::bullet::BulletMark;
use crate::bullet_gap::bullet_gap;
use crate::formats::{Align, BlockStyle, ParaStyle};
use crate::line_box::{LineBox, LineMeasure};
use crate::prepare::{Kind, Paragraph};
use crate::shape::{Cluster, Shaped};

/// One line, measured, before the stack decides where it sits.
#[derive(Clone, Debug)]
pub(crate) struct LinePlan {
    pub span: LineSpan,
    /// The box the line makes, from `SpLine` and the largest size or the faces on it.
    pub tall: LineBox,
    /// The width without trailing spaces, with a hyphen if the line ends at a soft hyphen.
    pub width: f64,
    /// How wide what stands behind that is: the trailing spaces, and the break of the line or the end of the text as one more ([`Shaping::behind`](crate::shape::Shaping::behind)).
    pub behind: f64,
    pub chars: Range<usize>,
    /// The left edge of the line's text, in the block's frame, and the stretch of each of its spaces: filled by [`align`].
    pub x: f64,
    pub extra_per_space: f64,
    /// The stretch of each gap between the drawn clusters of a distributed line: filled by [`align`].
    pub extra_per_letter: f64,
    pub overflow: bool,
    /// The left edge of the bullet (the first line of a bulleted paragraph).
    pub bullet_x: Option<f64>,
}

/// A paragraph measured: its clusters and widths, its lines, and what it needs to be placed.
#[derive(Debug)]
pub(crate) struct ParaPlan {
    pub shaped: Shaped,
    pub style: ParaStyle,
    pub tab_adv: Vec<f64>,
    pub lines: Vec<LinePlan>,
    pub bullet: Option<BulletMark>,
    /// The far limit of the block's room for this paragraph, from its near edge, or `None` when the block is as wide as its widest line.
    pub z: Option<f64>,
    /// The block's width, which a right-to-left paragraph's places are turned about, or `None` when the block is as wide as its widest line.
    pub width: Option<f64>,
}

/// Where a paragraph's lines start and how much room they have, as distances from its near edge (the block's left, or its right for a right-to-left
/// paragraph).
pub(crate) struct Room {
    /// The measure for breaking, its places from the text area's near edge, inside the margin, which tab stops are measured by.
    pub measure: Measure,
    /// Where the first line and the later ones start.
    pub a_first: f64,
    pub a_rest: f64,
    /// The far limit, or `None` when the block is as wide as its widest line.
    pub z: Option<f64>,
    /// How far the first line's text is pushed in by a bullet, 0 without one.
    pub gap: f64,
}

/// Clamp `v` to `lo..=hi` without panicking when the range is empty (a block of negative width): `hi` wins.
pub(crate) fn clamp_to(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

/// [`Room`] of a paragraph in a block `width` wide. `bullet` is the bullet's width and the row's `TextPosAfterBullet`, when there is one.
pub(crate) fn measure(block: &BlockStyle, width: Option<f64>, style: &ParaStyle, bullet: Option<(f64, f64)>) -> Room {
    let hi = width.unwrap_or(f64::INFINITY);
    let (near, far) = if style.rtl { (block.right, block.left) } else { (block.left, block.right) };
    // A negative margin takes the area past the block, so a place moves in from there and not from the block's edge.
    let (lo, end) = (near.min(0.0), hi - far.min(0.0));
    let a_first = clamp_to(near + style.ind_left + style.ind_first, lo, end);
    let a_rest = clamp_to(near + style.ind_left, lo, end);
    let z = width.map(|w| clamp_to(w - far - style.ind_right, lo, end));
    let room = |a: f64, pushed: f64| z.map_or(f64::INFINITY, |z| z.max(a) - a - pushed);
    let gap = bullet.map_or(0.0, |(width, after)| bullet_gap(a_first - near, width, after, a_rest - near, block.default_tab));
    let measure = Measure { first_x: a_first + gap - near, first_avail: room(a_first, gap), rest_x: a_rest - near, rest_avail: room(a_rest, 0.0) };
    Room { measure, a_first, a_rest, z, gap }
}

/// The source characters a line holds, spaces at its end included.
fn source_range(para: &Paragraph, shaped: &Shaped, span: &LineSpan) -> Range<usize> {
    let cl = &shaped.clusters;
    let src = |cluster: usize, last: bool| {
        let c = cl.get(cluster)?;
        let cell = para.cells.get(if last { c.cells.end.checked_sub(1)? } else { c.cells.start })?;
        Some(cell.src as usize)
    };
    let start = src(span.start, false);
    let end = span.full_end.checked_sub(1).filter(|_| span.full_end > span.start).and_then(|i| src(i, true)).map(|s| s + 1);
    match (start, end) {
        (Some(s), Some(e)) => s..e.max(s),
        _ => {
            let at = start.or_else(|| para.lf.map(|(_, s)| s as usize)).or_else(|| para.cells.last().map(|c| c.src as usize + 1)).unwrap_or(0);
            at..at
        }
    }
}

/// A line's width: its clusters' advances, tabs as measured, and the hyphen a soft hyphen draws if the line ends there.
fn line_width(shaped: &Shaped, tab_adv: &[f64], span: &LineSpan) -> f64 {
    let mut w = 0.0;
    for (i, c) in shaped.clusters.iter().enumerate().take(span.end).skip(span.start) {
        w += if c.kind == Kind::Tab { tab_adv.get(i).copied().unwrap_or(0.0) } else { c.adv };
    }
    if span.hyphen
        && let Some(c) = span.end.checked_sub(1).and_then(|i| shaped.clusters.get(i))
    {
        w += c.hyphen;
    }
    w
}

/// Measure every line of a paragraph, but for what stands behind its words.
pub(crate) fn plan_lines(
    para: &Paragraph,
    shaped: &Shaped,
    tab_adv: &[f64],
    spans: &[LineSpan],
    style: &ParaStyle,
    measure: &LineMeasure<'_>,
    bullet: Option<f64>,
) -> Vec<LinePlan> {
    spans
        .iter()
        .enumerate()
        .map(|(at, span)| LinePlan {
            span: *span,
            tall: measure.line_box(shaped, span, style, if at == 0 { bullet } else { None }),
            width: line_width(shaped, tab_adv, span),
            behind: 0.0,
            chars: source_range(para, shaped, span),
            x: 0.0,
            extra_per_space: 0.0,
            extra_per_letter: 0.0,
            overflow: false,
            bullet_x: None,
        })
        .collect()
}

/// Set where every line of a paragraph starts, once the far limit is known. `a_first` and `a_rest` are the near limits, `gap` the first line's bullet push, `z`
/// the far limit (all from the paragraph's near edge, as [`measure`] gives them), and `edge` the width of the block a right-to-left paragraph is turned about.
///
/// Alignment 0 is the start (the near side) in either direction and 2 the end (the far side), so a right-to-left line aligned 0 lies
/// against the right. A right-to-left paragraph is measured, broken and placed as a left-to-right one, in a frame whose origin is its near
/// edge with `x` running away from it, and only then turned about `edge` into the block's frame.
#[expect(clippy::cast_precision_loss, reason = "the spaces and letters of a line are its clusters, far below 2^53")]
pub(crate) fn align(para: &mut ParaPlan, a_first: f64, a_rest: f64, gap: f64, z: f64, edge: f64, font_lines: bool) {
    let n = para.lines.len();
    let has_bullet = para.bullet.is_some();
    let bullet_width = para.bullet.as_ref().map_or(0.0, |b| b.width);
    let rtl = para.style.rtl;
    // From the near edge, alignment 0 puts a line against the near side and 2 against the far one, in either direction: that is what puts a right-to-left
    // line aligned 0 against the right. The places below are all from the near edge.
    let align = para.style.align;
    for (i, line) in para.lines.iter_mut().enumerate() {
        let first = line.span.start == 0;
        let a = if first { a_first } else { a_rest };
        let a_text = if first && has_bullet { a + gap } else { a };
        let z = z.max(a_text);
        let room = z - a_text;
        let slice = para.shaped.clusters.get(line.span.start..line.span.end).unwrap_or(&[]);
        let spaces = slice.iter().filter(|c| c.space).count();
        line.overflow = line.width > room + EPS;
        let single_wide = !font_lines && line.overflow && slice.len() == 1 && slice.first().is_some_and(|c| draws_own(c, &para.shaped));
        let start = if single_wide {
            a_text
        } else {
            match align {
                Align::Left => a_text,
                Align::Centre => (a_text + z) / 2.0 - line.width / 2.0,
                Align::Right => z - line.width,
                Align::Justify | Align::Distribute => {
                    let last = i + 1 == n;
                    let stretch = room > line.width + EPS;
                    if align == Align::Justify {
                        if !last && spaces > 0 && stretch {
                            line.extra_per_space = (room - line.width) / spaces as f64;
                            line.width = room;
                        }
                        a_text
                    } else if stretch {
                        let has_tab = slice.iter().any(|c| c.kind == Kind::Tab);
                        let letters = drawn_clusters(&para.shaped, &line.span, slice);
                        if letters == 1 && !has_tab {
                            (a_text + z) / 2.0 - line.width / 2.0
                        } else if !has_tab && letters > 1 && !joining_line(&para.shaped, line.span.start, slice) {
                            line.extra_per_letter = (room - line.width) / (letters - 1) as f64;
                            line.width = room;
                            a_text
                        } else {
                            if spaces > 0 {
                                line.extra_per_space = (room - line.width) / spaces as f64;
                                line.width = room;
                            }
                            a_text
                        }
                    } else {
                        a_text
                    }
                }
            }
        };
        // Turned about the block's width, a right-to-left line's near edge is its right one: its left edge is `edge` less where it starts and how wide it is.
        // The bullet, which draws from its left edge, is turned the same way.
        let (x, bullet_x) = if rtl { (edge - start - line.width, edge - a - bullet_width) } else { (start, a) };
        line.x = x;
        line.bullet_x = (first && has_bullet).then_some(bullet_x);
    }
}

/// Does the cluster draw letters or room of its own, not nothing and not letters a ligature drew with the glyph before it?
pub(crate) fn draws_own(c: &Cluster, shaped: &Shaped) -> bool {
    if c.kind != Kind::Text || c.size <= 0.0 {
        return false;
    }
    if c.space {
        return true;
    }
    let own = shaped.glyphs.get(c.glyphs.clone()).unwrap_or(&[]);
    own.iter().map(|g| g.adv).sum::<f64>() > EPS
}

/// The number of clusters of a line that draw letters or room of their own, the drawn hyphen of a soft hyphen included.
fn drawn_clusters(shaped: &Shaped, span: &LineSpan, slice: &[Cluster]) -> usize {
    slice
        .iter()
        .enumerate()
        .filter(|(at, c)| if c.kind == Kind::SoftHyphen { span.hyphen && span.start + *at + 1 == span.end } else { draws_own(c, shaped) })
        .count()
}

/// Whether a line of `slice` from `start` holds a letter of a script whose letters join, so a distributed line widens only its spaces.
fn joining_line(shaped: &Shaped, start: usize, slice: &[Cluster]) -> bool {
    slice.iter().enumerate().any(|(at, c)| {
        if c.kind != Kind::Text || c.size <= 0.0 {
            return false;
        }
        let end = shaped.clusters.get(start + at + 1).map_or(shaped.text.len(), |next| next.byte);
        shaped.text.get(c.byte..end).unwrap_or("").chars().any(joining_letter)
    })
}

/// Whether `c` is a letter of a script whose letters join one another.
fn joining_letter(c: char) -> bool {
    if !c.is_alphabetic() {
        return false;
    }
    script_of(c).is_some_and(|script| matches!(&script, b"Arab" | b"Syrc" | b"Mong"))
        || matches!(
            u32::from(c),
            0x07C0..=0x07FF | 0x0800..=0x083F | 0x0840..=0x085F | 0x11660..=0x1167F | 0x1E900..=0x1E95F | 0x10D00..=0x10D3F
        )
}
