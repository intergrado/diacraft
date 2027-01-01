//! Where the bullet and the first line's words stand, as a table of readings, and how far the words of any line reach. Lengths are inches from the
//! text area's left edge.

use diacraft_fonts::FontDb;
use diacraft_fonts::synth::SynthFont;

use crate::lay_out;
use crate::model::{BlockFormat, CharFormat, ParaFormat, Run, TabStop};

/// One reading: the cells of the paragraph and of the block, and where the bullet and the words stand.
struct Reading {
    ind_first: f64,
    ind_left: f64,
    default_tab: f64,
    stops: &'static [f64],
    letters: f64,
    after: f64,
    bullet: f64,
    words: f64,
}

fn reading(ind_first: f64, ind_left: f64, default_tab: f64, after: f64, bullet: f64, words: f64) -> Reading {
    Reading { ind_first, ind_left, default_tab, stops: &[], letters: 12.0, after, bullet, words }
}

/// Every printable ASCII character an em wide, and the mark of bullet 1 three tenths of an em wide: 0.15 inch at 36 points, so that a gap of 0.25 inch is enough for it.
fn faces() -> FontDb {
    let mut db = FontDb::empty();
    for font in [SynthFont::new("Em").ascii(1000), SynthFont::new("Marks").chars("\u{2022}", 300)] {
        assert_eq!(db.add_font_data(font.build()).added, 1, "{} should parse", font.family);
    }
    db
}

/// The bullet's left edge and the words' left edge in a text box 5 inches wide, with the left margin `margin`, less that margin.
fn places(db: &FontDb, r: &Reading, margin: f64) -> (f64, f64) {
    let para = ParaFormat {
        bullet: 1,
        halign: 0,
        ind_first: r.ind_first,
        ind_left: r.ind_left,
        text_pos_after_bullet: r.after,
        tabs: r.stops.iter().map(|p| TabStop { position: *p, alignment: 0 }).collect(),
        ..ParaFormat::default()
    };
    let chars = CharFormat { font: "Em".to_owned(), size: r.letters / 72.0, ..CharFormat::default() };
    let block = BlockFormat { left_margin: margin, vertical_align: 0, height: Some(2.0), default_tab_stop: r.default_tab, ..BlockFormat::default() };
    let runs = [Run::new("abc", std::sync::Arc::new(chars), std::sync::Arc::new(para))];
    let laid = lay_out(&runs, &block, Some(5.0), db);
    let line = &laid.lines[0];
    let bullet = line.bullet.as_ref().expect("a bullet").glyphs[0].x;
    (bullet - margin, line.runs[0].glyphs[0].x - margin)
}

#[test]
fn bul_r4_the_words_of_a_bulleted_first_line_start_where_the_readings_say() {
    let db = faces();
    let table = [
        reading(0.0, 0.0, 0.5, 0.0, 0.0, 0.5),
        reading(0.0, 0.0, 0.3, 0.0, 0.0, 0.3),
        // The paragraph's own tab stops do not count.
        Reading { stops: &[0.35], ..reading(0.0, 0.0, 0.5, 0.0, 0.0, 0.5) },
        reading(0.1, 0.0, 0.5, 0.0, 0.1, 0.5),
        reading(-0.1, 0.5, 0.5, 0.0, 0.4, 0.5),
        reading(-0.4, 0.5, 0.5, 0.0, 0.1, 0.5),
        reading(0.0, 0.3, 0.5, 0.0, 0.3, 0.5),
        reading(-0.25, 0.25, 0.5, 0.0, 0.0, 0.25),
        Reading { letters: 36.0, ..reading(-0.25, 0.25, 0.5, 0.0, 0.0, 0.25) },
        reading(0.0, 0.0, 0.5, -0.3, 0.0, 0.5),
        reading(0.0, 0.0, 0.5, 0.25, 0.0, 0.25),
        reading(0.0, 0.0, 0.5, 0.1, 0.0, 0.1),
    ];
    for (row, r) in table.iter().enumerate() {
        // The margin moves the text area: the stops are counted from its edge and not from the shape's.
        for margin in [0.0, 0.1] {
            let (bullet, words) = places(&db, r, margin);
            assert!((bullet - r.bullet).abs() < 1e-9, "row {row}, margin {margin}: the bullet at {bullet}, wanted {}", r.bullet);
            assert!((words - r.words).abs() < 1e-9, "row {row}, margin {margin}: the words at {words}, wanted {}", r.words);
        }
    }
}

#[test]
fn drawn_reach_is_that_of_the_widest_words_whatever_stands_behind_them() {
    let db = faces();
    let size = 10.0 / 72.0;
    let chars = CharFormat { font: "Em".to_owned(), size, ..CharFormat::default() };
    let para = ParaFormat { halign: 0, ..ParaFormat::default() };
    // Ten blanks and the end of the text stand behind three letters: that line reaches farthest, and the other has the wider words.
    let runs = [Run::new("abcdefgh\nabc          ", std::sync::Arc::new(chars), std::sync::Arc::new(para))];
    let laid = lay_out(&runs, &BlockFormat::default(), None, &db);
    let near = |got: f64, ems: f64| (got - ems * size).abs() < 1e-9;
    assert!(near(laid.reach, 3.0) && near(laid.behind, 11.0), "reach {} and behind {}", laid.reach, laid.behind);
    assert!(near(laid.drawn_reach, 8.0), "drawn reach {}", laid.drawn_reach);
}
