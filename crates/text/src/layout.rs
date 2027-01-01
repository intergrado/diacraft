//! The whole layout: paragraphs measured, lines stacked in the block, and every line emitted.
//!
//! Each line is a box of height `L`, the baseline three quarters of the way down it;
//! the first baseline is `t - 0.75 L1` for top alignment, `b + T - 0.75 L1` for bottom and `(t + b) / 2 + T / 2 - 0.75 L1` for the
//! middle, where `t` and `b` are the top and bottom of the area inside the margins and `T` is the stack's height; and each next
//! baseline drops by a quarter of the box above and three quarters of its own, plus the space between paragraphs. The space after a
//! paragraph and before the next is added between them, and left out above the first and below the last. Nothing is
//! clipped or clamped: a stack taller than the block spills.
//!
//! In a block whose lines are measured by the font, a box is as tall as [`line_box`](crate::line_box) says and has its baseline there, and the larger of the two
//! spaces stands between two paragraphs, not their sum; the stack is the same.

use diacraft_fonts::{FontDb, FontSlot};
use kurbo::{Rect, Size};

use crate::breaking::{EPS, Measure, Places, Tabs, break_lines};
use crate::bullet::{BulletMark, FirstText, resolve};
use crate::emit::{Env, emit_line};
use crate::formats::{BlockStyle, ParaStyle, RunStyle, Sanitizer};
use crate::laid::{Background, Laid, Line, Note};
use crate::limits::{MAX_LENGTH, MAX_LINES, MAX_NOTES, MAX_RUNS};
use crate::line_box::{FaceExtent, LineBox, LineMeasure};
use crate::longest::lack;
use crate::model::{BlockFormat, ParaFormat, Run};
use crate::place::{ParaPlan, Room, align, measure, plan_lines};
use crate::prepare::{Paragraph, prepare};
use crate::shape::{Shaped, Shaping, hands, shape_paragraph};
use crate::vertical::lay_out_down;

static DEFAULT_PARA: std::sync::LazyLock<ParaFormat> = std::sync::LazyLock::new(ParaFormat::default);

/// A paragraph whose letters are measured and whose lines are not broken yet.
struct Ready {
    shaped: Shaped,
    style: ParaStyle,
    places: Places,
    bullet: Option<BulletMark>,
    gap: f64,
    /// Where its lines start and how much room the block gives them.
    room: Measure,
    a_first: f64,
    a_rest: f64,
    z: Option<f64>,
    width: Option<f64>,
}

/// A paragraph measured, with the numbers its lines are placed by.
struct Planned {
    plan: ParaPlan,
    a_first: f64,
    a_rest: f64,
    gap: f64,
    /// Characters (cells) of the paragraph the line cap left unlaid.
    left_out: usize,
}

/// What a layout left out, by what cut it.
#[derive(Clone, Copy, Debug, Default)]
struct Cuts {
    chars: usize,
    runs: usize,
    lines_chars: usize,
}

/// Measures the letters of one paragraph, and finds where its lines may break and how much room they have.
fn measure_paragraph<'r>(
    sh: &mut Shaping<'_, 'r>,
    runs: &'r [Run],
    para: &Paragraph,
    block: &BlockStyle,
    width: Option<f64>,
    san: &mut Sanitizer,
) -> Ready {
    let fmt: &'r ParaFormat = runs.get(para.format_run as usize).map_or(&*DEFAULT_PARA, |r| &*r.para);
    let style = ParaStyle::new(fmt, san);
    let shaped = shape_paragraph(sh, para, style.rtl);
    let first_cluster = shaped.clusters.first();
    let run = first_cluster.map_or(para.format_run, |c| c.run);
    let run_style = sh.styles.get(run as usize);
    let first_size = run_style.map_or(0.0, |s| s.size);
    let face = first_cluster.map_or_else(|| sh.empty_face(run), |c| c.face);
    let cells = first_cluster.and_then(|c| para.cells.get(c.cells.clone())).unwrap_or(&[]);
    let bullet = resolve(sh, fmt, &FirstText { run, size: first_size, face, cells }, san);
    // Where the first line's text starts behind a bullet depends on where the bullet stands, so `measure` works it out.
    let pushed = bullet.as_ref().map(|b| (b.width, san.len(fmt.text_pos_after_bullet, 0.0)));
    let Room { measure: room, a_first, a_rest, z, gap } = measure(block, width, &style, pushed);
    let places = Places::of(&shaped, block.whole_words, sh.styles);
    Ready { shaped, style, places, bullet, gap, room, a_first, a_rest, z, width }
}

