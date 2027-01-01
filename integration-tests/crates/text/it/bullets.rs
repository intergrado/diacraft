//! Bullets.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, FontStyle, HANDWRITING_FAMILY};
use diacraft_text::{BlockFormat, CharFormat, Laid, Note, ParaFormat, Rgba, lay_out, work};

use crate::{baselines, cf, close, db, left, pt, run};

fn block() -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(2.0), ..BlockFormat::default() }
}

fn text_face() -> SynthFont {
    SynthFont::new("Em").ascii(1000)
}

/// A face with the marks the last column names, 1,000 units wide each.
fn marks(name: &str) -> SynthFont {
    SynthFont::new(name).chars("\u{2022}\u{25AA}\u{25A1}\u{2756}\u{27A2}\u{2713}", 1000)
}

fn bullet_para(bullet: u8) -> ParaFormat {
    ParaFormat { bullet, halign: 0, ..ParaFormat::default() }
}

fn lay(db: &FontDb, runs: &[diacraft_text::Run]) -> Laid {
    lay_out(runs, &block(), Some(5.0), db)
}

fn tenth() -> CharFormat {
    CharFormat { size: 0.1, ..cf("Em", 0.0) }
}

fn glyph_in(laid: &Laid, line: usize) -> (u32, String) {
    let b = laid.lines[line].bullet.as_ref().expect("a bullet");
    (b.glyphs[0].gid, b.face.family().to_owned())
}

#[test]
fn bul_a_table_face_absent_draws_the_last_column_in_a_stand_in() {
    // No `Symbol` on the machine: U+2022 in a face that has it. Drawing the code 0xB7 as a Latin-1 letter is the naive answer.
    let m = marks("Marks");
    let db = db(&[text_face(), m.clone()]);
    let laid = lay(&db, &[run("a", &tenth(), &bullet_para(1))]);
    assert_eq!(glyph_in(&laid, 0), (u32::from(m.gid('\u{2022}')), "Marks".to_owned()));
    for (bullet, ch) in [(3u8, '\u{25AA}'), (4, '\u{25A1}'), (5, '\u{2756}'), (6, '\u{27A2}'), (7, '\u{2713}')] {
        let laid = lay(&db, &[run("a", &tenth(), &bullet_para(bullet))]);
        assert_eq!(glyph_in(&laid, 0).0, u32::from(m.gid(ch)), "bullet {bullet}");
    }
}

#[test]
fn bul_a_table_face_present_gives_its_own_code() {
    // A `Symbol` face on the machine, whose bullet is at its private-use code point for 0xB7.
    let symbol = SynthFont::new("Symbol").chars("\u{F0B7}", 1000);
    let db = db(&[text_face(), marks("Marks"), symbol.clone()]);
    let laid = lay(&db, &[run("a", &tenth(), &bullet_para(1))]);
    assert_eq!(glyph_in(&laid, 0), (u32::from(symbol.gid('\u{F0B7}')), "Symbol".to_owned()));
}

#[test]
fn bul_bullet_two_is_a_lower_case_o_in_a_monospace_face_and_not_a_diamond() {
    let mono = SynthFont::new("Liberation Mono").ascii(600).chars("\u{25C6}", 600);
    let db = db(&[text_face(), mono.clone()]);
    let laid = lay(&db, &[run("a", &tenth(), &bullet_para(2))]);
    assert_eq!(glyph_in(&laid, 0), (u32::from(mono.gid('o')), "Liberation Mono".to_owned()));
    // Where the named face is there, the same letter.
    let courier = SynthFont::new("Courier New").ascii(600);
    let db = crate::db(&[text_face(), courier.clone()]);
    let laid = lay(&db, &[run("a", &tenth(), &bullet_para(2))]);
    assert_eq!(glyph_in(&laid, 0), (u32::from(courier.gid('o')), "Courier New".to_owned()));
}

