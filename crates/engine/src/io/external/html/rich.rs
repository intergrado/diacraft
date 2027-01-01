//! The words of pasted HTML with their formats: the paragraphs of the label reader of `diacraft-mxfile`, as a paste reads a document, made
//! into characters and the stretches of their formats. CSS px are 1/96 inch.

use diacraft_mxfile::html::{Align as HtmlAlign, LINE_BREAK, ListMark, Para, ParaExtra, PastedLabel, Run, RunExtra, Script, TabKind};

use super::super::words::{Builder, Made};
use crate::formatting::{Align, BulletSize, Case, Direction, LineSpacing, MAX_SIZE_POINTS, Position, Rgb, TabAlign, TextFormat, TextPaint};

/// The size of the letters of a document that names none, as a browser has it, in px: what an `em` counts from.
const BASE_PX: f64 = 16.0;

/// Points and inches in a px of CSS.
const POINTS_PER_PX: f64 = 0.75;
const PX_PER_INCH: f64 = 96.0;

/// The most an indent is, in inches, and the most space before or after a paragraph is, in points: what the Text dialog takes; and the most a line is, in
/// percent of the size.
const MAX_INCHES: f64 = 100.0;
const MAX_SPACE_POINTS: f64 = 7_200.0;
const MAX_PERCENT: f64 = 1_000.0;

/// The words and formats of the document `html`, of at most `cap` bytes; `None` when it is too complex to read, and `Some(None)` for white space alone.
/// `elsewhere` says that the document names a picture that is not fetched.
pub(super) fn rich_words(html: &str, cap: usize, elsewhere: bool) -> Result<Option<Option<Made>>, String> {
    let limits = diacraft_mxfile::Limits { max_label_bytes: cap, ..diacraft_mxfile::Limits::default() };
    let mut reading = diacraft_mxfile::Reading::new(&limits);
    let options = diacraft_mxfile::html::Options { font_px: BASE_PX, math: false, cell: "", line_feeds_break: false };
    let Ok(pasted) = diacraft_mxfile::html::read_pasted_html(html, &options, &mut reading) else { return Ok(None) };
    words_of(&pasted, elsewhere).map(Some)
}

fn words_of(pasted: &PastedLabel, elsewhere: bool) -> Result<Option<Made>, String> {
    let mut words = Builder::default();
    let mut extras = pasted.runs.iter();
    let last = pasted.label.paras.len().saturating_sub(1);
    for (n, (para, extra)) in pasted.label.paras.iter().zip(&pasted.paras).enumerate() {
        words.paragraph(paragraph_format(para, extra));
        for run in &para.runs {
            let more = extras.next().copied().unwrap_or_default();
            add_run(&mut words, run, &more)?;
        }
        if n < last {
            words.push('\n')?;
        }
    }
    for stop in &pasted.tabs {
        words.tab_stop(stop.px / PX_PER_INCH, tab_align(stop.kind));
    }
    if pasted.dropped || pasted.label.link.is_some() || elsewhere {
        words.leave_out();
    }
    Ok(words.finish(true))
}

/// The characters of `run`, unless they draw nothing (hidden words and letters of no size), with their format.
fn add_run(words: &mut Builder, run: &Run, extra: &RunExtra) -> Result<(), String> {
    if extra.after_picture {
        words.leave_out_picture();
    }
    if run.fmt.size_px == Some(0.0) || run.fmt.color.is_some_and(|color| color.a == 0) {
        return Ok(());
    }
    words.run(run_format(run, extra));
    run.text.chars().try_for_each(|c| words.push(if c == LINE_BREAK { '\n' } else { c }))
}

fn tab_align(kind: TabKind) -> TabAlign {
    match kind {
        TabKind::Left => TabAlign::Left,
        TabKind::Center => TabAlign::Center,
        TabKind::Right => TabAlign::Right,
        TabKind::Decimal => TabAlign::Decimal,
    }
}