/// Every paragraph measured before the first is broken, for a block whose words stay whole, and how much more room the widest piece of them all asks for than
/// the block gives it: all the paragraphs wrap in that wider area. Nothing for any other block, or for one that does not wrap.
fn measure_all<'r>(
    sh: &mut Shaping<'_, 'r>,
    runs: &'r [Run],
    paragraphs: &[Paragraph],
    block: &BlockStyle,
    width: Option<f64>,
    san: &mut Sanitizer,
) -> (Vec<Ready>, f64) {
    if !block.whole_words || width.is_none() {
        return (Vec::new(), 0.0);
    }
    // Each paragraph takes a line at least, so no more of them are laid out.
    let ready: Vec<Ready> = paragraphs.iter().take(MAX_LINES).map(|para| measure_paragraph(sh, runs, para, block, width, san)).collect();
    let lacks = ready.iter().map(|r| lack(&r.shaped, &r.places, &r.room, &Tabs { stops: &r.style.tabs, default: block.default_tab }));
    let widest = lacks.fold(0.0, f64::max);
    (ready, widest)
}

/// Breaks a measured paragraph into lines, in `extra` more room than its block gives it. `lines_left` bounds the lines it may make.
fn plan_paragraph(sh: &mut Shaping<'_, '_>, para: &Paragraph, block: &BlockStyle, ready: Ready, extra: f64, lines_left: usize) -> Planned {
    let Ready { shaped, style, places, bullet, gap, room, a_first, a_rest, z, width } = ready;
    let room = Measure { first_avail: room.first_avail + extra, rest_avail: room.rest_avail + extra, ..room };
    let mut tab_adv = vec![0.0; shaped.clusters.len()];
    let tabs = Tabs { stops: &style.tabs, default: block.default_tab };
    let spans = break_lines(&shaped, &places, &room, &tabs, &mut tab_adv, lines_left.max(1), block.font_lines);
    let lf_run = para.lf.map_or(para.format_run, |(r, _)| r);
    let empty_size = sh.styles.get(lf_run as usize).map_or(0.0, |s| s.size);
    let letters = block.font_lines.then(|| sh.line_extents(para, &shaped));
    let measure = match &letters {
        // The line feed that ends the text is the mark at its end. A text with none there has a mark of the size of its last character.
        None => LineMeasure::Size { end: para.lf.map(|_| empty_size), empty: empty_size },
        // A line with no letter is as tall as the face a letter typed there would have. It is asked for where there is one alone: a name the machine lacks is noted.
        Some(letters) if spans.iter().any(|span| span.full_end == span.start) => {
            LineMeasure::Font { letters, empty: sh.named_extent(lf_run, FontSlot::Latin, empty_size) }
        }
        Some(letters) => LineMeasure::Font { letters, empty: FaceExtent::default() },
    };
    let mut lines = plan_lines(para, &shaped, &tab_adv, &spans, &style, &measure, bullet.as_ref().map(|b| b.size));
    // The run of the line feed that ends the paragraph or of the last character of the text, which has an end where it has a character.
    let end = (para.lf.is_some() || !para.cells.is_empty()).then_some(lf_run);
    for line in &mut lines {
        line.behind = sh.behind(&shaped, &line.span, end);
    }
    // The line cap may have stopped before the paragraph's end: what it left is counted, so the caller is told.
    let next = spans.last().map_or(0, |s| s.next);
    let left_out = shaped.clusters.get(next).map_or(0, |c| para.cells.len().saturating_sub(c.cells.start));
    Planned { plan: ParaPlan { shaped, style, tab_adv, lines, bullet, z, width }, a_first, a_rest, gap, left_out }
}

