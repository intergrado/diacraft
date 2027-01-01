//! Lines measured by the height of their font (`BlockFormat::font_lines`): how far apart they and their paragraphs stand, where the baseline of each is, and that a block that
//! measures its lines by the size of the letters is laid out as it was, number for number.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;
use diacraft_text::{BlockFormat, CharFormat, Laid, ParaFormat, Run, lay_out};
use proptest::prelude::*;

use crate::{baselines, cf, close, db, lay_text, left, pt, run};

/// Lines are compared in millimetres, as they are measured on paper. The places in the vectors come from a program that rounds the ascent and the descent.
const NEAR_MM: f64 = 0.05;

/// The size of the text of every vector, points.
const SIZE: f64 = 18.0;

/// A paragraph of the law below: the sizes of its runs, its line spacing and the space around it, in points.
type Drawn = (Vec<f64>, f64, f64, f64);

/// The space before and after each paragraph of a text, what stands between them where the lines are measured by the font, and what does by the size of the
/// letters, inches.
type Spaces<'a> = (&'a [(f64, f64)], &'a [f64], &'a [f64]);

/// A face with the ascent and the descent given, in thousandths of the em.
fn face(family: &str, ascent: i16, descent: i16) -> SynthFont {
    let mut face = SynthFont::new(family).ascii(500);
    (face.ascent, face.descent) = (ascent, -descent);
    face
}

/// Faces as tall as Liberation Sans and Carlito, and one with much under the baseline.
fn faces() -> FontDb {
    db(&[face("Sans", 905, 212), face("Round", 750, 250), face("Deep", 600, 700)])
}

fn mm(inches: f64) -> f64 {
    inches * 25.4
}

/// A block with no margin and the text at its top, four inches tall.
fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(4.0), font_lines: true, ..BlockFormat::default() }
}

fn spaced(sp_line: f64) -> ParaFormat {
    ParaFormat { sp_line, ..left() }
}

/// How far each baseline is under the top of [`block`], inches.
fn depths(laid: &Laid) -> Vec<f64> {
    baselines(laid).iter().map(|y| 4.0 - y).collect()
}

/// Three lines in `family` with `sp_line` have their baselines `want` under the top of the block and are `height` tall, millimetres.
#[track_caller]
fn three_lines(fonts: &FontDb, family: &str, sp_line: f64, want: [f64; 3], height: f64) {
    let laid = lay_text(fonts, "xq\nxq\nxq", &cf(family, SIZE), &spaced(sp_line), &block(), Some(4.0));
    let got: Vec<f64> = depths(&laid).into_iter().map(mm).collect();
    assert_eq!(got.len(), 3);
    for (line, (got, want)) in (1u8..).zip(got.iter().zip(want)) {
        assert!((got - want).abs() <= NEAR_MM * f64::from(line), "{family} at {sp_line}, line {line}: got {got} mm, wanted {want} mm");
    }
    let tall = mm(laid.size.height);
    assert!((tall - height).abs() <= NEAR_MM * 3.0, "{family} at {sp_line}: {tall} mm tall, wanted {height} mm");
}

#[test]
fn lines_stand_as_far_apart_as_the_height_of_their_face_says() {
    let fonts = faces();
    three_lines(&fonts, "Sans", -0.8, [4.55, 10.24, 15.93], 17.07);
    three_lines(&fonts, "Sans", -1.0, [5.76, 12.87, 19.98], 21.33);
    three_lines(&fonts, "Sans", -1.2, [7.18, 15.71, 24.24], 25.59);
    three_lines(&fonts, "Sans", -1.5, [9.31, 19.97, 30.63], 31.98);
    three_lines(&fonts, "Round", -0.8, [4.09, 9.20, 14.31], 15.33);
    three_lines(&fonts, "Round", -0.95, [4.78, 10.85, 16.92], 18.21);
    three_lines(&fonts, "Round", -1.0, [4.78, 11.17, 17.56], 19.17);
}

