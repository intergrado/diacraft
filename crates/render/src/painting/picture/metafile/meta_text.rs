//! Room, glyph lookup, placement and painting of a metafile's text items.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use diacraft_fonts::{AsianLetters, Cover, Face, FontStyle, LetterSet, Resolved, ShapeParams, letter_set};
use diacraft_metafile as mf;
use kurbo::{Affine, BezPath, Point};

use crate::frames::limits::WORK_PER_GLYPH;
use crate::painting::target::Target;

use super::{Drawing, EMBOLDEN, Frame, MAX_GLYPHS_PER_PICTURE, TextInk, leaning, rgba};

/// One character of a metafile's text as glyphs of one face: its own glyph, or those a letter is built from.
pub(super) struct Letter {
    /// The face, with what is made up for it.
    pub own: Resolved,
    /// Each glyph and its place from the character's origin, in font units, y up.
    glyphs: Vec<(u32, f64, f64)>,
    /// The character's advance, in font units.
    pub advance: f64,
}

impl Letter {
    /// `c` in the face of `own`, which has it or builds it: the shaper places the parts of a letter that is built.
    pub(super) fn of(own: Resolved, c: char) -> Letter {
        let face = &own.face;
        if face.draws(c) {
            let gid = face.glyph_for(c);
            let advance = face.advance(gid);
            return Letter { own, glyphs: vec![(gid, 0.0, 0.0)], advance };
        }
        let mut pen = 0.0;
        let glyphs = face
            .shape(c.encode_utf8(&mut [0; 4]), &ShapeParams::default())
            .iter()
            .map(|g| {
                let place = (g.gid, pen + f64::from(g.x_offset), f64::from(g.y_offset));
                pen += f64::from(g.x_advance);
                place
            })
            .collect();
        Letter { own, glyphs, advance: pen }
    }
}

impl<T: Target> Frame<'_, '_, '_, T> {
    /// The text's own face, with what is made up for it, and its characters; `None` when the text is not drawn.
    pub(super) fn text_room(&mut self, t: &mf::TextItem, drawing: &mut Drawing, who: &dyn Fn() -> String) -> Option<(Resolved, Vec<char>)> {
        if self.limits.text_time.is_some_and(|limit| self.text_time > limit) {
            drawing.report.note(mf::Detail::CapReached, || "the time for text ran out".to_owned());
            return None;
        }
        let symbol_missing = t.font.symbol && !self.fonts.has_family(&t.font.family);
        if symbol_missing {
            drawing.report.note(mf::Detail::FontMissing, || format!("a symbol font, {}", t.font.family));
            return None;
        }
        let resolved = self.fonts.resolve(&t.font.family, FontStyle { bold: t.font.bold, italic: t.font.italic });
        if resolved.face.is_null() {
            return None;
        }
        let chars: Vec<char> = t.text.chars().collect();
        if drawing.glyphs.saturating_add(chars.len()) > MAX_GLYPHS_PER_PICTURE {
            drawing.report.note(mf::Detail::CapReached, || "the glyphs of a metafile picture".to_owned());
            return None;
        }
        // The characters of a frame are counted for every picture on it, as the text of shapes is.
        if self.text_chars.saturating_add(chars.len()) > self.limits.max_text_chars {
            drawing.report.note(mf::Detail::CapReached, || "the characters of text a frame lays out".to_owned());
            return None;
        }
        // The glyphs are work, counted before they are painted.
        if !self.charge((chars.len() as u64).saturating_mul(WORK_PER_GLYPH), who) {
            return None;
        }
        self.text_chars += chars.len();
        drawing.glyphs += chars.len();
        Some((resolved, chars))
    }

    pub(super) fn glyphs_of(
        &self,
        own: &Resolved,
        font: &mf::Font,
        chars: &[char],
        started: Duration,
        drawing: &mut Drawing,
    ) -> Vec<Option<Arc<Letter>>> {
        let mut found: HashMap<char, Option<Arc<Letter>>> = HashMap::new();
        let common = self.faces_of_letters(own, font, chars);
        // Finding a face for letters the family lacks searches the database: the clock is looked at as it goes, and what is not found in time
        // is not drawn.
        let mut glyphs: Vec<Option<Arc<Letter>>> = Vec::with_capacity(chars.len());
        let mut out_of_time = false;
        for (i, c) in chars.iter().enumerate() {
            if !out_of_time
                && i % 256 == 255
                && self.limits.text_time.is_some_and(|limit| self.text_time.saturating_add(self.clock.since(started)) > limit)
            {
                out_of_time = true;
                drawing.report.note(mf::Detail::CapReached, || "the time for text ran out while letters were looked for".to_owned());
            }
            glyphs.push(if c.is_control() || out_of_time { None } else { self.meta_glyph(own, font, *c, &common, &mut found) });
        }
        glyphs
    }

    /// For each set of Asian letters of `chars` that the text's face lacks, one face that has them all, where there is one.
    fn faces_of_letters(&self, own: &Resolved, font: &mf::Font, chars: &[char]) -> Vec<(LetterSet, Face)> {
        let mut letters = AsianLetters::default();
        for c in chars.iter().filter(|c| letter_set(**c).is_some() && !own.face.draws(**c) && !own.face.builds(&[**c])) {
            letters.add(*c);
        }
        let style = FontStyle { bold: font.bold, italic: font.italic };
        let sets = [LetterSet::Han, LetterSet::Hangul].into_iter();
        sets.filter_map(|set| match self.fonts.covering_letters(&letters.sorted(set), style) {
            Cover::Found(face) => Some((set, face)),
            Cover::Missing | Cover::Cut => None,
        })
        .collect()
    }

    pub(super) fn paint_glyphs(&mut self, ink: &TextInk<'_>, drawing: &mut Drawing) {
        if let Some(bg) = ink.t.background {
            self.meta_fill(&band(ink, -ink.descent, ink.ascent), rgba(bg), drawing);
        }
        // The letters drawn as their face has them, and those of a face that lacks the bold the text asks for, which are thickened.
        let (mut plain, mut thickened) = (BezPath::new(), BezPath::new());
        for ((g, o), _) in ink.glyphs.iter().zip(ink.origins.iter()).zip(ink.chars.iter()) {
            let Some(letter) = g else { continue };
            let gu = letter.own.face.units_per_em().max(1.0);
            let up = leaning(ink.upright, ink.right, letter.own.synthetic_italic);
            let place = ink.to_paper * Affine::new([ink.right[0] / gu, ink.right[1] / gu, up[0] / gu, up[1] / gu, o[0], o[1]]);
            let into = if letter.own.synthetic_bold { &mut thickened } else { &mut plain };
            for &(gid, x, y) in &letter.glyphs {
                let Some(outline) = self.caches.outline(&letter.own.face, gid) else { continue };
                into.extend((place * Affine::translate((x, y)) * (*outline).clone()).elements().iter().copied());
            }
        }
        if !plain.is_empty() {
            self.meta_fill(&plain, ink.color, drawing);
        }
        if !thickened.is_empty() {
            self.meta_fill(&thickened, ink.color, drawing);
            let width = ink.em * ink.to_paper.determinant().abs().sqrt() * EMBOLDEN;
            self.meta_outline(&thickened, width, ink.color, drawing);
        }
    }

    pub(super) fn paint_rules(&mut self, ink: &TextInk<'_>, drawing: &mut Drawing) {
        // Underline and strike-out are bands the face recommends, or a plain one.
        if ink.t.font.underline {
            let u = ink.face.underline_line(&ink.t.font.family).unwrap_or(diacraft_fonts::Stroke { top: -0.1, thickness: 0.05, middle: false });
            self.meta_fill(&band(ink, u.top - u.thickness, u.top), ink.t.underline_color.map_or(ink.color, rgba), drawing);
        }
        if ink.t.font.strike_out {
            let s = ink.face.strikeout().unwrap_or(diacraft_fonts::Stroke { top: 0.3, thickness: 0.05, middle: false });
            self.meta_fill(&band(ink, s.top - s.thickness, s.top), ink.color, drawing);
        }
    }
}

