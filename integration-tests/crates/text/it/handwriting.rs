//! The words of a handwritten block, the bullets, and the work it costs.

use diacraft_fonts::synth::SynthFont;
use diacraft_fonts::{FontDb, HANDWRITING_FAMILY};
use diacraft_text::{BlockFormat, CharFormat, GlyphRun, Laid, ParaFormat, Run, TabStop, lay_out, style, work};

use crate::{baselines, cf, close, left, pt, run};

/// The faces every build carries, the handwriting face among them, and `more`.
fn faces(more: &[SynthFont]) -> FontDb {
    let mut db = FontDb::bundled();
    for font in more {
        assert_eq!(db.add_font_data(font.build()).added, 1, "{} should parse", font.family);
    }
    db
}

/// The smallest size of handwriting, inches.
fn ten() -> f64 {
    pt(10.0)
}

fn block(handwritten: bool) -> BlockFormat {
    BlockFormat { vertical_align: 0, height: Some(4.0), handwritten, ..BlockFormat::default() }
}

fn lay(db: &FontDb, runs: &[Run], handwritten: bool) -> Laid {
    lay_out(runs, &block(handwritten), Some(9.0), db)
}

/// The label `text` in `format` on a handwritten page.
fn written(db: &FontDb, text: &str, format: &CharFormat) -> Laid {
    lay(db, &[run(text, format, &left())], true)
}

fn runs_of(laid: &Laid) -> Vec<&GlyphRun> {
    laid.lines.iter().flat_map(|line| &line.runs).collect()
}

/// The runs of glyphs: the text each draws and its face.
fn drawn(laid: &Laid, source: &str) -> Vec<(String, String)> {
    let chars: Vec<char> = source.chars().collect();
    let text = |run: &GlyphRun| {
        let (start, end) = run.glyphs.iter().fold((usize::MAX, 0), |(a, b), g| (a.min(g.chars.start), b.max(g.chars.end)));
        chars[start..end].iter().collect()
    };
    runs_of(laid).into_iter().map(|run| (text(run), run.face.family().to_owned())).collect()
}

fn bullet(laid: &Laid) -> &GlyphRun {
    laid.lines[0].bullet.as_ref().expect("a bullet")
}

/// The bullet's face, glyphs and size.
fn mark(laid: &Laid) -> (String, Vec<u32>, f64) {
    let mark = bullet(laid);
    (mark.face.family().to_owned(), mark.glyphs.iter().map(|g| g.gid).collect(), mark.size)
}

#[test]
fn latin_and_cyrillic_are_handwritten_and_greek_keeps_the_labels_face() {
    let db = faces(&[]);
    let text = "Žluť Привет Γειά";
    let label = cf("DejaVu Sans", 12.0);
    let hand = written(&db, text, &label);
    let own = |s: &str, face: &str| (s.to_owned(), face.to_owned());
    assert_eq!(drawn(&hand, text), [own("Žluť Привет ", HANDWRITING_FAMILY), own("Γειά", "DejaVu Sans")]);
    assert_eq!(runs_of(&hand).iter().map(|run| run.by_hand).collect::<Vec<_>>(), [true, false]);
    assert!(hand.notes.is_empty(), "{:?}", hand.notes);
    // The same label on a page that is not handwritten is all in its own face.
    let plain = lay(&db, &[run(text, &label, &left())], false);
    assert_eq!(drawn(&plain, text), [own(text, "DejaVu Sans")]);
    assert!(runs_of(&plain).iter().all(|run| !run.by_hand));
}

