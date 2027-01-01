//! Paragraph settings: and the vectors of the `Paragraph` cells.

use diacraft_text::{BlockFormat, CharFormat, DecorationKind, ParaFormat, PlacedGlyph, lay_out, style};

use crate::{baselines, cf, close, em_db, glyph_count, lay_text, left, line_text, pt, run};

fn tenth() -> CharFormat {
    CharFormat { size: 0.1, ..cf("Em", 0.0) }
}

fn glyphs(line: &diacraft_text::Line) -> Vec<&PlacedGlyph> {
    line.runs.iter().flat_map(|r| r.glyphs.iter()).collect()
}

fn letter_db() -> diacraft_fonts::FontDb {
    let font = diacraft_fonts::synth::SynthFont::new("Letter").ascii(500).advance('M', 1000).advance('i', 250);
    crate::db(&[font])
}

fn top_block(width: f64) -> (BlockFormat, Option<f64>) {
    (BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() }, Some(width))
}

fn step(laid: &diacraft_text::Laid) -> f64 {
    let b = baselines(laid);
    b[0] - b[1]
}

#[test]
fn para_a_negative_spline_is_a_multiple_of_the_size_and_a_positive_one_a_distance() {
    let db = em_db();
    let (block, w) = top_block(2.0);
    let p = ParaFormat { sp_line: -1.5, ..ParaFormat::default() };
    close(step(&lay_text(&db, "a\nb", &cf("Em", 20.0), &p, &block, w)), pt(30.0));
    // 0.5 inch is 36 points whatever the size.
    let p = ParaFormat { sp_line: 0.5, ..ParaFormat::default() };
    for size in [8.0, 20.0, 60.0] {
        close(step(&lay_text(&db, "a\nb", &cf("Em", size), &p, &block, w)), pt(36.0));
    }
}

#[test]
fn para_a_positive_spline_smaller_than_the_size_overlaps_the_lines_with_no_floor() {
    let (block, w) = top_block(2.0);
    let p = ParaFormat { sp_line: 0.25, ..ParaFormat::default() };
    close(step(&lay_text(&em_db(), "a\nb", &cf("Em", 72.0), &p, &block, w)), pt(18.0));
}

#[test]
fn spline_zero_is_one_size_not_lines_of_no_height() {
    // SpLine 0 uses one size's height.
    let (block, w) = top_block(2.0);
    let p = ParaFormat { sp_line: 0.0, ..ParaFormat::default() };
    close(step(&lay_text(&em_db(), "a\nb", &cf("Em", 10.0), &p, &block, w)), pt(10.0));
}

#[test]
fn para_space_before_and_after_add_to_each_other() {
    let db = em_db();
    let c = cf("Em", 10.0);
    let (block, w) = top_block(2.0);
    let a = ParaFormat::default();
    let b = ParaFormat { sp_before: 1.0 / 12.0, ..ParaFormat::default() };
    let laid = lay_out(&[run("a\n", &c, &a), run("b\n", &c, &b)], &block, w, &db);
    close(step(&laid), pt(18.0));
    let a2 = ParaFormat { sp_after: 1.0 / 36.0, ..ParaFormat::default() };
    let laid = lay_out(&[run("a\n", &c, &a2), run("b\n", &c, &b)], &block, w, &db);
    close(step(&laid), pt(20.0));
}

#[test]
fn spafter_a_negative_value_is_kept_as_stored() {
    let db = em_db();
    let c = cf("Em", 10.0);
    let (block, w) = top_block(2.0);
    let a = ParaFormat { sp_after: -1.0 / 36.0, ..ParaFormat::default() };
    let laid = lay_out(&[run("a\n", &c, &a), run("b\n", &c, &ParaFormat::default())], &block, w, &db);
    close(step(&laid), pt(10.0));
}

