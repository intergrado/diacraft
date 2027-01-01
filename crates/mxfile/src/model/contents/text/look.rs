//! What the text's look is, by the style: row 0 of `Character` and of `Paragraph`.

use std::sync::Arc;

use super::CharKey;
use crate::PaperScale;
use crate::html::{self, Script};
use crate::model::figures::fill::{transparency, with_alpha};
use crate::style::{Colour, HAlign, Paints, Style};

/// What the text's look is, by the style: row 0 of `Character` and of `Paragraph`.
pub(super) struct Look {
    pub(super) base: CharKey,
    /// The scale of the page, which the sizes of the runs and the lengths of the paragraphs go through.
    pub(super) paper: PaperScale,
    /// The transparency of a colour a run gives: `textOpacity`, with no colour's own opacity. `opacity` thins the fill and the line and not the letters.
    run_trans: f64,
    pub(super) align: u8,
    /// The `Flags` of a paragraph the style gives: 1 for right to left (`textDirection=rtl`, S-R40), else 0.
    pub(super) flags: u8,
}

impl Look {
    /// The look the style gives on a page of the scale `paper`: a style that names no family has the default one, a size is held to 1 to 500 px on paper, a
    /// colour that is none is black.
    pub(super) fn of(style: &Style, paints: &Paints, paper: PaperScale) -> Look {
        let font = html::first_family(style.font_family()).unwrap_or_else(|| Arc::from("Arial"));
        let colour = paints.font.unwrap_or(Colour::BLACK);
        let own = transparency(style.text_opacity() * 100.0, 100.0);
        let f = style.font_style();
        let bits = u8::from(f.bold) | (u8::from(f.italic) << 1) | (u8::from(f.underline) << 2);
        let base = CharKey {
            font,
            size: paper.inches(style.font_size(paper)).to_bits(),
            bits,
            strike: f.strike,
            pos: 0,
            rgb: [colour.r, colour.g, colour.b],
            trans: with_alpha(own, colour.a).to_bits(),
        };
        Look { base, paper, run_trans: own, align: halign(style.align()), flags: style.text_direction().flags() }
    }

    /// The format of a run: the cell's own with what the run says over it.
    pub(super) fn run(&self, fmt: &html::RunFmt) -> CharKey {
        let base = &self.base;
        let flag = |bit: u8, v: Option<bool>| match v {
            Some(true) => bit,
            Some(false) => 0,
            None => base.bits & bit,
        };
        // A size of 0 stays 0: the scale of the page gives no size of its own to letters that have none.
        let size = fmt.size_px.map_or(base.size, |px| if px > 0.0 { self.paper.inches(self.paper.letters(px)).to_bits() } else { 0.0_f64.to_bits() });
        CharKey {
            font: fmt.family.clone().unwrap_or_else(|| Arc::clone(&base.font)),
            size,
            bits: flag(1, fmt.bold) | flag(2, fmt.italic) | flag(4, fmt.underline),
            strike: fmt.strike.unwrap_or(base.strike),
            pos: match fmt.script {
                Script::Normal => 0,
                Script::Super => 1,
                Script::Sub => 2,
            },
            rgb: fmt.color.map_or(base.rgb, |c| [c.r, c.g, c.b]),
            trans: fmt.color.map_or(base.trans, |c| with_alpha(self.run_trans, c.a).to_bits()),
        }
    }
}

fn halign(a: HAlign) -> u8 {
    match a {
        HAlign::Left => 0,
        HAlign::Center => 1,
        HAlign::Right => 2,
    }
}
