//! Words that stay whole (`BlockFormat::whole_words`): a word longer than the block stands out of it, and the other words wrap at the widest one, over all the
//! paragraphs of the text. Every letter advances 0.1 inch and no block has a margin, so a block 0.5 inch wide has room for five letters.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, Laid, Line, ParaFormat, lay_out};
use proptest::prelude::*;

use crate::{cf, close, db, glyph_count, lay_text, left, line_text};

/// Letters of the four scripts that set no spaces between words, eight of each.
const NO_SPACES: [(&str, &str); 4] = [("Thai", "กขคงจฉชซ"), ("Lao", "ກຂຄງຈຊຍດ"), ("Khmer", "កខគឃងចឆជ"), ("Burmese", "ကခဂဃငစဆဇ")];
const JAPANESE: &str = "日本語文字列図形";

/// One face in which every letter of these tests advances one em.
fn letters() -> FontDb {
    let mut face = SynthFont::new("Em").ascii(1000).chars("\u{00A0}", 1000).chars("\u{2022}", 1000).chars(JAPANESE, 1000);
    for (_, script) in NO_SPACES {
        face = face.chars(script, 1000);
    }
    db(&[face])
}

fn tenth() -> CharFormat {
    CharFormat { size: 0.1, complex_size: 0.1, ..cf("Em", 0.0) }
}

fn block(whole_words: bool) -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(2.0), whole_words, ..BlockFormat::default() }
}

/// `text` in a block `width` wide, its words whole or not.
fn lay(text: &str, para: &ParaFormat, width: f64, whole_words: bool) -> Laid {
    lay_text(&letters(), text, &tenth(), para, &block(whole_words), Some(width))
}

fn lines(text: &str, laid: &Laid) -> Vec<String> {
    laid.lines.iter().map(|l| line_text(text, l).trim_end().to_owned()).collect()
}

/// The lines of `text` in a block of five letters whose words stay whole.
fn whole(text: &str) -> Vec<String> {
    lines(text, &lay(text, &left(), 0.5, true))
}

/// The same with a word cut where it does not fit.
fn cut(text: &str) -> Vec<String> {
    lines(text, &lay(text, &left(), 0.5, false))
}

#[test]
fn the_other_words_wrap_at_the_longest_word() {
    let text = "aaa bbb cccccccccc";
    assert_eq!(whole(text), ["aaa bbb", "cccccccccc"]);
    assert_eq!(cut(text), ["aaa", "bbb", "ccccc", "ccccc"]);
    let laid = lay(text, &left(), 0.5, true);
    close(laid.lines[0].width, 0.7);
    close(laid.lines[1].width, 1.0);
    close(laid.size.width, 1.0);
    assert!(laid.overflow, "the long word stands out");
}

#[test]
fn a_block_as_wide_as_its_longest_word_lays_its_text_out_as_any_other() {
    for text in ["aaa bbb cccccccccc", "aaaa bbbb cccc dddd", "aa\u{00AD}aa bbb-ccc", "a\tbb cc"] {
        let (kept, usual) = (lay(text, &left(), 1.0, true), lay(text, &left(), 1.0, false));
        assert_eq!(lines(text, &kept), lines(text, &usual), "{text:?}");
        assert_eq!(kept.overflow, usual.overflow, "{text:?}");
    }
}

/// Every text of five characters, each a letter, a soft hyphen, a space, a hyphen or a zero width space, in blocks from no width to the whole text: the lines are those of a block
/// with the room the longest word asks for and no more, none ends inside a word, and one that is cut behind a soft hyphen shows its mark. Where the two kinds of block
/// have the same places to break, the lines are those of a block whose words need not stay whole too.
#[test]
fn the_lines_of_any_text_are_those_of_a_block_as_wide_as_its_longest_word() {
    let signs = ['a', '\u{00AD}', ' ', '-', '\u{200B}'];
    let db = letters();
    let said = |laid: &Laid| laid.lines.iter().map(|l: &Line| (l.chars.clone(), l.hyphenated, (l.width * 1e6).round())).collect::<Vec<_>>();
    // A block whose words stay whole keeps Unicode's places, which end a line after a zero width space and not after every hyphen.
    let alike = |text: &str| {
        !text.contains('\u{200B}')
            && !text.contains("\u{00AD}-")
            && text.match_indices('-').all(|(i, _)| {
                text.get(..i).is_some_and(|before| before.ends_with('a'))
                    && !text.get(i + 1..).is_some_and(|after| after.starts_with(['-', '\u{00AD}']))
            })
    };
    for n in 0..signs.len().pow(5) {
        let text: String = (0..5u32).map(|place| signs[n / signs.len().pow(place) % signs.len()]).collect();
        for room in [0.0, 0.05, 0.1, 0.2, 0.3, 0.4, 0.5] {
            let kept = lay_text(&db, &text, &tenth(), &left(), &block(true), Some(room));
            for whole in [true, false] {
                if whole || alike(&text) {
                    let wide = lay_text(&db, &text, &tenth(), &left(), &block(whole), Some(room + kept.lack));
                    assert_eq!(said(&kept), said(&wide), "{text:?} in {room} and {} more, whole words {whole}", kept.lack);
                }
            }
            assert!(kept.lack == 0.0 || (kept.size.width - room - kept.lack).abs() < 1e-9, "{text:?} in {room}: {} more is too much", kept.lack);
            let Some((_, cut)) = kept.lines.split_last() else { panic!("{text:?} has no line") };
            for line in cut {
                let own = line_text(&text, line);
                assert!(!own.ends_with('a'), "{text:?} in {room}: {own:?} ends inside a word");
                assert_eq!(line.hyphenated, own.ends_with('\u{00AD}'), "{text:?} in {room}: {own:?}");
            }
        }
    }
}