#[test]
fn para_the_step_between_lines_of_different_sizes_follows_both_boxes() {
    // Line 1 at 10 pt, line 2 at 20 pt, SpLine -1: 0.25 of the upper box plus 0.75 of the lower, 17.5 points. The lower line alone
    // would be 20 and the upper alone 10.
    let db = em_db();
    let p = ParaFormat { sp_line: -1.0, ..ParaFormat::default() };
    let (block, w) = top_block(2.0);
    let laid = lay_out(&[run("a\n", &cf("Em", 10.0), &p), run("b\n", &cf("Em", 20.0), &p)], &block, w, &db);
    close(step(&laid), pt(17.5));
}

#[test]
fn para_indents_move_lines_in_from_the_margins_and_are_kept_inside_the_block() {
    let db = em_db();
    let c = tenth();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let hang = ParaFormat { halign: 0, ind_left: 0.25, ind_first: -0.25, ..ParaFormat::default() };
    let t = "aaaa bbbb cccc dddd";
    let laid = lay_text(&db, t, &c, &hang, &block, Some(1.0));
    assert!(laid.lines.len() >= 2);
    close(laid.lines[0].x, 0.0);
    for l in &laid.lines[1..] {
        close(l.x, 0.25);
    }
    // IndFirst -1 at IndLeft 0.25: the first line is at the block's edge, not 0.75 inch outside it.
    let out = ParaFormat { halign: 0, ind_left: 0.25, ind_first: -1.0, ..ParaFormat::default() };
    close(lay_text(&db, "aa", &c, &out, &block, Some(1.0)).lines[0].x, 0.0);
    // IndLeft -0.25 puts the line at the block's edge too.
    let neg = ParaFormat { halign: 0, ind_left: -0.25, ..ParaFormat::default() };
    close(lay_text(&db, "aa", &c, &neg, &block, Some(1.0)).lines[0].x, 0.0);
}

#[test]
fn para_an_indent_right_larger_than_the_room_leaves_it_to_indleft_and_still_draws() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 0, ind_left: 0.25, ind_right: 5.0, ..ParaFormat::default() };
    let laid = lay_text(&db, "abc", &tenth(), &p, &block, Some(1.0));
    // No room at all, so one letter to a line, each starting at IndLeft, and every letter drawn.
    assert!(laid.lines.iter().all(|l| (l.x - 0.25).abs() < 1e-9));
    assert_eq!(laid.lines.iter().map(glyph_count).sum::<usize>(), 3);
}

#[test]
fn indright_right_aligned_lines_end_at_the_right_indent() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(1.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 2, ind_right: 0.5, ..ParaFormat::default() };
    let laid = lay_text(&db, "aaaaa", &tenth(), &p, &block, Some(2.0));
    close(laid.lines[0].x + laid.lines[0].width, 1.5);
}

#[test]
fn halign_lines_sit_left_centred_and_right_inside_the_indents() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(1.0), left_margin: 0.1, right_margin: 0.2, ..BlockFormat::default() };
    for (halign, x) in [(0u8, 0.1), (1, 0.1 + (1.7 - 0.5) / 2.0), (2, 1.8 - 0.5)] {
        let p = ParaFormat { halign, ..ParaFormat::default() };
        let laid = lay_text(&db, "aaaaa", &tenth(), &p, &block, Some(2.0));
        close(laid.lines[0].x, x);
    }
}

#[test]
fn halign_a_stray_value_reads_as_the_roots_centre_and_6_to_8_justify() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(1.0), ..BlockFormat::default() };
    let centred = lay_text(&db, "aaaaa", &tenth(), &ParaFormat { halign: 1, ..ParaFormat::default() }, &block, Some(2.0)).lines[0].x;
    for halign in [5u8, 9, 255] {
        let p = ParaFormat { halign, ..ParaFormat::default() };
        close(lay_text(&db, "aaaaa", &tenth(), &p, &block, Some(2.0)).lines[0].x, centred);
    }
}