#[test]
fn bul_a_string_replaces_the_mark_and_a_font_the_face() {
    let some = SynthFont::new("Some Face").ascii(500);
    let other = SynthFont::new("Other Face").ascii(500);
    let db = db(&[some.clone(), other.clone(), marks("Marks")]);
    let c = CharFormat { size: 0.1, ..cf("Other Face", 0.0) };
    let p = ParaFormat { bullet: 1, bullet_string: ">>".into(), bullet_font: "Some Face".into(), halign: 0, ..ParaFormat::default() };
    let laid = lay(&db, &[run("a", &c, &p)]);
    let b = laid.lines[0].bullet.as_ref().expect("bullet");
    assert_eq!(b.face.family(), "Some Face");
    assert_eq!(b.glyphs.iter().map(|g| g.gid).collect::<Vec<_>>(), vec![u32::from(some.gid('>')); 2]);
    // BulletFont 0: the first character's face.
    let p = ParaFormat { bullet_font: "0".into(), ..p };
    assert_eq!(lay(&db, &[run("a", &c, &p)]).lines[0].bullet.as_ref().expect("bullet").face.family(), "Other Face");
    // Bullet 0 with a string: no bullet.
    let p = ParaFormat { bullet: 0, ..p };
    assert!(lay(&db, &[run("a", &c, &p)]).lines[0].bullet.is_none());
    // An empty string takes the table's mark.
    let p = ParaFormat { bullet: 1, bullet_string: String::new(), bullet_font: String::new(), halign: 0, ..ParaFormat::default() };
    assert!(lay(&db, &[run("a", &c, &p)]).lines[0].bullet.is_some());
}

#[test]
fn bul_the_bullet_size_and_where_the_text_starts() {
    let m = marks("Marks");
    let db = db(&[text_face(), m]);
    let c = CharFormat { size: pt(10.0), ..cf("Em", 0.0) };
    let size_of = |bullet_size: f64| {
        let p = ParaFormat { bullet_size, ..bullet_para(1) };
        lay(&db, &[run("a", &c, &p)]).lines[0].bullet.as_ref().expect("bullet").size
    };
    close(size_of(-0.8), pt(8.0));
    close(size_of(0.25), pt(18.0));
    close(size_of(-1.0), pt(10.0));
    close(size_of(0.0), pt(10.0));
    // When TextPosAfterBullet is 0 or less, the text starts at the next stop right of the bullet's start (0.5 inch here, the default step), and where the cell says otherwise.
    let start_of = |gap: f64| {
        let p = ParaFormat { text_pos_after_bullet: gap, ..bullet_para(1) };
        let laid = lay(&db, &[run("a", &c, &p)]);
        let bullet_x = laid.lines[0].bullet.as_ref().expect("bullet").glyphs[0].x;
        (laid.lines[0].runs[0].glyphs[0].x - bullet_x, laid.lines[0].x)
    };
    close(start_of(0.0).0, 0.5);
    close(start_of(-0.3).0, 0.5);
    close(start_of(0.5).0, 0.5);
    // 0.001 is less than the bullet is wide (10 points), so the text follows the bullet at once.
    close(start_of(0.001).0, pt(10.0));
}

