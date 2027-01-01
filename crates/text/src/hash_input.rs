//! The identity of what a layout is given, bit for bit.
//!
//! The renderer keeps its layouts in a table keyed by the input itself: [`hash_input`] places a key there and [`same_input`] tells two
//! inputs apart. A number is taken by its bits, so -0 is not 0 and a number that is none equals itself, and a name by its bytes. Every
//! struct is taken apart field by field, once for both, so a field that is added does not compile until it is hashed and compared.

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use crate::model::{BlockFormat, CharFormat, ParaFormat, Rgba, Run, TabStop};

/// A character format's fields: its names, its numbers, its choices, its lines and its colour.
type CharParts<'a> = ([&'a str; 5], [u64; 5], [u8; 3], [bool; 4], Rgba);

/// A paragraph format's fields: its names, its choices, its numbers and its tab stops.
type ParaParts<'a> = ([&'a str; 2], [u8; 3], [u64; 8], &'a [TabStop]);

/// A block format's fields: its numbers, its choices, its background and its height.
type BlockParts = ([u64; 5], [u8; 5], Option<(Rgba, u64)>, Option<u64>);

/// Feeds `runs` and `block`, all that [`lay_out`](crate::lay_out) is given but the width and the faces, into `state`.
pub fn hash_input<H: Hasher>(runs: &[Run], block: &BlockFormat, state: &mut H) {
    state.write_usize(runs.len());
    for Run { text, char, para } in runs {
        text.hash(state);
        char_parts(char).hash(state);
        hash_para(para, state);
    }
    block_parts(block).hash(state);
}

/// Whether two inputs of [`lay_out`](crate::lay_out), each its runs and its block, are the same: what [`hash_input`] is fed is equal, part
/// by part.
pub fn same_input((runs, block): (&[Run], &BlockFormat), (others, other_block): (&[Run], &BlockFormat)) -> bool {
    runs.len() == others.len() && runs.iter().zip(others).all(|(run, other)| same_run(run, other)) && block_parts(block) == block_parts(other_block)
}

fn same_run(run: &Run, other: &Run) -> bool {
    let Run { text, char, para } = run;
    let Run { text: other_text, char: other_char, para: other_para } = other;
    text == other_text && same_char(char, other_char) && same_para(para, other_para)
}

fn same_char(format: &Arc<CharFormat>, other: &Arc<CharFormat>) -> bool {
    Arc::ptr_eq(format, other) || char_parts(format) == char_parts(other)
}

fn same_para(format: &Arc<ParaFormat>, other: &Arc<ParaFormat>) -> bool {
    if Arc::ptr_eq(format, other) {
        return true;
    }
    let (names, choices, numbers, tabs) = para_parts(format);
    let (other_names, other_choices, other_numbers, other_tabs) = para_parts(other);
    (names, choices, numbers) == (other_names, other_choices, other_numbers) && tabs.iter().map(tab_parts).eq(other_tabs.iter().map(tab_parts))
}

fn hash_para<H: Hasher>(format: &ParaFormat, state: &mut H) {
    let (names, choices, numbers, tabs) = para_parts(format);
    (names, choices, numbers).hash(state);
    state.write_usize(tabs.len());
    for tab in tabs {
        tab_parts(tab).hash(state);
    }
}

fn char_parts(format: &CharFormat) -> CharParts<'_> {
    let CharFormat {
        font,
        asian_font,
        complex_font,
        size,
        complex_size,
        style,
        case,
        pos,
        scale,
        letterspace,
        color,
        transparency,
        double_underline,
        overline,
        strikethrough,
        double_strikethrough,
        lang,
        line_lang,
    } = format;
    (
        [font, asian_font, complex_font, lang, line_lang.unwrap_or_default()],
        bits([*size, *complex_size, *scale, *letterspace, *transparency]),
        [*style, *case, *pos],
        [*double_underline, *overline, *strikethrough, *double_strikethrough],
        *color,
    )
}

fn para_parts(format: &ParaFormat) -> ParaParts<'_> {
    let ParaFormat {
        bullet,
        bullet_font,
        bullet_size,
        bullet_string,
        flags,
        halign,
        ind_first,
        ind_left,
        ind_right,
        sp_after,
        sp_before,
        sp_line,
        text_pos_after_bullet,
        tabs,
    } = format;
    let numbers = bits([*bullet_size, *ind_first, *ind_left, *ind_right, *sp_after, *sp_before, *sp_line, *text_pos_after_bullet]);
    ([bullet_font, bullet_string], [*bullet, *flags, *halign], numbers, tabs)
}

fn tab_parts(tab: &TabStop) -> (u64, u8) {
    let TabStop { position, alignment } = tab;
    (position.to_bits(), *alignment)
}

fn block_parts(block: &BlockFormat) -> BlockParts {
    let BlockFormat {
        left_margin,
        right_margin,
        top_margin,
        bottom_margin,
        vertical_align,
        text_direction,
        default_tab_stop,
        background,
        height,
        handwritten,
        whole_words,
        font_lines,
    } = block;
    (
        bits([*left_margin, *right_margin, *top_margin, *bottom_margin, *default_tab_stop]),
        [*vertical_align, *text_direction, u8::from(*handwritten), u8::from(*whole_words), u8::from(*font_lines)],
        background.map(|(colour, transparency)| (colour, transparency.to_bits())),
        height.map(f64::to_bits),
    )
}

/// The numbers as they are told apart: by their bits.
fn bits<const N: usize>(numbers: [f64; N]) -> [u64; N] {
    numbers.map(f64::to_bits)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/text/src/hash_input/tests.rs"]
mod tests;