/// What stands between the paragraphs of a text whose paragraphs are one line each and have the spaces `around` before and after them, inches: from the bottom of
/// each line to the top of the next. The paragraphs between the first and the last hold `middle`. Nothing stands over the first line, and the text is as tall as
/// its lines and these spaces.
fn between(around: &[(f64, f64)], middle: &str, block: &BlockFormat) -> Vec<f64> {
    let line = |(at, &(sp_before, sp_after)): (usize, &(f64, f64))| {
        let para = ParaFormat { sp_before, sp_after, ..spaced(-1.0) };
        let ends = at + 1 == around.len();
        let words = if at == 0 || ends { "xq" } else { middle };
        run(&format!("{words}{}", if ends { "" } else { "\n" }), &cf("Sans", SIZE), &para)
    };
    let runs: Vec<Run> = around.iter().enumerate().map(line).collect();
    let laid = lay_out(&runs, block, Some(4.0), &faces());
    assert_eq!(laid.lines.len(), around.len());
    close(laid.lines[0].top, 4.0);
    let spaces: Vec<f64> = laid.lines.windows(2).map(|pair| pair[0].bottom - pair[1].top).collect();
    // (Lines that run down stand beside each other, and make the text wide.)
    let tall = if block.text_direction == 1 { laid.size.width } else { laid.size.height };
    close(tall, laid.lines.iter().map(|line| line.height).chain(spaces.iter().copied()).sum());
    spaces
}

/// The baselines and the height of the text of three paragraphs of one line in 12 points, in a block two inches wide and tall with no margin.
fn stacked(fonts: &FontDb, family: &str, sp_line: f64, block: &BlockFormat) -> ([f64; 3], f64) {
    let laid = lay_text(fonts, "xq\nxq\nxq", &cf(family, 12.0), &spaced(sp_line), &BlockFormat { height: Some(2.0), ..block.clone() }, Some(2.0));
    assert_eq!(laid.lines[0].runs[0].face.family(), family);
    (baselines(&laid).try_into().expect("three lines"), laid.size.height)
}

#[test]
fn lines_of_the_bundled_faces_stand_as_far_apart_as_their_own_tables_say() {
    let fonts = FontDb::bundled();
    let wanted = [
        ("DejaVu Sans", -1.0, [1.845296, 1.651286, 1.457275], 0.582031),
        ("DejaVu Sans", 0.0, [1.845296, 1.651286, 1.457275], 0.582031),
        ("DejaVu Sans", -0.8, [1.875833, 1.720625, 1.565417], 0.465625),
        ("DejaVu Sans", -1.2, [1.806494, 1.573682, 1.340869], 0.698437),
        ("DejaVu Sans", -1.5, [1.748291, 1.457275, 1.166260], 0.873047),
        ("DejaVu Sans", 0.25, [1.789307, 1.539307, 1.289307], 0.75),
        ("DejaVu Sans", 0.02, [2.019307, 1.999307, 1.979307], 0.06),
        ("Caveat", -1.0, [1.84, 1.63, 1.42], 0.63),
        ("Caveat", 0.0, [1.84, 1.63, 1.42], 0.63),
        ("Caveat", -0.8, [1.8656, 1.6976, 1.5296], 0.504),
        ("Caveat", -0.95, [1.8404, 1.6409, 1.4414], 0.5985),
        ("Caveat", -1.5, [1.735, 1.42, 1.105], 0.945),
    ];
    for (family, sp_line, baselines, height) in wanted {
        let (got, tall) = stacked(&fonts, family, sp_line, &block());
        for (got, want) in got.into_iter().zip(baselines).chain([(tall, height)]) {
            assert!((got - want).abs() < 2e-6, "{family} at {sp_line}: got {got}, wanted {want}");
        }
    }
    for (vertical_align, first) in [(1, 1.136312), (2, 0.427327)] {
        close(stacked(&fonts, "DejaVu Sans", -1.0, &BlockFormat { vertical_align, ..block() }).0[0], first);
    }
    // By the size of the letters the face is nothing to the lines.
    for family in ["DejaVu Sans", "Caveat"] {
        let (got, _) = stacked(&fonts, family, -1.0, &BlockFormat { font_lines: false, ..block() });
        for (got, want) in got.into_iter().zip([1.875, 1.708_333_333, 1.541_666_667]) {
            close(got, want);
        }
    }
}