/// How wide the block is when it is as wide as its widest line: the farthest a line reaches from its paragraph's near edge, whichever edge that is.
fn natural_extent(planned: &[Planned]) -> f64 {
    let mut widest = 0.0f64;
    for p in planned {
        for l in &p.plan.lines {
            let first = l.span.start == 0;
            let a = if first { p.a_first } else { p.a_rest };
            let pushed = if first && p.plan.bullet.is_some() { p.gap } else { 0.0 };
            widest = widest.max(a + pushed + l.width);
        }
    }
    widest
}

/// The [`Laid::reach`], the [`Laid::behind`] and the [`Laid::drawn_reach`] of the placed paragraphs. The line that reaches farthest is found with what stands behind its words, but in a block
/// whose lines are measured by the font. A text with nothing to read has no line to indent.
fn reach(planned: &[Planned], block: &BlockStyle, has_text: bool) -> (f64, f64, f64) {
    let mut widest = (0.0f64, 0.0f64);
    let mut drawn = 0.0f64;
    let mut take = |words: f64, behind: f64| {
        drawn = drawn.max(words);
        let behind = if block.font_lines { 0.0 } else { behind };
        if words + behind > widest.0 + widest.1 {
            widest = (words, behind);
        }
    };
    for p in planned {
        let style = &p.plan.style;
        let near = if style.rtl { block.right } else { block.left };
        for l in &p.plan.lines {
            if !has_text {
                take(l.width, l.behind);
                continue;
            }
            let first = l.span.start == 0;
            let (a, indent) = if first { (p.a_first, style.ind_left + style.ind_first) } else { (p.a_rest, style.ind_left) };
            // A line with no indent starts on the area's edge, exactly, so that such a text keeps the width of its words to the last bit.
            let start = if indent == 0.0 { 0.0 } else { a - near };
            let pushed = if first && p.plan.bullet.is_some() { p.gap } else { 0.0 };
            take(start + pushed + l.width + style.ind_right, l.behind);
        }
    }
    (widest.0, widest.1, drawn)
}

/// The space between the last line of the paragraph `above` and the first of the paragraph `below`: what the two ask for together, or the larger of
/// the two in a block whose lines are measured by the font.
fn space_between(above: &ParaStyle, below: &ParaStyle, block: &BlockStyle) -> f64 {
    if block.font_lines { above.sp_after.max(below.sp_before) } else { above.sp_after + below.sp_before }
}

/// The baselines of every line, top to bottom, and the stack's height `T`.
fn stack(planned: &[Planned], block: &BlockStyle) -> (Vec<f64>, f64) {
    let mut boxes: Vec<(LineBox, f64)> = Vec::new();
    for (pi, p) in planned.iter().enumerate() {
        for (li, l) in p.plan.lines.iter().enumerate() {
            let gap = match (li, pi.checked_sub(1).and_then(|i| planned.get(i))) {
                (0, Some(prev)) => space_between(&prev.plan.style, &p.plan.style, block),
                _ => 0.0,
            };
            boxes.push((l.tall, gap));
        }
    }
    let total: f64 = boxes.iter().map(|(tall, gap)| tall.height + gap).sum();
    let height = block.height.unwrap_or(total + block.top + block.bottom);
    let (t, b) = (height - block.top, block.bottom);
    let above = boxes.first().map_or(0.0, |(tall, _)| tall.above);
    let first = match block.valign {
        2 => b + total - above,
        1 => (t + b) / 2.0 + total / 2.0 - above,
        _ => t - above,
    };
    let mut out = Vec::with_capacity(boxes.len());
    let mut y = first;
    let mut prev_below = 0.0;
    for (i, (tall, gap)) in boxes.iter().enumerate() {
        if i > 0 {
            y -= prev_below + tall.above + gap;
        }
        out.push(y);
        prev_below = tall.below;
    }
    (out, total)
}

