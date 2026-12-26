use diacraft_doc::ThemeEntries;

use crate::theme::{catalogue, color_sets};

/// The fill, line and effect entries of the four styles of each of the four style variants, which every theme has.
const FORMATS: [[[u32; 3]; 4]; 4] = [
    [[2, 1, 1], [5, 1, 1], [1, 1, 1], [6, 2, 1]],
    [[3, 1, 3], [4, 2, 3], [3, 2, 3], [6, 2, 3]],
    [[6, 3, 1], [2, 3, 1], [6, 2, 1], [1, 3, 1]],
    [[2, 1, 4], [5, 1, 4], [1, 1, 5], [6, 1, 5]],
];

/// The font entries of the words of each theme's styles, variant by variant: 3 the dark colour, 4 white and 5 black.
const WORDS: [(&str, [[u32; 4]; 4]); 5] = [
    ("tidepool", [[3, 4, 3, 3], [3, 3, 3, 3], [3, 3, 3, 5], [3, 4, 5, 3]]),
    ("fernwood", [[3, 4, 3, 3], [3, 3, 3, 3], [3, 3, 3, 5], [3, 4, 3, 3]]),
    ("cinderglow", [[3, 3, 4, 3], [3, 4, 3, 3], [3, 3, 3, 5], [3, 4, 5, 3]]),
    ("inkstone", [[3, 4, 3, 3], [3, 3, 3, 3], [3, 3, 3, 4], [3, 5, 3, 3]]),
    ("plumline", [[3, 4, 5, 3], [3, 5, 3, 3], [3, 3, 3, 4], [3, 5, 3, 3]]),
];

/// A variant as the tests compare it: its embellishment, and the fill, line, effect and font entry of each of its styles.
type Picked = (Option<u32>, Vec<[Option<u32>; 4]>);

/// The fill, line, effect and font entry of each style of each variant of `entries`, with the variants' embellishments.
fn picked(entries: &ThemeEntries) -> Vec<Picked> {
    let variant =
        |v: &diacraft_doc::StyleVariant| (v.embellishment, v.styles.iter().map(|s| [s.fill_idx, s.line_idx, s.effect_idx, s.font_idx]).collect());
    entries.style_variants.iter().map(|v| v.as_ref().map_or((None, Vec::new()), variant)).collect()
}

/// What [`picked`] answers for the styles of [`FORMATS`] with these font entries.
fn wanted(words: [[u32; 4]; 4]) -> Vec<Picked> {
    (0..)
        .zip(FORMATS.iter().zip(words))
        .map(|(embellishment, (formats, words))| {
            let styles = formats.iter().zip(words).map(|(&[fill, line, effect], font)| [fill, line, effect, font].map(Some)).collect();
            (Some(embellishment), styles)
        })
        .collect()
}

#[test]
fn the_style_variants_of_each_theme_keep_their_fills_lines_and_effects_and_take_the_words_of_its_table() {
    assert_eq!(catalogue().len(), WORDS.len());
    for (theme, (id, words)) in catalogue().iter().zip(WORDS) {
        assert_eq!(theme.id, id);
        assert_eq!(picked(&theme.def.entries), wanted(words), "{id}");
    }
}

#[test]
fn the_colour_sets_take_the_words_of_fernwood() {
    assert_eq!(color_sets().len(), 24);
    let fernwood = WORDS[1];
    assert_eq!(fernwood.0, "fernwood");
    for set in color_sets() {
        assert_eq!(picked(&set.theme.def.entries), wanted(fernwood.1), "{}", set.id());
    }
}
