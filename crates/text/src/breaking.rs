//! Cutting a paragraph into lines.
//!
//! Greedy, a line at a time, in logical order: a line takes clusters until the next would run past the measure, then breaks at the
//! last place the runs' languages allow, and inside the word if there is none, or behind the word where words stay whole
//! ([`Places`]). Spaces at the end of a line stay on it and don't count, neither in the line's width nor
//! in whether a break fits: a line that fits without them keeps its last word. A forced break (U+2028) ends a line and starts the next
//! with no first-line indent. The measure may be zero or negative: each line then takes one cluster, or one word, and the
//! loop still ends.
//!
//! Every cluster is looked at once, or twice where a line is cut short of where the scan reached, so the work is linear in the
//! paragraph. Tab widths depend on where the pen is, so they are worked out here and kept for placing.

mod places;

pub use places::ends_lines_beside_ideograph;

pub(crate) use places::Places;

use crate::formats::TabAlign;
use crate::prepare::Kind;
use crate::shape::{Cluster, Shaped};

/// Rounding slack when comparing a width with the measure, in inches.
pub(crate) const EPS: f64 = 1e-9;

/// One line of a paragraph, as cluster indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LineSpan {
    pub start: usize,
    /// The end of what is drawn: the clusters `start..end`, with the trailing spaces taken off.
    pub end: usize,
    /// The end including the trailing spaces, before the break that ended the line.
    pub full_end: usize,
    /// Where the next line starts.
    pub next: usize,
    /// The line was ended by a forced break, not by running out of room or text.
    pub forced: bool,
    /// The line was cut at a soft hyphen, which draws its hyphen.
    pub hyphen: bool,
}

/// Where lines start and how long they may be. `x` is where the line's text starts, measured from the text area's near edge (its left edge, or its right
/// edge in a right-to-left paragraph, which is laid out as the mirror image: `place.rs`), which is where tab stops are measured from; `avail` is how much
/// room it has.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Measure {
    pub first_x: f64,
    pub first_avail: f64,
    pub rest_x: f64,
    pub rest_avail: f64,
}

/// The tab stops of a paragraph.
#[derive(Clone, Copy)]
pub(crate) struct Tabs<'a> {
    pub stops: &'a [(f64, TabAlign)],
    pub default: f64,
}

impl LineSpan {
    /// Whether the line is the last of its paragraph of `clusters` clusters, which ends in a line feed or with the text.
    pub fn is_last(&self, clusters: usize) -> bool {
        !self.forced && self.next >= clusters
    }
}

/// The stop a tab at pen `pen` goes to in a line whose right edge is at `edge`: the first custom stop past the pen, else the next default step, and
/// how text sits on it. A custom stop past the edge is not used. `None` when there is no stop at all, which is a default step of 0 and no custom stop.
fn next_stop(pen: f64, edge: f64, tabs: &Tabs<'_>) -> Option<(f64, TabAlign)> {
    let custom = tabs.stops.iter().find(|s| s.0 > pen + EPS).copied().filter(|s| s.0 <= edge + EPS);
    // A custom stop ahead of the pen is the stop, however near a default step is; the steps apply past the last custom stop.
    custom.or(next_step(pen, tabs.default).map(|d| (d, TabAlign::Left)))
}

/// The first whole multiple of `step` past `pen`, or `None` for a step of 0 or less, which makes none.
pub(crate) fn next_step(pen: f64, step: f64) -> Option<f64> {
    (step.is_finite() && step > EPS).then(|| (((pen + EPS) / step).floor() + 1.0) * step)
}

/// The width of the text after the tab at `i`, up to the next tab or forced break, and its width before its first full stop.
fn segment_after(shaped: &Shaped, i: usize) -> (f64, f64) {
    let mut width = 0.0;
    let mut dot = None;
    for c in shaped.clusters.iter().skip(i + 1) {
        crate::work::cluster_step();
        if matches!(c.kind, Kind::Tab | Kind::SoftBreak) {
            break;
        }
        if dot.is_none() && shaped.text.get(c.byte..).is_some_and(|t| t.starts_with('.')) {
            dot = Some(width);
        }
        width += c.adv;
    }
    (width, dot.unwrap_or(width))
}

/// How far a tab at cluster `i` moves the pen from `pen` in a line whose right edge is at `edge`: to its stop, with the text after it aligned as the stop says,
/// and never backwards. Text that a centred or decimal stop would push past the edge is moved left until it ends there. With no stop to go to it is one space.
///
/// The second value says that the text behind a centred, right or decimal stop is wider than all the room from the pen to the edge.
pub(crate) fn tab_advance(shaped: &Shaped, i: usize, pen: f64, edge: f64, tabs: &Tabs<'_>) -> (f64, bool) {
    let space = shaped.clusters.get(i).map_or(0.0, |c| c.adv);
    let Some((pos, align)) = next_stop(pen, edge, tabs) else { return (space, false) };
    let (width, dot) = segment_after(shaped, i);
    let start = match align {
        TabAlign::Left => pos,
        TabAlign::Centre => (pos - width / 2.0).min(edge - width),
        TabAlign::Right => pos - width,
        TabAlign::Decimal => (pos - dot).min(edge - width),
    };
    let crowded = align != TabAlign::Left && width > edge - pen + EPS;
    ((start - pen).max(0.0), crowded)
}

/// Whether a cluster neither draws nor takes room, such as U+00AD inside a line, U+200B and a direction mark.
pub(crate) fn is_nothing(c: &Cluster) -> bool {
    c.blank && c.adv == 0.0
}