#[test]
fn a_mixed_line_of_the_bundled_faces_has_the_ascent_of_one_and_the_descent_of_another() {
    let fonts = FontDb::bundled();
    let para = spaced(-1.0);
    let of = |family: &str, points: f64| cf(family, points);
    let lines = |end: &str| {
        let runs = [
            run("xq", &of("DejaVu Sans", 12.0), &para),
            run(end, &of("DejaVu Sans", 24.0), &para),
            run("\n", &of("DejaVu Sans", 12.0), &para),
            run("日本", &CharFormat { asian_font: "Noto Sans JP".to_owned(), ..of("Noto Sans JP", 12.0) }, &para),
            run("xq\n", &of("Caveat", 12.0), &para),
            run("xq", &of("DejaVu Sans", 12.0), &para),
        ];
        lay_out(&runs, &BlockFormat { height: Some(2.0), ..block() }, Some(2.0), &fonts)
    };
    let near = |laid: &Laid, want: [f64; 3]| {
        let got = baselines(laid);
        assert!(got.len() == 3 && got.iter().zip(want).all(|(got, want)| (got - want).abs() < 2e-6), "got {got:?}, wanted {want:?}");
    };
    let laid = lines("");
    near(&laid, [1.845296, 1.612656, 1.407952]);
    assert!((laid.size.height - 0.631354).abs() < 2e-6, "{}", laid.size.height);
    // A space of twice the size at the end of the first line counts.
    near(&lines(" "), [1.690592, 1.418646, 1.213942]);
}

#[test]
fn an_upright_letter_of_a_bundled_face_is_centred_on_its_own_band() {
    let fonts = FontDb::bundled();
    let block = BlockFormat { text_direction: 1, height: Some(2.0), ..block() };
    let japanese = CharFormat { asian_font: "Noto Sans JP".to_owned(), ..cf("Noto Sans JP", 12.0) };
    let laid = lay_text(&fonts, "日本", &japanese, &spaced(-1.5), &block, Some(1.0));
    close(laid.lines[0].baseline, 0.686);
    let glyphs = &laid.lines[0].runs[0].glyphs;
    assert_eq!(glyphs.len(), 2);
    for glyph in glyphs {
        close(glyph.x + glyph.advance / 2.0, 0.758_666_667);
    }
    // A raised letter stands on the band of its own size.
    let raised = CharFormat { pos: 1, ..japanese.clone() };
    let para = spaced(-1.5);
    let laid = lay_out(&[run("日本", &japanese, &para), run("日", &raised, &para)], &block, Some(1.0), &fonts);
    close(laid.lines[0].baseline, 0.686);
    let middles: Vec<f64> = laid.lines[0].runs.iter().flat_map(|run| &run.glyphs).map(|glyph| glyph.x + glyph.advance / 2.0).collect();
    assert_eq!(middles.len(), 3);
    for (middle, want) in middles.into_iter().zip([0.758_666_667, 0.758_666_667, 0.7296]) {
        close(middle, want);
    }
}

#[test]
fn a_space_or_a_digit_beside_letters_of_another_face_counts_in_the_face_of_its_run() {
    let fonts = FontDb::bundled();
    let named = CharFormat { asian_font: "Caveat".to_owned(), ..cf("Noto Sans JP", 12.0) };
    for (text, baseline, tall) in [("日本", 1.84, 0.21), ("日 本", 1.806667, 0.243333), ("日1本", 1.806667, 0.243333)] {
        let laid = lay_text(&fonts, text, &named, &spaced(-1.0), &BlockFormat { height: Some(2.0), ..block() }, Some(2.0));
        let (got, height) = (baselines(&laid), laid.size.height);
        assert!(
            got.len() == 1 && (got[0] - baseline).abs() < 2e-6 && (height - tall).abs() < 2e-6,
            "{text}: {got:?} and {height}, wanted {baseline} and {tall}"
        );
    }
}

#[test]
fn lines_set_apart_by_a_length_keep_their_descent_under_the_baseline() {
    three_lines(&faces(), "Sans", 0.55 / 2.54, [4.15, 9.65, 15.15], 16.50);
    // Three quarters down such a line would be 4.13 mm in either face.
    three_lines(&faces(), "Deep", 0.55 / 2.54, [1.055, 6.555, 12.055], 16.50);
}