/// The notes a layout ends with.
fn notes(sh: Shaping<'_, '_>, san: &Sanitizer, cut: Cuts) -> Vec<Note> {
    let mut out = sh.notes;
    if sh.standins_omitted > 0 {
        out.push(Note::StandInsOmitted { count: sh.standins_omitted });
    }
    if cut.chars > 0 {
        out.push(Note::Truncated { chars: cut.chars });
    }
    if cut.runs > 0 {
        out.push(Note::RunsCut { runs: cut.runs });
    }
    if cut.lines_chars > 0 {
        out.push(Note::LinesCut { chars: cut.lines_chars });
    }
    if sh.marks_cut {
        out.push(Note::MarksCut);
    }
    if sh.budget_used {
        out.push(Note::ShapingBudgetUsed);
    }
    if sh.search_cut {
        out.push(Note::FaceSearchCut);
    }
    if sh.missing_glyphs > 0 {
        out.push(Note::MissingGlyphs { clusters: sh.missing_glyphs });
    }
    // A face that failed, once each, whether its shaper could not be used or a later call into its tables panicked.
    let mut failed: Vec<(u64, String)> = Vec::new();
    for entry in &sh.entries {
        let id = entry.face.id();
        if (entry.face.is_broken() || sh.shaping_failed.contains(&id)) && failed.len() < MAX_NOTES && !failed.iter().any(|(i, _)| *i == id) {
            failed.push((id, entry.face.family().to_owned()));
        }
    }
    out.extend(failed.into_iter().map(|(_, family)| Note::FaceFailed { family }));
    if sh.bullet_cut {
        out.push(Note::BulletStringCut);
    }
    if san.bad {
        out.push(Note::BadNumber);
    }
    out
}

/// The one rectangle of a text background, hugging the lines, or none if there is no text to hug.
fn background(lines: &[Line], block: &BlockStyle, has_text: bool) -> Option<Background> {
    let (color, trans) = block.background?;
    if !has_text {
        return None;
    }
    let first = lines.first()?;
    let last = lines.last()?;
    // The bullet is on the line's left, or on its right in a right-to-left paragraph: the rectangle takes in both ends.
    let x0 = lines.iter().map(|l| l.bullet.as_ref().and_then(|b| b.glyphs.first()).map_or(l.x, |g| g.x.min(l.x))).fold(f64::INFINITY, f64::min);
    let x1 = lines
        .iter()
        .map(|l| l.bullet.as_ref().and_then(|b| b.glyphs.last()).map_or(l.x + l.width, |g| (g.x + g.advance).max(l.x + l.width)))
        .fold(f64::NEG_INFINITY, f64::max);
    Some(Background { rect: Rect::new(x0, last.bottom, x1.max(x0), first.top), color, opacity: 1.0 - trans })
}

/// Lay out `runs` in a block of the given format. `width` is the block's width in paper inches (`TxtWidth` times `PageScale` over
/// `DrawingScale`), or `None` to lay the text out with no wrapping and align it within its own widest line. A width of zero or less is
/// laid out one cluster to a line, and a width that isn't a number is read as `None`. With `TextDirection` 1 the characters
/// run down the block: see [`crate::vertical`].
///
/// The steps, each as the specs say:
///
/// - split the text into paragraphs at line feeds and into lines at U+2028, and read each paragraph's format from the
///   run holding its last character;
/// - pick a face for every grapheme cluster by script, through `Font`, `AsianFont` and `ComplexScriptFont` and then any face that has the
///   glyph, the handwriting face before them all in a handwritten block, and size raised and lowered letters, small capitals and complex script;
/// - shape at nominal advances, with no kerning, and break lines at the places of the runs' languages, greedily, trimming trailing spaces
///   and splitting a word too wide for the line, or standing it out of the block where its words stay whole;
/// - order right-to-left text by the Unicode bidirectional algorithm, and mirror a right-to-left paragraph (`Flags` 1: see `place`);
/// - set each line from the largest size of its characters, the blanks and the break at its end among them, `SpLine` and the baseline three quarters
///   down its box, or from the height of the faces on it in a block that asks for that ([`BlockFormat::font_lines`]), align lines
///   inside margins and indents, and place tabs, bullets, underlines, strikeouts and the one rectangle of a text background.
///
/// **Without a real font.** The faces a drawing names are usually Microsoft's, which are never bundled, so on most machines text is laid
/// out in a stand-in: `fonts` picks a metric-compatible open face where one is installed and a bundled face otherwise. Line heights and
/// baselines do not depend on the face unless the block measures its lines by the font, but widths do, so where text wraps and how wide a block measures can differ
/// from the original. A stored `TxtWidth` stands at load.
pub fn lay_out(runs: &[Run], block: &BlockFormat, width: Option<f64>, db: &FontDb) -> Laid {
    if block.text_direction == 1 { lay_out_down(runs, block, width, db) } else { lay_out_across(runs, block, width, db, false) }
}