#[test]
fn a_small_label_is_written_at_ten_points() {
    // A lowered digit, and a letter another face draws.
    let db = faces(&[]);
    let small = cf("DejaVu Sans", 8.0);
    let lowered = CharFormat { pos: 2, ..small.clone() };
    let label = [run("Aγ", &small, &left()), run("2", &lowered, &left())];
    let sizes = |handwritten| runs_of(&lay(&db, &label, handwritten)).iter().map(|run| run.size).collect::<Vec<f64>>();
    let share = |face: &str| db.pick(face, diacraft_fonts::FontStyle::default()).script_box(false).expect("a box for lowered letters").size;
    for (handwritten, em, digit) in [(true, 10.0, HANDWRITING_FAMILY), (false, 8.0, "DejaVu Sans")] {
        let got = sizes(handwritten);
        let want = if handwritten { vec![pt(em), pt(em), pt(em) * share(digit)] } else { vec![pt(em), pt(em) * share(digit)] };
        assert_eq!(got.len(), want.len(), "{got:?}");
        got.iter().zip(want).for_each(|(got, want)| close(*got, want));
    }
    // Labels of 10 points and more keep their size, and a size of 0 draws nothing.
    for size in [10.0, 24.0] {
        close(runs_of(&written(&db, "A", &cf("DejaVu Sans", size)))[0].size, pt(size));
    }
    assert!(runs_of(&written(&db, "A", &cf("DejaVu Sans", 0.0))).iter().all(|run| run.glyphs.is_empty()));
}

#[test]
fn what_is_worked_out_from_the_size_follows_it_and_lengths_do_not() {
    let db = faces(&[]);
    let small = cf("DejaVu Sans", 8.0);
    let width = |format: &CharFormat| written(&db, "a", format).lines[0].width;
    // `FontScale` makes the letters half as wide at the same em.
    let narrow = written(&db, "a", &CharFormat { scale: 0.5, ..small.clone() });
    close(runs_of(&narrow)[0].size, ten());
    close(narrow.lines[0].width, width(&small) / 2.0);
    close(width(&small), width(&cf("DejaVu Sans", 10.0)));
    // Letter spacing is a length.
    close(width(&CharFormat { letterspace: 0.1, ..small.clone() }), width(&small) + 0.1);
    // Small capitals are a share, and so is the size of a complex script.
    let caps = written(&db, "a", &CharFormat { style: style::SMALL_CAPS, ..small.clone() });
    close(runs_of(&caps)[0].size, ten() * 0.8);
    let hebrew = |complex_size: f64| runs_of(&written(&db, "א", &CharFormat { complex_size, ..small.clone() }))[0].size;
    close(hebrew(-1.0), ten());
    close(hebrew(-1.5), pt(15.0));
    close(hebrew(-0.5), ten());
    close(hebrew(pt(9.0)), ten());
    close(hebrew(pt(11.0)), pt(11.0));
    // Lines 12 points apart for a spacing of 120 percent; a spacing in points stays.
    let apart = |sp_line: f64| {
        let lines = baselines(&lay(&db, &[run("a\nb", &small, &ParaFormat { sp_line, ..left() })], true));
        lines[0] - lines[1]
    };
    close(apart(-1.2), pt(12.0));
    close(apart(pt(20.0)), pt(20.0));
}

#[test]
fn the_carried_face_writes_whatever_the_computer_has_by_its_name() {
    // Another face named Caveat, whose `a` is twice as wide.
    let carried = faces(&[]).handwriting().expect("the carried face");
    let wide = 2.0 * carried.advance(carried.glyph_for('a'));
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "an advance in font units, far below 65,535")]
    let other = SynthFont::new(HANDWRITING_FAMILY).chars("a", (wide * 1000.0 / carried.units_per_em()).round() as u16);
    let db = faces(&[other]);
    let em = pt(20.0);
    let label = cf(HANDWRITING_FAMILY, 20.0);
    let hand = written(&db, "a", &label);
    close(hand.lines[0].width, wide / 2.0 / carried.units_per_em() * em);
    assert!(runs_of(&hand)[0].by_hand);
    // Named by the cell on a page that is not handwritten, the added one draws it.
    let named = lay(&db, &[run("a", &label, &left())], false);
    assert!((named.lines[0].width - wide / carried.units_per_em() * em).abs() < 1e-3 * em, "{}", named.lines[0].width);
    assert!(!runs_of(&named)[0].by_hand);
}