#[test]
fn bul_a_bullet_larger_than_the_text_counts_in_the_height_of_its_lines() {
    let db = db(&[text_face(), marks("Marks")]);
    let twelve = cf("Em", 12.0);
    let p = ParaFormat { bullet_size: -1.8, ..bullet_para(1) };
    let laid = lay(&db, &[run("a\nb\nc", &twelve, &p)]);
    assert_eq!(laid.lines.len(), 3);
    close(laid.lines[0].height, pt(25.92));
    let b = baselines(&laid);
    close(b[0] - b[1], pt(25.92));
    close(b[1] - b[2], pt(25.92));
    let p20 = ParaFormat { bullet_size: 20.0 / 72.0, ..bullet_para(1) };
    let laid = lay(&db, &[run("a\nb", &twelve, &p20)]);
    close(laid.lines[0].height, pt(24.0));
    let b = baselines(&laid);
    close(b[0] - b[1], pt(24.0));
    let small = ParaFormat { bullet_size: -0.8, ..bullet_para(1) };
    let laid = lay(&db, &[run("a\nb", &twelve, &small)]);
    close(laid.lines[0].height, pt(14.4));
    let b = baselines(&laid);
    close(b[0] - b[1], pt(14.4));
    let laid = lay(&db, &[run("a\u{2028}b\u{2028}c\nd\u{2028}e\u{2028}f", &twelve, &p)]);
    assert_eq!(laid.lines.len(), 6);
    assert!(laid.lines[0].bullet.is_some() && laid.lines[1].bullet.is_none());
    assert!(laid.lines[2].bullet.is_none() && laid.lines[3].bullet.is_some());
    assert!(laid.lines[4].bullet.is_none() && laid.lines[5].bullet.is_none());
    let b = baselines(&laid);
    for (pair, want) in b.windows(2).zip([17.28, 14.4, 23.04, 17.28, 14.4]) {
        close(pair[0] - pair[1], pt(want));
    }
    let fixed = ParaFormat { bullet: 1, bullet_size: -1.8, sp_line: 0.5, ..left() };
    let laid = lay(&db, &[run("a\nb", &twelve, &fixed)]);
    let b = baselines(&laid);
    close(b[0] - b[1], 0.5);
    let laid = lay(&db, &[run("a", &twelve, &p)]);
    let line = &laid.lines[0];
    close(line.bullet.as_ref().expect("a bullet").glyphs[0].y, line.baseline);
}

#[test]
fn bul_the_bullet_takes_the_colour_of_the_paragraphs_first_run() {
    let db = db(&[text_face(), marks("Marks")]);
    let green = CharFormat { color: Rgba { r: 0, g: 255, b: 0, a: 255 }, size: 0.1, ..cf("Em", 0.0) };
    let red = CharFormat { color: Rgba { r: 255, g: 0, b: 0, a: 255 }, size: 0.1, ..cf("Em", 0.0) };
    let laid = lay(&db, &[run("ab", &green, &bullet_para(1)), run("cd", &red, &bullet_para(1))]);
    let b = laid.lines[0].bullet.as_ref().expect("bullet");
    assert_eq!((b.color.r, b.color.g, b.color.b), (0, 255, 0));
}

#[test]
fn bullet_every_paragraph_of_a_run_gets_its_own_bullet() {
    let db = db(&[text_face(), marks("Marks")]);
    let laid = lay(&db, &[run("a\nb\n", &tenth(), &bullet_para(1))]);
    assert_eq!(laid.lines.len(), 2);
    assert!(laid.lines.iter().all(|l| l.bullet.is_some()));
}

#[test]
fn only_a_paragraphs_first_line_has_a_bullet_and_the_first_line_alone_is_pushed_in() {
    let db = db(&[text_face(), marks("Marks")]);
    let p = ParaFormat { ind_left: 0.5, ind_first: -0.5, text_pos_after_bullet: 0.5, ..bullet_para(1) };
    let laid = lay_out(&[run("aaaa bbbb cccc dddd", &tenth(), &p)], &block(), Some(1.2), &db);
    assert!(laid.lines.len() >= 2);
    assert!(laid.lines[0].bullet.is_some() && laid.lines[1].bullet.is_none());
    // A hanging bullet: the mark at the margin, the first line's text where the later lines' text is.
    let bullet_x = laid.lines[0].bullet.as_ref().expect("bullet").glyphs[0].x;
    close(bullet_x, 0.0);
    close(laid.lines[0].runs[0].glyphs[0].x, 0.5);
    close(laid.lines[1].x, 0.5);
}