#[test]
fn a_single_letter_wider_than_its_room_starts_at_the_room_left_edge_whatever_the_alignment() {
    let db = letter_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let (m, i) = (pt(12.0), pt(3.0));
    for width in [0.0, 0.05, 0.15] {
        for (ch, adv) in [('M', m), ('i', i)] {
            for halign in [0u8, 1, 2] {
                let p = ParaFormat { halign, ..ParaFormat::default() };
                let laid = lay_text(&db, &ch.to_string(), &cf("Letter", 12.0), &p, &block, Some(width));
                assert_eq!(laid.lines.len(), 1);
                let want = if adv > width + 1e-9 {
                    0.0
                } else {
                    match halign {
                        0 => 0.0,
                        1 => (width - adv) / 2.0,
                        _ => width - adv,
                    }
                };
                close(laid.lines[0].x, want);
                close(laid.lines[0].width, adv);
            }
        }
    }
    let p = ParaFormat { halign: 1, ind_left: 0.02, ..ParaFormat::default() };
    close(lay_text(&db, "M", &cf("Letter", 12.0), &p, &block, Some(0.15)).lines[0].x, 0.02);
    let p = ParaFormat { flags: 1, halign: 1, ind_left: 0.02, ..ParaFormat::default() };
    close(lay_text(&db, "M", &cf("Letter", 12.0), &p, &block, Some(0.15)).lines[0].x, 0.15 - 0.02 - m);
}

#[test]
fn a_space_takes_a_line_of_its_own_in_a_block_too_narrow_for_two_characters() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let laid = lay_text(&db, "AB CD", &tenth(), &left(), &block, Some(0.0));
    assert_eq!(laid.lines.len(), 5);
    let texts: Vec<String> = laid.lines.iter().map(|l| line_text("AB CD", l)).collect();
    assert_eq!(texts, ["A", "B", " ", "C", "D"]);
    let counts: Vec<usize> = laid.lines.iter().map(glyph_count).collect();
    assert_eq!(counts, [1, 1, 0, 1, 1]);
    let b = baselines(&laid);
    for pair in b.windows(2) {
        close(pair[0] - pair[1], 0.12);
    }
    close(laid.lines[2].width, 0.0);
    for idx in [0usize, 1, 3, 4] {
        close(laid.lines[idx].width, 0.1);
    }
}

#[test]
fn a_wide_kept_whole_line_of_several_characters_is_centred_as_before() {
    let db = letter_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), whole_words: true, ..BlockFormat::default() };
    let p = ParaFormat { halign: 1, ..ParaFormat::default() };
    let laid = lay_text(&db, "MMMM", &cf("Letter", 12.0), &p, &block, Some(0.15));
    let line = &laid.lines[0];
    let width = 4.0 * pt(12.0);
    close(line.width, width);
    close(line.x, (0.15 - width) / 2.0);
}

#[test]
fn a_block_measured_by_the_font_keeps_its_alignment_and_space_wrap() {
    let db = letter_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), font_lines: true, ..BlockFormat::default() };
    let p = ParaFormat { halign: 1, ..ParaFormat::default() };
    let laid = lay_text(&db, "M", &cf("Letter", 12.0), &p, &block, Some(0.15));
    close(laid.lines[0].x, (0.15 - pt(12.0)) / 2.0);
    let laid = lay_text(&em_db(), "AB CD", &tenth(), &left(), &block, Some(0.0));
    assert_eq!(laid.lines.len(), 4);
}

#[test]
fn para_justifying_stretches_gaps_on_every_line_but_the_last_and_4_stretches_it_too() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let t = "aa bb cc dd ee ff";
    let line = |halign: u8, n: usize| {
        let p = ParaFormat { halign, ..ParaFormat::default() };
        let laid = lay_text(&db, t, &tenth(), &p, &block, Some(1.0));
        (laid.lines.len(), laid.lines[n].x, laid.lines[n].width)
    };
    // With 1.0 to fill: "aa bb cc" (0.8), "dd ee ff" (0.8). Justified, the first line spans the whole measure, the last does not.
    for halign in [3u8, 6, 7, 8] {
        let (n, x, w) = line(halign, 0);
        assert_eq!(n, 2);
        close(x, 0.0);
        close(w, 1.0);
        let (_, lx, lw) = line(halign, 1);
        close(lx, 0.0);
        close(lw, 0.8);
    }
    let (_, x, w) = line(4, 1);
    close(x, 0.0);
    close(w, 1.0);
}