/// The layout across the block, for text of any direction: `width` is how far a line may run (see [`lay_out`]). Vertical text is laid out by this
/// in a block turned the other way up, and `vertical` says so: the underline of a Japanese or Korean run is then kept apart for the turn
/// to put on the other side.
pub(crate) fn lay_out_across(runs: &[Run], block: &BlockFormat, width: Option<f64>, db: &FontDb, vertical: bool) -> Laid {
    let mut san = Sanitizer::default();
    let bs = BlockStyle::new(block, &mut san);
    if width.is_some_and(|w| !w.is_finite()) {
        san.bad = true;
    }
    let width = width.filter(|w| w.is_finite()).map(|w| w.clamp(-MAX_LENGTH, MAX_LENGTH));
    let prepared = prepare(runs);
    let kept = runs.get(..runs.len().min(MAX_RUNS)).unwrap_or(runs);
    let hands = hands(kept, block.handwritten, db);
    let styles: Vec<RunStyle<'_>> = kept.iter().zip(hands).map(|(r, hand)| RunStyle::new(&r.char, hand, &mut san)).collect();
    let mut sh = Shaping::new(db, &styles, &prepared.paragraphs, block.handwritten);
    let mut planned: Vec<Planned> = Vec::new();
    let mut lines_total = 0usize;
    let mut cut = Cuts { chars: prepared.dropped, runs: prepared.runs_dropped, lines_chars: 0 };
    let (measured, extra) = measure_all(&mut sh, kept, &prepared.paragraphs, &bs, width, &mut san);
    let mut measured = measured.into_iter();
    for para in &prepared.paragraphs {
        if lines_total >= MAX_LINES {
            cut.lines_chars += para.cells.len() + 1;
            continue;
        }
        let ready = measured.next().unwrap_or_else(|| measure_paragraph(&mut sh, kept, para, &bs, width, &mut san));
        let p = plan_paragraph(&mut sh, para, &bs, ready, extra, MAX_LINES - lines_total);
        lines_total += p.plan.lines.len();
        cut.lines_chars += p.left_out;
        planned.push(p);
    }
    let natural = natural_extent(&planned);
    for p in &mut planned {
        let z = p.plan.z.unwrap_or(natural);
        // A right-to-left paragraph is turned about the block's width, or about its widest line when it has none.
        let edge = p.plan.width.unwrap_or(natural);
        let (a_first, a_rest, gap) = (p.a_first, p.a_rest, p.gap);
        align(&mut p.plan, a_first, a_rest, gap, z, edge, bs.font_lines);
    }
    let (baselines, total) = stack(&planned, &bs);
    let mut lines = Vec::with_capacity(baselines.len());
    let mut at = baselines.iter();
    for (pi, (p, para)) in planned.iter().zip(&prepared.paragraphs).enumerate() {
        let env = Env { para: &p.plan, cells: para, entries: &sh.entries, styles: &styles, vertical };
        for plan in &p.plan.lines {
            let mut line = emit_line(&env, plan, at.next().copied().unwrap_or(0.0));
            line.paragraph = pi;
            lines.push(line);
        }
    }
    let height = bs.height.unwrap_or(total + bs.top + bs.bottom);
    let overflow = total > height - bs.top - bs.bottom + EPS || planned.iter().any(|p| p.plan.lines.iter().any(|l| l.overflow));
    let has_text = planned.iter().any(|p| p.plan.shaped.clusters.iter().any(|c| c.kind == crate::prepare::Kind::Text));
    let size = Size::new(lines.iter().map(|l| l.width).fold(0.0, f64::max), total);
    let background = background(&lines, &bs, has_text);
    let (reach, behind, drawn_reach) = reach(&planned, &bs, has_text);
    drop(planned);
    Laid { lines, size, reach, behind, drawn_reach, overflow, lack: extra, background, notes: notes(sh, &san, cut) }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/text/src/layout/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/text/src/layout/kani_proofs.rs"]
mod kani_proofs;