#[test]
fn two_paragraphs_of_a_bundled_face_stand_the_larger_of_their_spaces_apart() {
    let fonts = FontDb::bundled();
    let (small, large) = (0.2 / 2.54, 0.3 / 2.54);
    let laid = |upper: (f64, f64), lower: (f64, f64), block: &BlockFormat| {
        let part =
            |text: &str, (sp_before, sp_after): (f64, f64)| run(text, &cf("DejaVu Sans", 12.0), &ParaFormat { sp_before, sp_after, ..spaced(-1.0) });
        let laid = lay_out(&[part("xq\n", upper), part("xq", lower)], &BlockFormat { height: Some(2.0), ..block.clone() }, Some(2.0), &fonts);
        let [first, second] = baselines(&laid)[..] else { panic!("two lines") };
        [first, second, laid.size.height]
    };
    let near =
        |got: [f64; 3], want: [f64; 3]| assert!(got.iter().zip(want).all(|(got, want)| (got - want).abs() < 2e-6), "got {got:?}, wanted {want:?}");
    for (vertical_align, first, second) in [(0, 1.845296, 1.533176), (1, 1.098362, 0.786241), (2, 0.351427, 0.039307)] {
        let block = BlockFormat { vertical_align, ..block() };
        for (after, before) in [(small, large), (large, small), (0.0, large), (large, 0.0)] {
            near(laid((0.0, after), (before, 0.0), &block), [first, second, 0.506131]);
            near(laid((0.5, after), (before, 0.5), &block), [first, second, 0.506131]);
        }
    }
    let by_size = BlockFormat { font_lines: false, ..block() };
    for (after, before) in [(small, large), (large, small)] {
        near(laid((0.0, after), (before, 0.0), &by_size), [1.875, 1.511483, 0.530184]);
    }
}

#[test]
fn the_larger_of_two_spaces_stands_between_two_paragraphs() {
    let by_font = block();
    let down = BlockFormat { text_direction: 1, ..block() };
    let by_size = BlockFormat { font_lines: false, ..block() };
    let cases: [Spaces<'_>; 6] = [
        (&[(0.0, 0.2), (0.3, 0.0)], &[0.3], &[0.5]),
        (&[(0.0, 0.3), (0.2, 0.0)], &[0.3], &[0.5]),
        (&[(0.0, 0.0), (0.3, 0.0)], &[0.3], &[0.3]),
        (&[(0.0, 0.3), (0.0, 0.0)], &[0.3], &[0.3]),
        // (What stands over the first and under the last is nothing in either.)
        (&[(0.4, 0.2), (0.3, 0.5)], &[0.3], &[0.5]),
        (&[(0.0, 0.2), (0.3, 0.1), (0.4, 0.0)], &[0.3, 0.4], &[0.5, 0.5]),
    ];
    for (around, larger, sum) in cases {
        for (block, want) in [(&by_font, larger), (&down, larger), (&by_size, sum)] {
            // A paragraph with no words has its spaces as every other.
            for middle in ["xq", ""] {
                let got = between(around, middle, block);
                assert_eq!(got.len(), want.len());
                for (got, want) in got.into_iter().zip(want) {
                    close(got, *want);
                }
            }
        }
    }
}

#[test]
fn a_line_no_height_is_said_for_is_as_tall_as_its_font() {
    let fonts = faces();
    let of = |sp_line: f64| depths(&lay_text(&fonts, "xq\nxq", &cf("Sans", SIZE), &spaced(sp_line), &block(), Some(4.0)));
    assert_eq!(of(0.0), of(-1.0));
}

#[test]
fn a_line_of_two_sizes_and_two_faces_has_the_largest_ascent_and_the_largest_descent_on_it() {
    let fonts = faces();
    let para = spaced(-1.0);
    // Sans at 24 points reaches 21.72 over the baseline and 5.088 under it; Deep at 12 points reaches 7.2 and 8.4.
    let runs = [run("xq", &cf("Sans", 24.0), &para), run("xq\n", &cf("Deep", 12.0), &para), run("xq", &cf("Deep", 12.0), &para)];
    let laid = lay_out(&runs, &block(), Some(4.0), &fonts);
    let [first, second] = &laid.lines[..] else { panic!("two lines") };
    close(first.height, pt(21.72 + 8.4));
    close(4.0 - first.baseline, pt(21.72));
    close(first.bottom, first.baseline - pt(8.4));
    close(second.height, pt(15.6));
    close(first.baseline - second.baseline, pt(8.4 + 7.2));
    close(second.top, first.bottom);
}