#[test]
fn a_justified_line_with_one_word_cannot_be_stretched() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 3, ..ParaFormat::default() };
    let laid = lay_text(&db, "aaaa\nbbbb", &tenth(), &p, &block, Some(1.0));
    close(laid.lines[0].width, 0.4);
}

#[test]
fn distributed_spreads_every_gap_across_the_line() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let laid = lay_text(&db, "ab cd", &tenth(), &p, &block, Some(2.0));
    let line = &laid.lines[0];
    let g = glyphs(line);
    assert_eq!(g.len(), 5);
    close(line.x, 0.0);
    close(line.width, 2.0);
    close(g[0].x, 0.0);
    let want = (2.0 - 0.5) / 4.0;
    for pair in g.windows(2) {
        close(pair[1].x - (pair[0].x + pair[0].advance), want);
    }
    let last = g[4];
    close(last.x + last.advance, 2.0);
}

#[test]
fn distributed_spreads_the_last_line_where_justified_leaves_it() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let text = "ab cd\u{2028}ef";
    let laid = lay_text(&db, text, &tenth(), &ParaFormat { halign: 4, ..ParaFormat::default() }, &block, Some(2.0));
    assert_eq!(laid.lines.len(), 2);
    close(laid.lines[0].width, 2.0);
    close(laid.lines[1].width, 2.0);
    let second = glyphs(&laid.lines[1]);
    assert_eq!(second.len(), 2);
    close(second[0].x, 0.0);
    close(second[1].x, 0.1 + (2.0 - 0.2));
    close(second[1].x + second[1].advance, 2.0);
    // Justified: the first line as before, the last line short.
    let laid = lay_text(&db, text, &tenth(), &ParaFormat { halign: 3, ..ParaFormat::default() }, &block, Some(2.0));
    assert_eq!(laid.lines.len(), 2);
    let first = glyphs(&laid.lines[0]);
    for (glyph, wanted) in first.iter().zip([0.0, 0.1, 0.2, 1.8, 1.9]) {
        close(glyph.x, wanted);
    }
    close(laid.lines[0].width, 2.0);
    close(laid.lines[1].width, 0.2);
    close(laid.lines[1].x, 0.0);
}

#[test]
fn distributed_centres_a_lone_letter_a_full_line_and_trailing_spaces() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let lone = lay_text(&db, "a", &tenth(), &p, &block, Some(2.0));
    close(lone.lines[0].x, 0.95);
    close(lone.lines[0].width, 0.1);
    close(glyphs(&lone.lines[0])[0].x, 0.95);
    let he = diacraft_fonts::synth::SynthFont::new("He").chars("אבגד", 1000).ascii(1000);
    let he_db = crate::db(std::slice::from_ref(&he));
    let rtl = ParaFormat { flags: 1, halign: 4, ..ParaFormat::default() };
    let centred = lay_text(&he_db, "א", &CharFormat { size: 0.1, ..cf("He", 0.0) }, &rtl, &block, Some(2.0));
    close(centred.lines[0].x, 0.95);
    close(centred.lines[0].width, 0.1);
    let exact = lay_text(&db, "ab", &tenth(), &p, &block, Some(0.2));
    close(exact.lines[0].width, 0.2);
    close(glyphs(&exact.lines[0])[1].x, 0.1);
    let over = lay_text(&db, "a", &tenth(), &p, &block, Some(0.05));
    close(over.lines[0].width, 0.1);
    close(over.lines[0].x, 0.0);
    let trailing = lay_text(&db, "ab   ", &tenth(), &p, &block, Some(2.0));
    let g = glyphs(&trailing.lines[0]);
    assert_eq!(g.len(), 2);
    close(trailing.lines[0].width, 2.0);
    close(g[1].x, 1.9);
    close(g[1].x + g[1].advance, 2.0);
}