#[test]
fn a_letter_the_face_builds_is_handwritten_and_one_it_cannot_build_is_not() {
    // The face has no "ấ" and builds it; it lacks the hook of "ả".
    let db = faces(&[]);
    let label = cf("DejaVu Sans", 12.0);
    let hand = written(&db, "ấ", &label);
    let runs = runs_of(&hand);
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].face.family(), HANDWRITING_FAMILY);
    assert!(runs[0].glyphs.iter().all(|g| g.gid != 0 && g.chars == (0..1)), "{:?}", runs[0].glyphs);
    assert_eq!(drawn(&written(&db, "ả", &label), "ả"), [("ả".to_owned(), "DejaVu Sans".to_owned())]);
}

#[test]
fn a_run_in_a_face_of_signs_keeps_its_signs_and_its_size() {
    // The text holds the letter whose number the sign has.
    let signs = SynthFont::new("Signs").chars("\u{F0FC}", 700).symbols();
    let db = faces(std::slice::from_ref(&signs));
    let label = [run("ü", &cf("Signs", 8.0), &left()), run("ü", &cf("DejaVu Sans", 8.0), &left())];
    let hand = lay(&db, &label, true);
    let runs = runs_of(&hand);
    assert_eq!(runs.iter().map(|run| (run.face.family(), run.by_hand)).collect::<Vec<_>>(), [("Signs", false), (HANDWRITING_FAMILY, true)]);
    assert_eq!(runs[0].glyphs[0].gid, u32::from(signs.gid('\u{F0FC}')));
    close(runs[0].size, pt(8.0));
    close(runs[0].glyphs[0].advance, 0.7 * pt(8.0));
    close(runs[1].size, ten());
    // A letter the face has no sign for is in no handwriting either.
    let missing = written(&db, "Ω", &cf("Signs", 8.0));
    assert!(runs_of(&missing).iter().all(|run| !run.by_hand));
}

#[test]
fn a_bold_or_slanted_label_is_made_up_from_the_one_weight_of_the_face() {
    let db = faces(&[]);
    let look = |bits: u8| {
        let hand = written(&db, "a", &CharFormat { style: bits, ..cf("DejaVu Sans", 12.0) });
        let run = runs_of(&hand)[0].clone();
        assert_eq!(run.face.family(), HANDWRITING_FAMILY);
        (run.embolden > 0.0, run.slant > 0.0)
    };
    assert_eq!(look(0), (false, false));
    assert_eq!(look(style::BOLD), (true, false));
    assert_eq!(look(style::ITALIC), (false, true));
    assert_eq!(look(style::BOLD | style::ITALIC), (true, true));
}

#[test]
fn the_marks_of_the_bullet_table_keep_their_face() {
    // The label's own face has none of the marks and another has them all, so a mark that asked the handwriting face for U+2022 would change its look.
    let marks = SynthFont::new("Marks").chars("\u{2022}\u{25AA}\u{25A1}\u{2756}\u{27A2}\u{2713}", 1000);
    let symbol = SynthFont::new("Symbol").chars("\u{F0B7}", 1000).symbols();
    assert_ne!(faces(&[]).handwriting().expect("the carried face").glyph_for('\u{2022}'), 0, "the face could draw the first mark");
    for db in [faces(&[SynthFont::new("Em").ascii(1000), marks]), faces(&[symbol]), faces(&[])] {
        for font in ["Em", "DejaVu Sans"] {
            for bullet in 1..=7 {
                let lay = |text: &str, handwritten| lay(&db, &[run(text, &cf(font, 12.0), &ParaFormat { bullet, ..left() })], handwritten);
                for text in ["a", "\n", "\tb"] {
                    assert_eq!(mark(&lay(text, true)), mark(&lay(text, false)), "bullet {bullet} before {text:?} in {font}");
                }
                assert!(!self::bullet(&lay("a", true)).by_hand);
            }
        }
    }
}