pub(super) fn origins_of(placement: &mf::Placement, right: [f64; 2], shares: &[f64]) -> Vec<[f64; 2]> {
    match placement {
        mf::Placement::Origins(o) => o.clone(),
        mf::Placement::Flow { origin, h_align } => {
            let total: f64 = shares.iter().sum();
            let k = match h_align {
                mf::HAlign::Left => 0.0,
                mf::HAlign::Center => 0.5,
                mf::HAlign::Right => 1.0,
            };
            let mut x = -total * k;
            shares
                .iter()
                .map(|a| {
                    let p = [origin[0] + right[0] * x, origin[1] + right[1] * x];
                    x += a;
                    p
                })
                .collect()
        }
        mf::Placement::Fitted { origin, end } => {
            let k = stretch(*origin, *end, right, shares.iter().sum());
            let mut x = 0.0;
            shares
                .iter()
                .map(|a| {
                    let p = [origin[0] + right[0] * x * k, origin[1] + right[1] * x * k];
                    x += a;
                    p
                })
                .collect()
        }
    }
}

/// How much the natural distances of a fitted text are stretched so that it ends at `end`: `total` ems of `right` become the way from
/// `origin`. A difference under 3.5% is left alone, as the writer of such a picture leaves it.
fn stretch(origin: [f64; 2], end: [f64; 2], right: [f64; 2], total: f64) -> f64 {
    let natural = right[0].hypot(right[1]) * total;
    let k = (end[0] - origin[0]).hypot(end[1] - origin[1]) / natural;
    if k.is_finite() && (k - 1.0).abs() >= 0.035 { k } else { 1.0 }
}

fn band(ink: &TextInk<'_>, lo: f64, hi: f64) -> BezPath {
    let at = |p: [f64; 2], k: f64| ink.to_paper * Point::new(p[0] + ink.up[0] * k, p[1] + ink.up[1] * k);
    let mut path = BezPath::new();
    path.move_to(at(ink.first, lo));
    path.line_to(at(ink.end, lo));
    path.line_to(at(ink.end, hi));
    path.line_to(at(ink.first, hi));
    path.close_path();
    path
}