#[test]
fn distributed_spreads_hebrew_letters_and_only_the_spaces_of_arabic() {
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { flags: 1, halign: 4, ..ParaFormat::default() };
    let he = diacraft_fonts::synth::SynthFont::new("He").chars("אבגד", 1000).ascii(1000);
    let he_db = crate::db(std::slice::from_ref(&he));
    let c = CharFormat { size: 0.1, ..cf("He", 0.0) };
    let laid = lay_text(&he_db, "אב גד", &c, &p, &block, Some(2.0));
    let line = &laid.lines[0];
    close(line.x, 0.0);
    close(line.width, 2.0);
    let g = glyphs(line);
    assert_eq!(g.len(), 5);
    close(g[0].x, 0.0);
    let want = (2.0 - 0.5) / 4.0;
    for pair in g.windows(2) {
        close(pair[1].x - (pair[0].x + pair[0].advance), want);
    }
    let last = g[4];
    close(last.x + last.advance, 2.0);
    assert_eq!(last.chars, 0..1);
    let ar = diacraft_fonts::synth::SynthFont::new("Ar").chars("ابتثجحخد", 1000).ascii(1000);
    let ar_db = crate::db(std::slice::from_ref(&ar));
    let ca = CharFormat { size: 0.1, ..cf("Ar", 0.0) };
    let laid = lay_text(&ar_db, "ابت ث", &ca, &p, &block, Some(1.0));
    let line = &laid.lines[0];
    close(line.width, 1.0);
    let g = glyphs(line);
    assert_eq!(g.len(), 5);
    let gaps: Vec<f64> = g.windows(2).map(|pair| pair[1].x - (pair[0].x + pair[0].advance)).collect();
    close(gaps[0], 0.0);
    close(gaps[1], 0.5);
    close(gaps[2], 0.0);
    close(gaps[3], 0.0);
}

#[test]
fn distributed_gap_comes_on_top_of_another_size_and_letterspace() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let a = CharFormat { size: 0.1, ..cf("Em", 0.0) };
    let b = CharFormat { size: 0.2, letterspace: 0.05, ..cf("Em", 0.0) };
    let laid = lay_out(&[run("ab", &a, &p), run(" cd", &b, &p)], &block, Some(2.15), &db);
    let g = glyphs(&laid.lines[0]);
    assert_eq!(g.len(), 5);
    close(g[0].advance, 0.1);
    close(g[1].advance, 0.1);
    close(g[2].advance, 0.2);
    close(g[3].advance, 0.2);
    close(g[4].advance, 0.2);
    close(g[1].x - (g[0].x + g[0].advance), 0.3);
    close(g[2].x - (g[1].x + g[1].advance), 0.3);
    close(g[3].x - (g[2].x + g[2].advance), 0.35);
    close(g[4].x - (g[3].x + g[3].advance), 0.35);
    close(g[4].x + g[4].advance, 2.1);
    close(laid.lines[0].width, 2.15);
}

#[test]
fn distributed_caret_after_a_letter_stands_at_the_next_letters_start() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let c = CharFormat { letterspace: 0.05, ..tenth() };
    let laid = lay_text(&db, "abcd", &c, &p, &block, Some(1.0));
    let g = glyphs(&laid.lines[0]);
    assert_eq!(g.len(), 4);
    let gap = (1.0 - 4.0 * 0.15) / 3.0;
    close(g[3].x, g[2].x + g[2].advance + 0.05 + gap);
    close(g[3].x, 0.85);
    assert!((g[3].x - (g[2].x + g[2].advance + gap)).abs() > 1e-6);
}

#[test]
fn distributed_underline_runs_from_the_first_letter_to_the_last() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let c = CharFormat { style: style::UNDERLINE, ..tenth() };
    let laid = lay_text(&db, "abcd", &c, &p, &block, Some(2.0));
    let line = &laid.lines[0];
    let under = line.decorations.iter().find(|d| d.kind == DecorationKind::Underline).expect("an underline");
    close(under.x0, 0.0);
    close(under.x1, 2.0);
    close(line.width, 2.0);
}