/// The soft hyphen before cluster `i`, when there is one: a line that is cut there draws its mark where it has the room.
fn soft_hyphen_before(shaped: &Shaped, i: usize) -> Option<&Cluster> {
    i.checked_sub(1).and_then(|before| shaped.clusters.get(before)).filter(|c| c.kind == Kind::SoftHyphen)
}

/// How wide a line is that is cut before cluster `i`, where the clusters on it reach `x`, and `trimmed` without the spaces at its end: a break after a soft hyphen draws a
/// hyphen, which has to fit as well.
pub(crate) fn cut_width(shaped: &Shaped, i: usize, x: f64, trimmed: f64) -> f64 {
    soft_hyphen_before(shaped, i).map_or(trimmed, |c| x + c.hyphen)
}

/// Where the line of the clusters `start..full_end` ends without the spaces at its end, which are not counted, whatever shows nothing beside them.
fn without_spaces(clusters: &[Cluster], start: usize, full_end: usize) -> usize {
    let mut end = full_end;
    for i in (start..full_end).rev() {
        match clusters.get(i) {
            Some(c) if c.space => end = i,
            Some(c) if is_nothing(c) => {}
            _ => break,
        }
    }
    end
}

/// Fit one line starting at cluster `start`, whose room begins at `x0` and is `avail` wide. `font_lines` is a text that keeps another program's layout.
fn fit_line(
    shaped: &Shaped,
    places: &Places,
    start: usize,
    (x0, avail): (f64, f64),
    tabs: &Tabs<'_>,
    tab_adv: &mut [f64],
    font_lines: bool,
) -> LineSpan {
    let n = shaped.clusters.len();
    let mut x = 0.0;
    // `x` without the spaces it ends with: how wide the line would be if it broke here, since those spaces stay on it uncounted.
    let mut trimmed = 0.0;
    // The last place between two words the line may end at, and the last one inside a word.
    let (mut between, mut inside): (Option<usize>, Option<usize>) = (None, None);
    // Whether the line holds more than clusters that are nothing. Before that a cut would leave a line for them alone.
    let mut filled = false;
    // How many clusters the line holds that are something. A space behind a letter that is wider than the room by itself takes a line of its own.
    let mut held = 0usize;
    // Whether the line holds a tab that already stands past its room: whatever follows it, a space too, goes to the next line.
    let mut past = false;
    let mut i = start;
    let (full_end, next, forced, overflowed) = loop {
        let Some(c) = shaped.clusters.get(i) else { break (n, n, false, false) };
        crate::work::cluster_step();
        if c.kind == Kind::SoftBreak {
            break (i, i + 1, true, false);
        }
        if filled && (places.between(i) || places.inside(i)) {
            if cut_width(shaped, i, x, trimmed) <= avail + EPS {
                if places.between(i) {
                    between = Some(i);
                } else {
                    inside = Some(i);
                }
            } else if places.whole_words() && between.or(inside).is_none() {
                // A line that is one whole word, wider than its room, ends at the first place behind it.
                break (i, i, false, true);
            }
        }
        let w = if c.kind == Kind::Tab {
            let (a, crowded) = tab_advance(shaped, i, x0 + x, x0 + avail, tabs);
            if let Some(slot) = tab_adv.get_mut(i) {
                *slot = a;
            }
            // A stop that moves its text left has no room for all of it beside the words: the line ends before the tab.
            if crowded && between == Some(i) {
                break (i, i, false, true);
            }
            a
        } else {
            c.adv
        };
        if !(font_lines || places.whole_words() || past) && c.space && held == 1 && trimmed > avail + EPS {
            break (i, i, false, true);
        }
        if (!c.space || past) && !is_nothing(c) && filled && x + w > avail + EPS {
            // A whole word that has the line to itself goes on past the room.
            if let Some(at) = between.or(inside).or((!places.whole_words()).then_some(i)) {
                break (at, at, false, true);
            }
        }
        x += w;
        if !is_nothing(c) {
            past = c.kind == Kind::Tab && x > avail + EPS;
            filled = true;
            held += 1;
            if !c.space {
                trimmed = x;
            }
        }
        i += 1;
    };
    // A cut inside a word may land after a soft hyphen that had no room for its mark.
    let hyphen = overflowed && between.or(inside) == Some(full_end) && soft_hyphen_before(shaped, full_end).is_some();
    let end = if hyphen { full_end } else { without_spaces(&shaped.clusters, start, full_end) };
    LineSpan { start, end, full_end, next: next.max(start + 1).min(n.max(start + 1)), forced, hyphen }
}

/// Cut a paragraph into lines, at most `max_lines` of them, filling `tab_adv` (one entry for each cluster) with the width of
/// every tab.
pub(crate) fn break_lines(
    shaped: &Shaped,
    places: &Places,
    measure: &Measure,
    tabs: &Tabs<'_>,
    tab_adv: &mut [f64],
    max_lines: usize,
    font_lines: bool,
) -> Vec<LineSpan> {
    let n = shaped.clusters.len();
    if n == 0 {
        return vec![LineSpan { start: 0, end: 0, full_end: 0, next: 0, forced: false, hyphen: false }];
    }
    let mut spans = Vec::new();
    let mut start = 0;
    while start < n && spans.len() < max_lines {
        let room = if start == 0 { (measure.first_x, measure.first_avail) } else { (measure.rest_x, measure.rest_avail) };
        let span = fit_line(shaped, places, start, room, tabs, tab_adv, font_lines);
        start = span.next;
        spans.push(span);
        // A forced break at the very end opens an empty last line: a break moves the text to a new line.
        if span.forced && span.next >= n && spans.len() < max_lines {
            spans.push(LineSpan { start: n, end: n, full_end: n, next: n, forced: false, hyphen: false });
        }
    }
    spans
}