#[test]
fn a_bullet_above_seven_with_no_string_draws_none_and_one_with_a_string_draws_the_string() {
    let db = db(&[text_face()]);
    let p = ParaFormat { bullet: 9, halign: 0, ..ParaFormat::default() };
    assert!(lay(&db, &[run("a", &tenth(), &p)]).lines[0].bullet.is_none());
    let p = ParaFormat { bullet_string: "*".into(), ..p };
    assert!(lay(&db, &[run("a", &tenth(), &p)]).lines[0].bullet.is_some());
}

#[test]
fn a_bullet_no_face_can_draw_is_a_missing_glyph_box_and_never_a_failure() {
    let db = db(&[text_face()]);
    let laid = lay(&db, &[run("a", &tenth(), &bullet_para(5))]);
    assert_eq!(glyph_in(&laid, 0).0, 0);
    // The box is drawn for a bullet as for a letter, and the layout says so the same way.
    assert_eq!(laid.notes, vec![diacraft_text::Note::MissingGlyphs { clusters: 1 }]);
    // A bullet a face can draw says nothing.
    let marks = db_with_marks();
    assert!(lay(&marks, &[run("a", &tenth(), &bullet_para(1))]).notes.is_empty());
}

fn db_with_marks() -> FontDb {
    db(&[text_face(), marks("Marks")])
}

#[test]
fn bullet_paragraphs_use_their_text_when_the_bullet_is_empty_line() {
    let db = db(&[text_face(), marks("Marks")]);
    let laid = lay(&db, &[run("\n", &tenth(), &bullet_para(1))]);
    assert_eq!(laid.lines.len(), 1);
}

#[test]
fn textposafterbullet_a_gap_on_a_paragraph_with_no_bullet_changes_nothing() {
    let db = db(&[text_face(), marks("Marks")]);
    let plain = ParaFormat { bullet: 0, text_pos_after_bullet: 0.5, halign: 0, ..ParaFormat::default() };
    let laid = lay(&db, &[run("a", &tenth(), &plain)]);
    assert!(laid.lines[0].bullet.is_none());
    close(laid.lines[0].runs[0].glyphs[0].x, 0.0);
    close(laid.lines[0].x, 0.0);
}

#[test]
fn the_search_for_the_mark_of_a_bullet_is_one_of_the_searches_of_the_block() {
    // No `Symbol` on the machine, and the face of the text has no U+2022: the mark is searched for. The text itself needs no search.
    let db = db(&[text_face(), marks("Marks")]);
    work::reset();
    let laid = lay(&db, &[run("a", &tenth(), &bullet_para(1))]);
    assert_eq!(glyph_in(&laid, 0).1, "Marks");
    assert_eq!(work::face_searches(), 1);
}

#[test]
fn a_bullet_string_in_a_named_face_that_lacks_the_sign_is_drawn_in_dejavu_sans() {
    let db = FontDb::bundled();
    let dejavu = db.pick("DejaVu Sans", FontStyle::default());
    let text = CharFormat { size: 0.1, ..cf("DejaVu Sans", 0.0) };
    for sign in ['\u{25CF}', '\u{25A0}', '\u{25B6}', '\u{2713}'] {
        let glyph = dejavu.glyph_for(sign);
        assert_ne!(glyph, 0, "DejaVu Sans has {sign}");
        for named in ["StarSymbol", "OpenSymbol", "No Such Face"] {
            let p = ParaFormat { bullet: 1, bullet_string: sign.to_string(), bullet_font: named.into(), halign: 0, ..ParaFormat::default() };
            let laid = lay(&db, &[run("a", &text, &p)]);
            let b = laid.lines[0].bullet.as_ref().expect("the string is a bullet");
            assert_eq!((b.face.family(), b.glyphs[0].gid), ("DejaVu Sans", glyph), "{sign} in {named}");
            assert!(!laid.notes.iter().any(|n| matches!(n, Note::MissingGlyphs { .. })), "{sign} in {named}: {:?}", laid.notes);
        }
    }
}