#[test]
fn a_long_line_stands_out_at_the_side_its_paragraph_leaves_free() {
    let aligned = |flags: u8, halign: u8| ParaFormat { flags, halign, ..ParaFormat::default() };
    // The left edge of `aaa bbb`, 0.7 long, and of the word of 1.0, in a block from 0 to 0.5: at the left, in the middle, at the right, and right to left.
    for (para, short, long) in
        [(aligned(0, 0), 0.0, 0.0), (aligned(0, 1), -0.1, -0.25), (aligned(0, 2), -0.2, -0.5), (aligned(1, 0), -0.2, -0.5), (aligned(1, 2), 0.0, 0.0)]
    {
        let laid = lay("aaa bbb cccccccccc", &para, 0.5, true);
        assert_eq!(laid.lines.len(), 2, "{para:?}");
        close(laid.lines[0].x, short);
        close(laid.lines[1].x, long);
    }
}

#[test]
fn the_longest_word_of_any_paragraph_widens_them_all() {
    assert_eq!(whole("aaa bbb\ncccccccccc dd"), ["aaa bbb", "cccccccccc", "dd"]);
    assert_eq!(whole("cccccccccc dd\naaa bbb"), ["cccccccccc", "dd", "aaa bbb"]);
    // A forced break ends a line as ever, and what follows it is a word like any other.
    assert_eq!(whole("aaa bbb\u{2028}cccccccccc"), ["aaa bbb", "cccccccccc"]);
}

#[test]
fn an_indent_and_a_bullet_take_their_room_from_the_wider_area() {
    // The word lacks 0.7 inch behind an indent of 0.2, so the area is 1.2 inches wide: `aaa bbb ccc` fits in the paragraph with no indent.
    let (plain, indented) = (left(), ParaFormat { ind_left: 0.2, ..left() });
    let runs = [crate::run("aaa bbb ccc d\n", &tenth(), &plain), crate::run("cccccccccc", &tenth(), &indented)];
    let laid = lay_out(&runs, &block(true), Some(0.5), &letters());
    assert_eq!(lines("aaa bbb ccc d\ncccccccccc", &laid), ["aaa bbb ccc", "d", "cccccccccc"]);
    close(laid.lines[2].x, 0.2);
    // The first line stands 0.25 inch behind its bullet.
    let bulleted = ParaFormat { bullet: 1, text_pos_after_bullet: 0.25, ..left() };
    for (text, expected) in [("aaa bbb cccccccccc", ["aaa bbb", "cccccccccc"]), ("cccccccccc aa", ["cccccccccc", "aa"])] {
        let laid = lay(text, &bulleted, 0.5, true);
        assert_eq!(lines(text, &laid), expected);
        close(laid.lines[0].x, 0.25);
    }
}

#[test]
fn a_tab_belongs_to_the_word_after_it() {
    // The tab goes to the stop at 0.5 inch, and no line breaks behind it: the piece is 1.1 inches long.
    assert_eq!(whole("a\tbbbbbb cc"), ["a\tbbbbbb", "cc"]);
    let laid = lay("a\tbbbbbb cc", &left(), 0.5, true);
    close(laid.lines[0].width, 1.1);
}

#[test]
fn a_soft_hyphen_is_a_place_to_break_and_its_hyphen_counts() {
    // `aaaaaa-` asks for 0.7 inch: with the hyphen left out the area would be 0.6, and the line could not end there.
    let text = "aaaaaa\u{00AD}bbbb";
    let laid = lay(text, &left(), 0.5, true);
    assert_eq!(laid.lines.len(), 2);
    assert_eq!(glyph_count(&laid.lines[0]), 7, "six letters and the hyphen");
    close(laid.lines[0].width, 0.7);
    // Broken there, the parts fit, so nothing stands out.
    let text = "aaaa\u{00AD}bbbb";
    let laid = lay(text, &left(), 0.5, true);
    assert_eq!(laid.lines.len(), 2);
    assert!(!laid.overflow);
}

