//! Letters as SVG `<text>` elements, each letter at the place the layout gave it.
//!
//! **Where the font allows**: an SVG file cannot carry a font the way a PDF does, so `<text>` names the face (family, weight, slant), and every letter has its
//! own x and y, so that a viewer that lacks the face keeps the places the layout gave. The letters are the ones DiaCraft draws, after `Case` and small capitals.
//! A run stands in the order of the text, so what does not is outlines ([`stretches`]): right-to-left letters, whose glyphs are in visual order,
//! and joined scripts beside them, and a letter no face draws.
//! **Letters that are not one glyph each** (a ligature, a letter with marks, a letter the face builds from its base and marks) are written once, at their first
//! glyph. SVG counts the x values by characters, and a viewer that draws several characters as one letter skips the values after the first
//! (SVG 2, 11.2.2 and 11.5); a viewer that does not finds each character at its own glyph, or at its share of the width.
//! **A made-up bold or slant** stays text, asking for `font-weight="700"` or `font-style="italic"` with no stroke or lean of its own,
//! which would double the style in a viewer that has the face.
//! **Where it sits**: the element's frame is the block's: the page's transform, the block's to paper, a flip so that y runs down, and a scale back to output
//! units, in which the font size and each x and y are written; `FontScale` is a horizontal stretch in that transform.

use std::ops::Range;

use diacraft_render::{GenericFamily, TextCluster, TextRun, generic_family};
use diacraft_report::html::escape;
use kurbo::Affine;

use crate::num::{coord, hex, matrix, num, opacity};
use crate::target::SvgTarget;

/// The most glyphs one run may hold to be written as text; the walk budgets glyphs far lower, so this is a second wall.
const MAX_RUN_GLYPHS: usize = 100_000;

/// The CSS generic family to fall back on when the viewer lacks the face.
fn generic(family: &str) -> &'static str {
    match generic_family(family) {
        GenericFamily::Monospace => "monospace",
        GenericFamily::Serif => "serif",
        GenericFamily::SansSerif => "sans-serif",
    }
}

/// A CSS string of `family`, in single quotes, with a backslash before `'` and `\` and no control characters.
fn css_string(family: &str) -> String {
    let mut s = String::with_capacity(family.len().saturating_add(2));
    s.push('\'');
    for c in family.chars() {
        if c.is_control() {
            continue;
        }
        if matches!(c, '\'' | '\\') {
            s.push('\\');
        }
        s.push(c);
    }
    s.push('\'');
    s
}

/// The stretches of `run` that are text. A run of one glyph for each letter, in the order of the text, is text whole. In any other the letters that read right to left
/// and those of joined scripts are outlines, as are letters no face draws, and the rest is text.
pub(crate) fn stretches(run: &TextRun<'_>) -> Vec<Range<usize>> {
    if run.by_hand || run.face.family().is_empty() {
        return Vec::new();
    }
    let joins = |before: &TextCluster<'_>, cluster: &TextCluster<'_>| cluster.follows(before);
    let whole = run.whole();
    if run.stretches(|cluster| cluster.is_drawn() && cluster.is_one_letter(), joins) == whole {
        return whole;
    }
    run.stretches(|cluster| cluster.is_drawn() && !cluster.is_rtl() && !cluster.is_joined(), joins)
}

/// The letters of `run` with the place of each in the block's frame, or `None` when a letter is not drawn or does not stand in the order of the text.
fn letters(run: &TextRun<'_>) -> Option<(String, Vec<(f64, f64)>)> {
    let mut letters = String::with_capacity(run.glyphs.len());
    let mut places = Vec::with_capacity(run.glyphs.len());
    let mut before: Option<TextCluster<'_>> = None;
    for cluster in run.clusters() {
        let count = cluster.letters().count();
        if count == 0 || !cluster.is_drawn() || before.is_some_and(|before| !cluster.follows(&before)) {
            return None;
        }
        let y = cluster.glyphs().first()?.y;
        places.extend(cluster.letter_places(count).map(|x| (x, y)));
        // A tab or a line break stands as a space: the glyph's own x places what follows.
        letters.extend(cluster.letters().map(|c| if c.is_control() { ' ' } else { c }));
        before = Some(cluster);
    }
    Some((letters, places))
}

/// Writes `run` as a `<text>` element; `false` and nothing written when its letters cannot be.
pub(crate) fn write_run(target: &mut SvgTarget, run: &TextRun<'_>) -> bool {
    let family = run.face.family();
    if family.is_empty() || run.glyphs.is_empty() || run.glyphs.len() > MAX_RUN_GLYPHS {
        return false;
    }
    if !(run.embolden.is_finite() && run.embolden >= 0.0 && run.slant.is_finite()) {
        return false;
    }
    let color = run.color;
    // The letters DiaCraft draws, so the element shows "NASA Plan" and not the stored "NASA plan".
    let Some((letters, places)) = letters(run) else {
        return false;
    };
    if letters.chars().all(|c| c == ' ') {
        // Nothing to see, and nothing to select that a reader would miss.
        return true;
    }
    let k = target.scale();
    if !(k.is_finite() && k > 0.0 && run.x_scale.is_finite() && run.x_scale > 0.0) {
        return false;
    }
    // The element's frame: x right in output units over the stretch, y down in output units; the block's frame is x right and y up in
    // inches. `to_local` takes the element's frame to the block's.
    let to_local = Affine::new([run.x_scale / k, 0.0, 0.0, -1.0 / k, 0.0, 0.0]);
    let m = target.to_px_matrix() * run.to_paper * to_local;
    let coeffs = m.as_coeffs();
    if !coeffs.iter().all(|c| c.is_finite() && c.abs() < 1.0e9) {
        return false;
    }
    let xs: Vec<String> = places.iter().map(|(x, _)| coord(x * k / run.x_scale)).collect();
    // A y for every letter, on purpose where the values are all equal: a program that moves the text by writing the lists again may read a missing `y` as 0.
    let ys: Vec<String> = places.iter().map(|(_, y)| coord(-y * k)).collect();
    let mut s = format!(
        "<text transform=\"{}\" font-family=\"{}, {}\" font-size=\"{}\"",
        matrix(coeffs),
        escape(&css_string(family)),
        generic(family),
        num(run.size * k, 4)
    );
    let (bold, slanted) = (run.embolden > 0.0, run.slant != 0.0);
    if bold {
        s.push_str(" font-weight=\"700\"");
    } else if run.face.weight() != 400 {
        s.push_str(&format!(" font-weight=\"{}\"", run.face.weight()));
    }
    if slanted || run.face.is_italic() {
        s.push_str(" font-style=\"italic\"");
    }
    s.push_str(&format!(" fill=\"{}\"", hex(color)));
    if let Some(o) = opacity(color.a) {
        s.push_str(&format!(" fill-opacity=\"{o}\""));
    }
    s.push_str(&format!(" x=\"{}\" y=\"{}\" xml:space=\"preserve\">{}</text>\n", xs.join(" "), ys.join(" "), escape(&letters)));
    target.put(&s);
    true
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/svg/src/text/tests.rs"]
mod tests;