#[test]
fn a_letter_that_another_face_draws_does_not_move_its_line() {
    let mut other = SynthFont::new("Signs").chars("\u{2713}漢", 900);
    (other.ascent, other.descent) = (1300, -900);
    let fonts = db(&[face("Sans", 905, 212), other]);
    let of = |text: &str| lay_text(&fonts, text, &cf("Sans", SIZE), &spaced(-1.0), &block(), Some(4.0));
    let laid = of("x\u{2713}漢");
    assert!(laid.lines[0].runs.iter().any(|run| run.face.family() == "Signs"), "the other face draws the sign");
    close(laid.lines[0].height, of("xx").lines[0].height);
    close(laid.lines[0].baseline, of("xx").lines[0].baseline);
}

#[test]
fn a_letter_counts_in_the_face_its_run_names_for_its_script() {
    let mut han = SynthFont::new("Han").chars("漢", 1000);
    (han.ascent, han.descent) = (1160, -288);
    let fonts = db(&[face("Sans", 905, 212), han]);
    let named = CharFormat { asian_font: "Han".to_owned(), ..cf("Sans", SIZE) };
    let laid = lay_text(&fonts, "x漢", &named, &spaced(-1.0), &block(), Some(4.0));
    close(laid.lines[0].height, pt(SIZE) * (1.160 + 0.288));
    close(4.0 - laid.lines[0].baseline, pt(SIZE) * 1.160);
    // Without such a letter the face is not on the line.
    close(lay_text(&fonts, "xx", &named, &spaced(-1.0), &block(), Some(4.0)).lines[0].height, pt(SIZE) * 1.117);
}

#[test]
fn the_spaces_at_the_end_of_a_line_count() {
    let fonts = faces();
    let para = spaced(-1.0);
    let laid = lay_out(&[run("xq", &cf("Sans", SIZE), &para), run("  ", &cf("Sans", 30.0), &para)], &block(), Some(4.0), &fonts);
    close(laid.lines[0].height, pt(30.0) * 1.117);
}

#[test]
fn a_bullet_does_not_make_its_line_taller() {
    let fonts = faces();
    let bulleted = ParaFormat { bullet: 1, bullet_font: "Deep".to_owned(), bullet_size: -3.0, ..spaced(-1.0) };
    let laid = lay_text(&fonts, "xq", &cf("Sans", SIZE), &bulleted, &block(), Some(4.0));
    assert!(laid.lines[0].bullet.is_some());
    close(laid.lines[0].height, pt(SIZE) * 1.117);
}

#[test]
fn a_raised_letter_does_not_make_its_line_taller() {
    let fonts = faces();
    let para = spaced(-1.0);
    let raised = CharFormat { pos: 1, ..cf("Sans", SIZE) };
    let plain = lay_out(&[run("xqx", &cf("Sans", SIZE), &para)], &block(), Some(4.0), &fonts);
    let mixed = lay_out(&[run("xq", &cf("Sans", SIZE), &para), run("x", &raised, &para)], &block(), Some(4.0), &fonts);
    close(mixed.lines[0].height, plain.lines[0].height);
    close(mixed.lines[0].baseline, plain.lines[0].baseline);
}

#[test]
fn a_line_with_no_letter_is_as_tall_as_the_face_of_its_run() {
    let fonts = faces();
    let para = spaced(-1.0);
    let runs = [run("xq\n", &cf("Sans", SIZE), &para), run("\n", &cf("Deep", 10.0), &para), run("xq", &cf("Sans", SIZE), &para)];
    let laid = lay_out(&runs, &block(), Some(4.0), &fonts);
    assert_eq!(laid.lines.len(), 3);
    close(laid.lines[1].height, pt(13.0));
    close(laid.lines[1].top - laid.lines[1].baseline, pt(6.0));
    // A line that holds a break alone has the face and the size of the break, and not those of the end of the paragraph.
    let runs = [run("xq\u{2028}", &cf("Sans", SIZE), &para), run("\u{2028}", &cf("Deep", 10.0), &para), run("xq", &cf("Sans", SIZE), &para)];
    close(lay_out(&runs, &block(), Some(4.0), &fonts).lines[1].height, pt(13.0));
    // A break at the end of the text opens a line of its own, and a text with nothing in it has one.
    let broken = lay_out(&[run("xq\u{2028}", &cf("Deep", 10.0), &para)], &block(), Some(4.0), &fonts);
    assert_eq!(broken.lines.iter().map(|l| (l.height * 7200.0).round()).collect::<Vec<_>>(), [1300.0, 1300.0]);
    close(lay_out(&[run("", &cf("Deep", 10.0), &para)], &block(), Some(4.0), &fonts).size.height, pt(13.0));
}