#[test]
fn a_slash_a_question_mark_and_an_underscore_are_no_places_to_break() {
    for (text, usual) in
        [("aaa/bbbb", ["aaa/", "bbbb"]), ("aaa?bbbb", ["aaa?b", "bbb"]), ("aaa_bbbb", ["aaa_b", "bbb"]), ("aaa.bbbb", ["aaa.b", "bbb"])]
    {
        assert_eq!(whole(text), [text], "whole words");
        assert_eq!(cut(text), usual, "the usual rule");
    }
    // A hyphen is one, and so is the space behind a slash.
    assert_eq!(whole("aaaaaa-bbbb"), ["aaaaaa-", "bbbb"]);
    assert_eq!(whole("aaaaaa / bbbb"), ["aaaaaa /", "bbbb"]);
}

#[test]
fn a_web_address_breaks_behind_its_hyphen_alone() {
    assert_eq!(whole("http://aaa.bbb/cc-dd/ee?f=g_h"), ["http://aaa.bbb/cc-", "dd/ee?f=g_h"]);
}

/// A hyphen ends a line before a digit too, as draw.io's own viewer does, and the hyphen of a number below zero does not: it goes with its number.
#[test]
fn a_hyphen_before_a_digit_ends_a_line_and_a_minus_sign_does_not() {
    assert_eq!(whole("aaaaaa-5555555"), ["aaaaaa-", "5555555"]);
    assert_eq!(whole("48e5b762-5861-4ab"), ["48e5b762-", "5861-4ab"]);
    assert_eq!(whole("abc -555555"), ["abc", "-555555"]);
    assert_eq!(whole("aaaaaa/5555555"), ["aaaaaa/5555555"], "nothing ends behind a slash");
}

#[test]
fn a_no_break_space_keeps_its_words_on_one_line() {
    assert_eq!(whole("aaa\u{00A0}bbb"), ["aaa\u{00A0}bbb"]);
}

#[test]
fn a_script_with_no_spaces_between_its_words_breaks_at_any_letter() {
    for (name, text) in NO_SPACES {
        assert_eq!(lay(text, &left(), 0.5, true).lines.len(), 2, "{name}");
        assert_eq!(whole(text), cut(text), "{name}");
    }
    let thai = NO_SPACES[0].1;
    // Beside a word of 1.0 inch its letters fill the wider area, and it is not one word of eight letters and more.
    let text = format!("cccccccccc {thai}{thai}");
    let laid = lines(&text, &lay(&text, &left(), 0.5, true));
    assert_eq!(laid.iter().map(|l| l.chars().count()).collect::<Vec<_>>(), [10, 10, 6]);
    // A Latin word that follows a Thai letter is whole.
    assert_eq!(whole("กขccccccccccc"), ["กข", "ccccccccccc"]);
}

#[test]
fn japanese_breaks_between_its_letters_as_ever() {
    assert_eq!(whole(JAPANESE), ["日本語文字", "列図形"]);
    assert_eq!(whole(JAPANESE), cut(JAPANESE));
}

#[test]
fn a_block_of_no_width_is_as_wide_as_its_longest_word() {
    let text = "aaa bb ccc";
    for width in [0.0, -1.0] {
        assert_eq!(lines(text, &lay(text, &left(), width, true)), ["aaa", "bb", "ccc"], "width {width}");
    }
    // A block that does not wrap is one line, whatever becomes of its words.
    assert_eq!(lay_text(&letters(), text, &tenth(), &left(), &block(true), None).lines.len(), 1);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    /// Every line ends behind a space, a hyphen or a soft hyphen, and none is wider than the block or than the widest piece of the text, which a block of no
    /// width shows.
    #[test]
    fn no_line_ends_inside_a_word(
        parts in proptest::collection::vec(proptest::sample::select(vec!["a", "bb", "cccccc", " ", "  ", "-", "/", "\u{00AD}", "\n", "\u{2028}"]), 0..60),
        width in 0.0f64..1.5,
        halign in 0u8..4,
    ) {
        let text = parts.concat();
        let laid = lay(&text, &ParaFormat { halign, ..ParaFormat::default() }, width, true);
        let source: Vec<char> = text.chars().collect();
        for pair in laid.lines.windows(2) {
            if pair[0].paragraph == pair[1].paragraph {
                let last = pair[1].chars.start.checked_sub(1).and_then(|at| source.get(at)).copied();
                prop_assert!(matches!(last, Some(' ' | '-' | '\u{00AD}' | '\u{2028}')), "{text:?} at {width}: {:?}", lines(&text, &laid));
            }
        }
        let widest = lay(&text, &left(), 0.0, true).size.width;
        prop_assert!(laid.lines.iter().all(|line| line.width <= width.max(widest) + 1e-9), "{text:?} at {width}: {:?}", lines(&text, &laid));
    }
}