#[test]
fn a_bullet_string_that_the_named_face_draws_keeps_that_face() {
    let db = FontDb::bundled();
    let hack = db.pick("Hack", FontStyle::default());
    let p = ParaFormat { bullet: 1, bullet_string: "ab".into(), bullet_font: "Hack".into(), halign: 0, ..ParaFormat::default() };
    let text = CharFormat { size: 0.1, ..cf("DejaVu Sans", 0.0) };
    let laid = lay(&db, &[run("a", &text, &p)]);
    let b = laid.lines[0].bullet.as_ref().expect("bullet");
    assert_eq!(b.face.family(), "Hack");
    assert_eq!(b.glyphs.iter().map(|g| g.gid).collect::<Vec<_>>(), vec![hack.glyph_for('a'), hack.glyph_for('b')]);
    assert!(!laid.notes.iter().any(|n| matches!(n, Note::MissingGlyphs { .. })));
}

#[test]
fn a_bullet_string_that_no_built_in_face_draws_is_one_missing_sign() {
    let db = FontDb::bundled();
    let p = ParaFormat { bullet: 1, bullet_string: "\u{E000}".into(), bullet_font: "StarSymbol".into(), halign: 0, ..ParaFormat::default() };
    let text = CharFormat { size: 0.1, ..cf("DejaVu Sans", 0.0) };
    let laid = lay(&db, &[run("a", &text, &p)]);
    let b = laid.lines[0].bullet.as_ref().expect("bullet");
    assert_eq!(b.glyphs[0].gid, 0);
    assert_eq!(laid.notes.iter().filter(|n| matches!(n, Note::MissingGlyphs { .. })).count(), 1);
    assert!(laid.notes.contains(&Note::MissingGlyphs { clusters: 1 }));
}

#[test]
fn a_bullet_string_with_no_named_face_is_drawn_from_a_face_that_has_the_sign() {
    let db = FontDb::bundled();
    let text = CharFormat { size: 0.1, ..cf("Ubuntu Light", 0.0) };
    for sign in ['\u{25CF}', '\u{25A0}', '\u{25B6}', '\u{2713}'] {
        let p = ParaFormat { bullet: 1, bullet_string: sign.to_string(), halign: 0, ..ParaFormat::default() };
        let laid = lay(&db, &[run("a", &text, &p)]);
        let b = laid.lines[0].bullet.as_ref().expect("bullet");
        assert_ne!(b.face.family(), "Ubuntu Light", "{sign}");
        assert_ne!(b.glyphs[0].gid, 0, "{sign}");
        assert_eq!(b.glyphs[0].gid, b.face.glyph_for(sign), "{sign}");
        assert!(!laid.notes.iter().any(|n| matches!(n, Note::MissingGlyphs { .. })), "{sign}: {:?}", laid.notes);
    }
}

#[test]
fn a_handwritten_bullet_string_keeps_its_face_where_it_has_the_sign_and_takes_another_where_it_lacks_it() {
    let db = FontDb::bundled();
    let dejavu = db.pick("DejaVu Sans", FontStyle::default());
    let text = CharFormat { size: 0.1, ..cf("DejaVu Sans", 0.0) };
    let lay_hand = |string: &str| {
        let p = ParaFormat { bullet: 1, bullet_string: string.into(), halign: 0, ..ParaFormat::default() };
        let block = BlockFormat { vertical_align: 0, height: Some(2.0), handwritten: true, ..BlockFormat::default() };
        lay_out(&[run("a", &text, &p)], &block, Some(5.0), &db)
    };
    let kept = lay_hand("*");
    let b = kept.lines[0].bullet.as_ref().expect("bullet");
    assert_eq!(b.face.family(), HANDWRITING_FAMILY);
    assert!(b.by_hand);
    let moved = lay_hand("\u{2192}");
    let b = moved.lines[0].bullet.as_ref().expect("bullet");
    assert_eq!(b.face.family(), "DejaVu Sans");
    assert_eq!(b.glyphs[0].gid, dejavu.glyph_for('\u{2192}'));
    assert!(!b.by_hand);
    assert!(!moved.notes.iter().any(|n| matches!(n, Note::MissingGlyphs { .. })));
}