#[test]
fn distributed_gives_no_gap_to_a_ligature_or_a_zero_width_letter() {
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let mut lig = diacraft_fonts::synth::SynthFont::new("Lig").ascii(1000);
    (lig.ligatures, lig.ligature_feature) = (vec![('f', 'i', 1500)], *b"rlig");
    let laid = lay_text(&crate::db(&[lig]), "fi x", &CharFormat { size: 0.1, ..cf("Lig", 0.0) }, &p, &block, Some(1.35));
    let g = glyphs(&laid.lines[0]);
    assert_eq!(g.len(), 3);
    close(g[0].x, 0.0);
    close(g[0].advance, 0.15);
    close(g[1].x, 0.65);
    close(g[2].x, 1.25);
    close(g[2].x + g[2].advance, 1.35);
    let zero = diacraft_fonts::synth::SynthFont::new("Zero").ascii(1000).chars("\u{200B}", 0);
    let laid = lay_text(&crate::db(&[zero]), "a\u{200B}b", &CharFormat { size: 0.1, ..cf("Zero", 0.0) }, &p, &block, Some(1.0));
    let g: Vec<&PlacedGlyph> = glyphs(&laid.lines[0]).into_iter().filter(|g| g.advance > 0.0).collect();
    assert_eq!(g.len(), 2);
    close(g[0].x, 0.0);
    close(g[1].x, 0.9);
    close(g[1].x + g[1].advance, 1.0);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "a line of at most ten glyphs and random room in thousandths fit f64")]
fn distributed_advances_and_gaps_sum_to_the_room_over_two_hundred_lines() {
    let db = em_db();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 4, ..ParaFormat::default() };
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let next = |state: &mut u64| {
        *state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        usize::try_from(*state >> 33).unwrap_or(0)
    };
    for case in 0..200 {
        let tail = 2 + next(&mut state) % 8;
        let mut text = String::from(if next(&mut state) % 2 == 0 { "a" } else { "b" });
        text.push(if next(&mut state) % 2 == 0 { 'a' } else { 'b' });
        for _ in 0..tail {
            let chars = ['a', 'b', 'c', ' ', ' '];
            text.push(chars[next(&mut state) % chars.len()]);
        }
        let drawn = text.trim_end_matches(' ').chars().count();
        let natural = drawn as f64 * 0.1;
        let room = natural + 0.2 + (next(&mut state) % 1000) as f64 / 1000.0;
        let laid = lay_text(&db, &text, &tenth(), &p, &block, Some(room));
        assert_eq!(laid.lines.len(), 1, "case {case}: one line for {text:?}");
        let line = &laid.lines[0];
        let g = glyphs(line);
        assert_eq!(g.len(), drawn, "case {case}: glyphs for {text:?}");
        let advance: f64 = g.iter().map(|glyph| glyph.advance).sum();
        let mut gaps = Vec::with_capacity(g.len().saturating_sub(1));
        for pair in g.windows(2) {
            gaps.push(pair[1].x - (pair[0].x + pair[0].advance));
        }
        let want = (room - advance) / (g.len() - 1) as f64;
        let mut total = advance;
        for (at, gap) in gaps.iter().enumerate() {
            assert!((gap - want).abs() < 1e-6, "case {case}: gap {at} is {gap}, wanted {want}");
            total += gap;
        }
        assert!((total - room).abs() < 1e-6, "case {case}: advances and gaps make {total}, room {room}");
        close(line.x, 0.0);
        close(line.width, room);
        let last = g[g.len() - 1];
        close(last.x + last.advance, room);
    }
}