#[test]
fn a_stand_in_is_noted_once_and_measured_by_its_own_height() {
    let fonts = faces();
    let laid = lay_text(&fonts, "xq", &cf("Not Here", SIZE), &spaced(-1.0), &block(), Some(4.0));
    let line = &laid.lines[0];
    let used = &line.runs[0].face;
    close(line.height, pt(SIZE) * (used.ascent_share() + used.descent_share()));
    assert_eq!(laid.notes.len(), 1, "{:?}", laid.notes);
}

#[test]
fn the_text_sits_in_its_block_by_the_height_of_its_boxes() {
    let fonts = faces();
    let height = pt(SIZE) * 1.117 * 1.5 * 2.0;
    for (vertical_align, top) in [(0, 4.0 - 0.25), (1, f64::midpoint(4.0 - 0.25, 0.5) + height / 2.0), (2, 0.5 + height)] {
        let block = BlockFormat { vertical_align, top_margin: 0.25, bottom_margin: 0.5, ..block() };
        let laid = lay_text(&fonts, "xq\nxq", &cf("Sans", SIZE), &spaced(-1.5), &block, Some(4.0));
        close(laid.size.height, height);
        close(laid.lines[0].top, top);
        close(laid.lines[1].bottom, top - height);
    }
}

#[test]
fn columns_of_words_that_run_down_are_as_wide_as_the_height_of_their_font() {
    let fonts = faces();
    let block = BlockFormat { text_direction: 1, ..block() };
    let laid = lay_text(&fonts, "xq\nxq", &cf("Sans", SIZE), &spaced(-1.0), &block, Some(4.0));
    let [first, second] = &laid.lines[..] else { panic!("two columns") };
    close(first.height, pt(SIZE) * 1.117);
    close(first.top, 4.0);
    close(first.top - first.baseline, pt(SIZE) * 0.905);
    close(first.baseline - second.baseline, pt(SIZE) * 1.117);
}

#[test]
fn an_upright_letter_is_centred_on_the_band_of_its_own_face() {
    let mut han = SynthFont::new("Han").chars("漢", 1000);
    (han.ascent, han.descent) = (880, -120);
    let fonts = db(&[han]);
    let block = BlockFormat { text_direction: 1, ..block() };
    let of = |sp_line: f64| {
        let laid = lay_text(&fonts, "漢", &cf("Han", SIZE), &spaced(sp_line), &block, Some(4.0));
        let line = &laid.lines[0];
        // The letter is one em wide, and its place is its left edge.
        (line.top, line.baseline, line.runs[0].glyphs[0].x + pt(SIZE) / 2.0)
    };
    let (top, baseline, middle) = of(-1.0);
    close(middle, baseline + pt(SIZE) * 0.38);
    close(middle, top - pt(SIZE) / 2.0);
    // The room of a taller line is all over the letters, which keep their place round the baseline.
    let (top, baseline, middle) = of(-1.5);
    close(top - baseline, pt(SIZE) * (1.5 - 0.12));
    close(middle, baseline + pt(SIZE) * 0.38);
}