/// The first line's words, measured from the bullet's left edge, of `text` in a box `width` wide with no margins and a default step of `step`.
fn words_start(db: &FontDb, p: &ParaFormat, step: f64, width: f64) -> f64 {
    let block = BlockFormat { default_tab_stop: step, ..block() };
    let laid = lay_out(&[run("a", &tenth(), p)], &block, Some(width), db);
    let bullet_x = laid.lines[0].bullet.as_ref().expect("bullet").glyphs[0].x;
    laid.lines[0].runs[0].glyphs[0].x - bullet_x
}

#[test]
fn bul_r4_the_first_line_starts_at_the_next_stop_and_the_later_lines_at_ind_left() {
    let db = db(&[text_face(), marks("Marks")]);
    let laid = lay_out(&[run("aaaa bbbb cccc dddd", &tenth(), &bullet_para(1))], &block(), Some(1.2), &db);
    // The bullet at the edge and the words at the stop at 0.5: the room for the first line is 0.7, which holds one word of 0.4 and not two (0.9).
    close(laid.lines[0].bullet.as_ref().expect("bullet").glyphs[0].x, 0.0);
    close(laid.lines[0].x, 0.5);
    close(laid.lines[0].width, 0.4);
    // The later lines start at `IndLeft`, the edge here.
    close(laid.lines[1].x, 0.0);
}

#[test]
fn bul_r4_a_bullet_wider_than_the_room_to_the_stop_goes_on_to_the_next_stop_at_or_after_its_end() {
    let db = db(&[text_face(), marks("Marks")]);
    // A string of `n` letters 0.1 wide as the bullet, in the text's own face.
    let wide = |n: usize, ind_first: f64, ind_left: f64| ParaFormat { bullet_string: "M".repeat(n), ind_first, ind_left, ..bullet_para(1) };
    // Ending on the stop at 0.5: that stop. Ending past it: the next one, 1.0.
    close(words_start(&db, &wide(5, 0.0, 0.0), 0.5, 5.0), 0.5);
    close(words_start(&db, &wide(6, 0.0, 0.0), 0.5, 5.0), 1.0);
    // Wider than the hanging indent of 0.25: not at `IndLeft`, but at the next stop after the bullet's end.
    close(words_start(&db, &wide(6, -0.25, 0.25), 0.5, 5.0), 1.0);
    // `IndLeft` is a stop too, and the nearest one past the bullet's end wins: 0.8 before the step at 1.0.
    close(words_start(&db, &wide(6, -0.8, 0.8), 0.5, 5.0), 0.8);
}

#[test]
fn bul_r4_with_no_stop_to_the_right_the_words_start_a_quarter_of_an_inch_on_and_never_inside_the_bullet() {
    let db = db(&[text_face(), marks("Marks")]);
    let para = |ind_first: f64, ind_left: f64| ParaFormat { ind_first, ind_left, ..bullet_para(1) };
    for step in [0.0, -0.5] {
        close(words_start(&db, &para(0.0, 0.0), step, 5.0), 0.25);
        // `IndLeft` at the bullet's start is not to its right.
        close(words_start(&db, &para(0.0, 0.5), step, 5.0), 0.25);
        // `IndLeft` to its right is a stop, however the step is.
        close(words_start(&db, &para(-0.5, 0.5), step, 5.0), 0.5);
        let wide = ParaFormat { bullet_string: "MMMMMM".to_owned(), ..bullet_para(1) };
        close(words_start(&db, &wide, step, 5.0), 0.6);
    }
}