#[test]
fn the_paragraph_takes_its_format_from_the_run_holding_its_last_character() {
    // A pp inside a paragraph sets the whole paragraph.
    let db = em_db();
    let c = tenth();
    let block = BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() };
    let row0 = ParaFormat { halign: 0, ..ParaFormat::default() };
    let row1 = ParaFormat { halign: 2, ..ParaFormat::default() };
    // `<pp 0/>a<pp 1/>b` LF: one paragraph, on row 1.
    let laid = lay_out(&[run("a", &c, &row0), run("b\n", &c, &row1)], &block, Some(1.0), &db);
    assert_eq!(laid.lines.len(), 1);
    close(laid.lines[0].x, 1.0 - 0.2);
    // `<pp 0/>a LF b LF <pp 1/>c LF`: a and b on row 0, c on row 1.
    let laid = lay_out(&[run("a\nb\n", &c, &row0), run("c\n", &c, &row1)], &block, Some(1.0), &db);
    assert_eq!(laid.lines.len(), 3);
    close(laid.lines[0].x, 0.0);
    close(laid.lines[1].x, 0.0);
    close(laid.lines[2].x, 0.9);
}

#[test]
fn flags_a_right_to_left_paragraph_orders_its_letters_right_to_left() {
    // Only 1 is right to left, so Hebrew letters, which are right to left anyway, make the order visible in `gid`s.
    let he = diacraft_fonts::synth::SynthFont::new("He").chars("אבג", 1000).ascii(1000);
    let db = crate::db(std::slice::from_ref(&he));
    let c = CharFormat { size: 0.1, ..cf("He", 0.0) };
    let block = BlockFormat { vertical_align: 0, height: Some(1.0), ..BlockFormat::default() };
    let p = ParaFormat { halign: 0, ..ParaFormat::default() };
    let laid = lay_text(&db, "אבג", &c, &p, &block, Some(2.0));
    let order: Vec<u32> = crate::gids(&laid.lines[0]);
    // Right to left on the page: the first letter typed is rightmost, so drawn last from the left.
    assert_eq!(order, vec![u32::from(he.gid('ג')), u32::from(he.gid('ב')), u32::from(he.gid('א'))]);
    // Latin letters before it, base direction left to right: `a` first from the left.
    let laid = lay_text(&db, "aאב", &c, &p, &block, Some(2.0));
    let order = crate::gids(&laid.lines[0]);
    assert_eq!(order[0], u32::from(he.gid('a')));
    // 2 is left to right for drawing, as 0.
    let two = ParaFormat { flags: 2, halign: 0, ..ParaFormat::default() };
    let laid = lay_text(&db, "aאב", &c, &two, &block, Some(2.0));
    assert_eq!(crate::gids(&laid.lines[0])[0], u32::from(he.gid('a')));
    // Flags 1: the base direction is right to left, so the Latin letter, first typed, ends up at the far right of the run, and
    // the paragraph mirrors (which replaced the rule that alignment 0 keeps its side): alignment 0 puts the
    // line against the start edge, the right, and 2 against the left.
    let rtl = ParaFormat { flags: 1, halign: 0, ..ParaFormat::default() };
    let laid = lay_text(&db, "aאב", &c, &rtl, &block, Some(2.0));
    assert_eq!(crate::gids(&laid.lines[0]), vec![u32::from(he.gid('ב')), u32::from(he.gid('א')), u32::from(he.gid('a'))]);
    close(laid.lines[0].x, 2.0 - 0.3);
    assert!(laid.lines[0].rtl);
    let rtl_left = ParaFormat { flags: 1, halign: 2, ..ParaFormat::default() };
    close(lay_text(&db, "aאב", &c, &rtl_left, &block, Some(2.0)).lines[0].x, 0.0);
}

#[test]
fn the_line_text_slicing_helper_agrees_with_the_range() {
    let db = em_db();
    let laid = lay_text(&db, "ab\ncd", &tenth(), &left(), &BlockFormat::default(), Some(1.0));
    assert_eq!(laid.lines.iter().map(|l| line_text("ab\ncd", l)).collect::<Vec<_>>(), vec!["ab".to_owned(), "cd".to_owned()]);
}