/// The format of a run: what it says, and nothing where it says nothing.
fn run_format(run: &Run, extra: &RunExtra) -> TextFormat {
    let fmt = &run.fmt;
    let under = fmt.underline;
    let through = fmt.strike;
    let case = if extra.caps {
        Some(Case::AllCaps)
    } else if extra.initial_caps {
        Some(Case::InitialCaps)
    } else {
        extra.small_caps.then_some(Case::SmallCaps)
    };
    let position = match fmt.script {
        Script::Super => Some(Position::Superscript),
        Script::Sub => Some(Position::Subscript),
        Script::Normal => None,
    };
    let size =
        fmt.size_px.map(|px| px * POINTS_PER_PX).filter(|points| points.is_finite() && *points > 0.0).map(|points| points.min(MAX_SIZE_POINTS));
    TextFormat {
        font: fmt.family.as_deref().map(str::to_owned),
        size,
        color: fmt.color.map(|color| TextPaint::Colour(Rgb(color.r, color.g, color.b))),
        bold: fmt.bold,
        italic: fmt.italic,
        underline: under.filter(|_| !extra.double_underline),
        double_underline: under.filter(|on| *on && extra.double_underline),
        strike: through.filter(|_| !extra.double_strike),
        double_strike: through.filter(|on| *on && extra.double_strike),
        case,
        position,
        ..TextFormat::default()
    }
}

/// An indent of `px` in inches, `None` for none.
fn inches(px: f64) -> Option<f64> {
    (px != 0.0 && px.is_finite()).then(|| (px / PX_PER_INCH).clamp(-MAX_INCHES, MAX_INCHES))
}

/// Space of `px` in points, `None` for none.
fn space(px: f64) -> Option<f64> {
    (px > 0.0 && px.is_finite()).then(|| (px * POINTS_PER_PX).min(MAX_SPACE_POINTS))
}

/// The format of a paragraph, with what its list says.
fn paragraph_format(para: &Para, extra: &ParaExtra) -> TextFormat {
    let align = para.align.map(|align| {
        let align = match align {
            HtmlAlign::Left => Align::Left,
            HtmlAlign::Center => Align::Center,
            HtmlAlign::Right => Align::Right,
            HtmlAlign::Justify => Align::Justify,
        };
        // CSS names the sides of the page; `HorzAlign` the start and end of a line.
        match (align, extra.rtl) {
            (Align::Left, true) => Align::Right,
            (Align::Right, true) => Align::Left,
            (align, _) => align,
        }
    });
    let room = para.space;
    let (start, end) = if extra.rtl { (room.right, room.left) } else { (room.left, room.right) };
    // `SpLine` below 0 is a share of the size.
    let line = room.line.map(|share| -share * 100.0).filter(|p| p.is_finite() && *p > 0.0).map(|p| LineSpacing::Percent(p.min(MAX_PERCENT)));
    let mut format = TextFormat {
        align,
        direction: extra.rtl.then_some(Direction::RightToLeft),
        ind_left: inches(start),
        ind_right: inches(end),
        ind_first: inches(room.first),
        space_before: space(room.before),
        space_after: space(room.after),
        line,
        ..TextFormat::default()
    };
    match &extra.list {
        Some(ListMark::Signed) => format.bullet = Some(0),
        Some(ListMark::Own { bullet, sign, size, first }) => {
            format.bullet = Some(*bullet);
            // The menu's mark comes with no sign: none is given, since formatting takes no empty one.
            format.bullet_chars = (!sign.trim().is_empty()).then(|| sign.clone());
            format.bullet_size =
                size.map(
                    |(amount, points)| {
                        if points { BulletSize::Points(amount.min(MAX_SPACE_POINTS)) } else { BulletSize::Percent(amount.min(MAX_PERCENT)) }
                    },
                );
            format.ind_first = inches(*first);
        }
        None => {}
    }
    format
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/external/html/rich/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/external/html/rich/kani_proofs.rs"]
mod kani_proofs;
