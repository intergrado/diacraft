//! The words shapes show, as lines on the page, each with the box of its letters.

use std::sync::{Arc, LazyLock};

use diacraft_fonts::FontDb;
use diacraft_render::{Line, Renderer, ShapeText};
use kurbo::Point;

use crate::edit::geom::{P, bounds_of};
use crate::edit::scene::{Item, MAX_SAID, Scene};

/// How high a capital stands over the baseline, in ems.
const CAPITAL: f64 = 0.7;

/// The faces the words are measured in: the ones every build has, so that a tile is the same on every machine.
static FACES: LazyLock<Arc<FontDb>> = LazyLock::new(|| Arc::new(FontDb::bundled()));

/// One line of the words a shape shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Said {
    /// Its letters, after a dot where the line has a bullet.
    pub(super) text: String,
    /// The box round its capitals, lower left and upper right, in page inches.
    pub(super) lo: P,
    pub(super) hi: P,
    /// An em, in page inches.
    pub(super) size: f64,
    /// How far the line is turned, in radians counterclockwise.
    pub(super) angle: f64,
    pub(super) strong: bool,
    pub(super) underlined: bool,
}

/// The faces the words of a tile are measured in.
pub(super) fn faces() -> &'static Arc<FontDb> {
    &FACES
}

/// What `item` says, all of it; `None` for a shape that says nothing, and for one that says more than a tile lays out.
pub(super) fn whole_words(item: &Item) -> Option<&str> {
    item.said.as_deref().filter(|words| words.chars().count() <= MAX_SAID)
}

/// The lines of words the `shapes` of `scene`'s page show, in order: words that run down the page are left out. **A shape that says more than [`MAX_SAID`] characters is not laid out**,
/// whatever its file holds: its block of words stands for them, as one line with no letters.
pub(super) fn said_by<'a>(scene: &Scene, shapes: impl Iterator<Item = &'a Item>) -> Vec<Said> {
    let mut renderer = Renderer::with_shared_fonts(Arc::clone(faces()));
    let mut said = Vec::new();
    for item in shapes {
        if whole_words(item).is_none() {
            said.extend(item.text_blocks.first().and_then(bounds_of).map(|(lo, hi)| Said { lo, hi, ..Said::default() }));
        } else if let Some(text) = renderer.shape_text(scene.document(), scene.page, item.id) {
            let letters: Vec<char> = text.runs.iter().flat_map(|run| run.text.chars()).collect();
            said.extend(text.laid.lines.iter().filter_map(|line| said_in(&text, line, &letters)));
        }
    }
    said
}

/// The line `line` of `text`, whose characters are `letters`: `None` for one with nothing to read, a column of letters and a mirrored line.
fn said_in(text: &ShapeText, line: &Line, letters: &[char]) -> Option<Said> {
    let [a, b, c, d, ..] = text.to_paper.as_coeffs();
    let turned = b.atan2(a);
    if line.vertical || a * d - b * c <= 0.0 || !turned.is_finite() {
        return None;
    }
    let words: String = letters.get(line.chars.clone())?.iter().collect();
    let words = words.trim();
    if words.is_empty() {
        return None;
    }
    // The format of the line is that of its first character.
    let mut before = 0_usize;
    let run = text.runs.iter().find(|run| {
        before = before.saturating_add(run.text.chars().count());
        before > line.chars.start
    })?;
    let size = run.char.size;
    let dot = line.bullet.as_ref().and_then(|bullet| bullet.glyphs.first()).map(|glyph| glyph.x);
    let (left, right) = (dot.map_or(line.x, |x| x.min(line.x)), line.x + line.width);
    let corners = [(left, line.baseline), (right, line.baseline), (left, line.baseline + CAPITAL * size), (right, line.baseline + CAPITAL * size)]
        .map(|(x, y)| {
            let p = text.to_paper * Point::new(x, y);
            (p.x, p.y)
        });
    let (lo, hi) = bounds_of(&corners)?;
    let measured = size.is_finite() && size > 0.0 && corners.iter().all(|p| p.0.is_finite() && p.1.is_finite()) && right > left;
    measured.then(|| Said {
        text: if dot.is_some() { format!("\u{2022}  {words}") } else { words.to_owned() },
        lo,
        hi,
        size,
        angle: turned,
        strong: run.char.style & 1 != 0,
        underlined: run.char.style & 4 != 0,
    })
}