#[test]
fn a_bullet_string_takes_the_handwriting_unless_a_font_is_named_or_the_face_lacks_it() {
    let arrows = SynthFont::new("Arrows").ascii(500).chars("→", 500);
    let db = faces(&[arrows]);
    let lay = |string: &str, font: &str, text: &str| {
        let para = ParaFormat { bullet: 1, bullet_string: string.into(), bullet_font: font.into(), ..left() };
        lay(&db, &[run(text, &cf("Arrows", 8.0), &para)], true)
    };
    for text in ["a", "\n"] {
        assert_eq!(mark(&lay("*", "", text)).0, HANDWRITING_FAMILY, "before {text:?}");
        assert!(bullet(&lay("*", "", text)).by_hand);
        assert_eq!(mark(&lay("*", "Arrows", text)).0, "Arrows", "a named face is kept");
        // The handwriting face has no arrow: the mark is in the label's own face, and no box.
        assert_eq!(mark(&lay("→", "", text)).0, "Arrows");
        assert!(lay("→", "", text).notes.is_empty());
    }
    // A size that is a share, or none, is the letters' 10 points.
    close(mark(&lay("*", "", "a")).2, ten());
}

#[test]
fn a_long_text_looks_the_face_up_once_and_searches_for_nothing_it_has() {
    let db = faces(&[]);
    let text = "Příklad ".repeat(625);
    assert_eq!(text.chars().count(), 5000);
    work::reset();
    let hand = lay(&db, &[run(&text, &cf("A Face Nobody Has", 12.0), &left())], true);
    assert_eq!((work::handwriting_lookups(), work::face_searches()), (1, 0));
    assert!(runs_of(&hand).iter().all(|run| run.by_hand));
    // The label's own face, which the machine lacks, is not used, so no stand-in is noted.
    assert!(hand.notes.is_empty(), "{:?}", hand.notes);
    work::reset();
    lay(&db, &[run(&text, &cf("DejaVu Sans", 12.0), &left())], false);
    assert_eq!(work::handwriting_lookups(), 0, "a page that is not handwritten does not look");
}

#[test]
fn tabs_down_the_block_and_a_database_with_no_such_face_are_laid_out_too() {
    let db = faces(&[]);
    let para = ParaFormat { tabs: vec![TabStop { position: 1.0, alignment: 0 }], ..left() };
    let tabbed = lay(&db, &[run("a\tb\u{AD}c", &cf("DejaVu Sans", 8.0), &para)], true);
    let after = runs_of(&tabbed).into_iter().flat_map(|run| &run.glyphs).find(|g| g.chars.start == 2).expect("the letter after the tab");
    close(after.x, 1.0);
    let down = lay_out(&[run("ab字", &cf("DejaVu Sans", 8.0), &left())], &BlockFormat { text_direction: 1, ..block(true) }, Some(2.0), &db);
    let runs = runs_of(&down);
    assert!(runs[0].by_hand && runs[0].turned, "handwriting runs down a block as other letters do");
    assert!(!runs.last().expect("the Han letter").by_hand);
    // A program that carries no handwriting face draws the label in its own, at the size a handwritten page gives it.
    let bare = crate::em_db();
    let label = lay(&bare, &[run("a", &cf("Em", 8.0), &left())], true);
    assert_eq!(drawn(&label, "a"), [("a".to_owned(), "Em".to_owned())]);
    close(runs_of(&label)[0].size, ten());
    assert!(label.notes.is_empty(), "{:?}", label.notes);
}

#[test]
fn hostile_sizes_are_laid_out_as_on_any_page() {
    let db = faces(&[]);
    for size in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e308, -1e308, -1.0, 1e-300, f64::MIN_POSITIVE] {
        let format = CharFormat { size, complex_size: size, ..cf("DejaVu Sans", 0.0) };
        let hand = written(&db, "aא\u{301}ü2", &format);
        assert!(runs_of(&hand).iter().all(|run| run.size.is_finite() && run.size >= 0.0), "{size}");
        assert!(hand.lines.iter().all(|line| line.width.is_finite() && line.baseline.is_finite()), "{size}");
    }
}