/// Where the baselines of `paragraphs` were before a block could measure its lines by the font, and how tall the text was: the boxes come from the largest
/// size alone, and the steps are the ones the layout took, in their order, so that not a bit differs.
fn stacked_by_the_size(paragraphs: &[Drawn], block: &BlockFormat) -> (Vec<f64>, Vec<f64>, f64) {
    let mut heights: Vec<(f64, f64)> = Vec::new();
    for (at, (sizes, sp_line, before, _)) in paragraphs.iter().enumerate() {
        let size = sizes.iter().copied().map(pt).fold(0.0, f64::max);
        let height = match *sp_line {
            multiple if multiple < 0.0 => -multiple * size,
            distance if distance > 0.0 => distance,
            _ => size,
        };
        let gap = at.checked_sub(1).map_or(0.0, |previous| pt(paragraphs[previous].3) + pt(*before));
        heights.push((height, gap));
    }
    let total: f64 = heights.iter().map(|(h, g)| h + g).sum();
    let height = block.height.unwrap_or(total + block.top_margin + block.bottom_margin);
    let (t, b) = (height - block.top_margin, block.bottom_margin);
    let l1 = heights[0].0;
    let mut y = match block.vertical_align {
        2 => b + total - 0.75 * l1,
        1 => (t + b) / 2.0 + total / 2.0 - 0.75 * l1,
        _ => t - 0.75 * l1,
    };
    let mut out = vec![y];
    for pair in heights.windows(2) {
        y -= 0.25 * pair[0].0 + 0.75 * pair[1].0 + pair[1].1;
        out.push(y);
    }
    (out, heights.into_iter().map(|(h, _)| h).collect(), total)
}

/// The runs of `paragraphs`, each run in the next of three faces with other heights.
fn runs_of(paragraphs: &[Drawn]) -> Vec<Run> {
    let mut runs = Vec::new();
    for (at, (sizes, sp_line, before, after)) in paragraphs.iter().enumerate() {
        let para = ParaFormat { sp_line: *sp_line, sp_before: pt(*before), sp_after: pt(*after), ..left() };
        for (i, size) in sizes.iter().enumerate() {
            let ends = i + 1 == sizes.len() && at + 1 < paragraphs.len();
            let family = ["Sans", "Round", "Deep"][(at + i) % 3];
            runs.push(run(if ends { "xq\n" } else { "xq" }, &cf(family, *size), &para));
        }
    }
    runs
}

fn paragraphs() -> impl Strategy<Value = Vec<Drawn>> {
    let spacing = prop_oneof![-3.0..-0.3f64, 0.05..0.6f64, Just(0.0), Just(-1.0), Just(-1.2)];
    prop::collection::vec((prop::collection::vec(4.0..60.0f64, 1..4), spacing, 0.0..20.0f64, 0.0..20.0f64), 1..6)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn a_block_that_measures_by_the_size_is_laid_out_as_it_was_number_for_number(
        paragraphs in paragraphs(),
        vertical_align in 0u8..3,
        height in prop::option::of(0.5..5.0f64),
        margins in (0.0..0.3f64, 0.0..0.3f64),
    ) {
        let block = BlockFormat { vertical_align, height, top_margin: margins.0, bottom_margin: margins.1, ..BlockFormat::default() };
        let laid = lay_out(&runs_of(&paragraphs), &block, Some(40.0), &faces());
        let (want, heights, total) = stacked_by_the_size(&paragraphs, &block);
        prop_assert_eq!(baselines(&laid), want);
        prop_assert_eq!(laid.size.height, total);
        for (line, height) in laid.lines.iter().zip(heights) {
            prop_assert_eq!((line.height, line.top, line.bottom), (height, line.baseline + 0.75 * height, line.baseline - 0.25 * height));
        }
    }

    #[test]
    fn boxes_measured_by_the_font_stand_one_under_the_other(
        paragraphs in paragraphs(),
        vertical_align in 0u8..3,
    ) {
        let block = BlockFormat { vertical_align, ..block() };
        let laid = lay_out(&runs_of(&paragraphs), &block, Some(40.0), &faces());
        let mut total = 0.0;
        for (at, line) in laid.lines.iter().enumerate() {
            prop_assert!((line.top - line.bottom - line.height).abs() < 1e-9);
            if let Some(previous) = at.checked_sub(1) {
                let gap = pt(paragraphs[previous].3).max(pt(paragraphs[at].2));
                prop_assert!((laid.lines[previous].bottom - gap - line.top).abs() < 1e-9, "a gap over line {}", at);
                total += gap;
            }
            total += line.height;
        }
        prop_assert!((laid.size.height - total).abs() < 1e-9);
    }
}
