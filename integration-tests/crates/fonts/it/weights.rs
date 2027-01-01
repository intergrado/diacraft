//! A variable font with a weight axis is drawn at 400, and at 700 for bold, as far as its axis goes:
//! its outlines, its widths, its lines, its shaping, and its place in a search. A font without the axis is one face, as ever.
//!
//! The made faces tell their weight: with nothing set a letter is 600 wide and its box 450, and at `w` both are wider by what `w` is over
//! that weight.

use diacraft_fonts::synth::{SynthFont, WeightAxis};
use diacraft_fonts::{Cover, Face, FontDb, FontStyle, Outline, Resolved, ShapeParams};
use kurbo::Shape as _;

use crate::boundaries::Dir;
use crate::hostile::with_table;
use crate::{BOLD, REGULAR, only};

/// A thin variable font as some systems ship them: 100 with nothing set, up to 900.
fn thin(family: &str) -> SynthFont {
    SynthFont::new(family).chars("AVλ中", 600).weights(100, 100, 900)
}

fn resolved(font: SynthFont, style: FontStyle) -> Resolved {
    let family = font.family.clone();
    only(&[font]).resolve(&family, style)
}

/// How wide the box of `c` is in `face`, and how far its pen moves.
fn box_and_advance(face: &Face, c: char) -> (f64, f64) {
    let gid = face.glyph_for(c);
    let Outline::Drawn(path) = face.outline_glyph(gid) else { panic!("{c} of {face:?} has an outline") };
    (path.bounding_box().width().round(), face.advance(gid).round())
}

/// How wide a letter of `family` is in `style`.
fn width(db: &FontDb, family: &str, style: FontStyle) -> f64 {
    box_and_advance(&db.pick(family, style), 'A').1
}

/// What the shaper moves the pen by over `text`.
fn shaped(face: &Face, text: &str, nominal: bool) -> i32 {
    face.shape(text, &ShapeParams { nominal, ..ShapeParams::default() }).iter().map(|g| g.x_advance).sum()
}

/// The family, the style the file names and the weight class of the face the search takes for a Greek letter.
fn found(db: &FontDb, style: FontStyle) -> Option<(String, String, u16)> {
    match db.covering_styled(&['λ'], style) {
        Cover::Found(face) => Some((face.family().to_owned(), face.style_name().to_owned(), face.weight())),
        Cover::Missing | Cover::Cut => None,
    }
}

fn of(family: &str, style: &str, weight: u16) -> Option<(String, String, u16)> {
    Some((family.to_owned(), style.to_owned(), weight))
}

#[test]
fn a_thin_variable_font_draws_a_regular_text_at_400_and_a_bold_one_at_700() {
    let regular = resolved(thin("Thin Han"), REGULAR);
    assert_eq!((regular.face.weight(), regular.face.is_bold(), regular.synthetic_bold), (400, false, false));
    assert_eq!(box_and_advance(&regular.face, 'A'), (750.0, 900.0));
    let bold = resolved(thin("Thin Han"), BOLD);
    assert_eq!((bold.face.weight(), bold.face.is_bold(), bold.synthetic_bold), (700, true, false), "the axis draws the bold, and no stroke");
    assert_eq!(box_and_advance(&bold.face, 'A'), (1050.0, 1200.0));
}

#[test]
fn the_widths_of_a_font_that_says_them_only_with_its_outlines_are_the_same() {
    let axis = WeightAxis { advances: false, ..WeightAxis::new(100, 100, 900) };
    let font = || SynthFont::new("No Widths").chars("A", 600).varying(axis);
    for (style, seen) in [(REGULAR, (750.0, 900.0)), (BOLD, (1050.0, 1200.0))] {
        let face = resolved(font(), style).face;
        assert_eq!(box_and_advance(&face, 'A'), seen, "{style:?}");
        assert_eq!(f64::from(shaped(&face, "A", true)), seen.1, "{style:?}");
    }
}

#[test]
fn a_font_that_is_regular_with_nothing_set_is_bold_by_its_axis_and_not_by_strokes() {
    let font = || SynthFont::new("Plain Axis").chars("A", 600).weights(300, 400, 700);
    let regular = resolved(font(), REGULAR);
    assert_eq!((box_and_advance(&regular.face, 'A'), regular.face.weight()), ((450.0, 600.0), 400));
    let bold = resolved(font(), BOLD);
    assert_eq!((box_and_advance(&bold.face, 'A'), bold.face.weight(), bold.synthetic_bold), ((750.0, 900.0), 700, false));
}

#[test]
fn a_font_that_is_heavy_with_nothing_set_is_drawn_lighter() {
    let font = SynthFont::new("Heavy Axis").chars("A", 1200).weights(400, 800, 800);
    let regular = resolved(font, REGULAR);
    assert_eq!((box_and_advance(&regular.face, 'A'), regular.face.weight()), ((500.0, 800.0), 400));
    assert!(!regular.face.is_bold());
}

#[test]
fn the_two_weights_are_two_faces_of_the_same_bytes() {
    let db = only(&[thin("Thin Han")]);
    let (regular, bold) = (db.pick("Thin Han", REGULAR), db.pick("Thin Han", BOLD));
    assert_ne!(regular.id(), bold.id(), "what is kept of one weight is never taken for the other");
    assert_eq!((regular.data().as_ptr(), regular.index()), (bold.data().as_ptr(), bold.index()));
    assert_eq!((db.pick("Thin Han", REGULAR).id(), db.pick("Thin Han", BOLD).id()), (regular.id(), bold.id()), "each is made once");
}

#[test]
fn the_shaper_kerns_and_joins_at_the_weight_of_the_text() {
    let mut font = thin("Shaped").chars("fi", 600);
    font.kern = vec![('A', 'V', -80)];
    font.ligatures = vec![('f', 'i', 1000)];
    let db = only(&[font]);
    // A letter is 900 wide at 400 and 1200 at 700, the ligature 1300 and 1600, and the pair kerns by 110 and 140.
    for (style, plain, kerned, joined) in [(REGULAR, 1800, 1690, 1300), (BOLD, 2400, 2260, 1600)] {
        let face = db.pick("Shaped", style);
        assert_eq!(shaped(&face, "AV", true), plain, "{style:?}");
        assert_eq!(shaped(&face, "AV", false), kerned, "{style:?}");
        assert_eq!(shaped(&face, "fi", false), joined, "{style:?}");
    }
}

#[test]
fn the_lines_of_a_font_that_moves_them_are_those_of_the_weight() {
    let axis = WeightAxis { ascent: true, ..WeightAxis::new(100, 100, 900) };
    let db = only(&[SynthFont::new("Tall Bold").chars("A", 600).varying(axis)]);
    let ascent = |style| db.pick("Tall Bold", style).ascent_share();
    assert!((ascent(REGULAR) - 0.875).abs() < 1e-6 && (ascent(BOLD) - 0.95).abs() < 1e-6, "{} {}", ascent(REGULAR), ascent(BOLD));
}

#[test]
fn an_axis_that_ends_below_the_bold_weights_leaves_the_rest_to_the_strokes() {
    let bold = resolved(SynthFont::new("Short Axis").chars("A", 600).weights(100, 100, 500), BOLD);
    assert_eq!((bold.face.weight(), bold.synthetic_bold), (500, true));
    assert_eq!(box_and_advance(&bold.face, 'A'), (850.0, 1000.0));
}

#[test]
fn an_axis_that_begins_above_the_regular_weight_is_held_to_its_beginning() {
    let font = || SynthFont::new("Medium Up").chars("A", 600).weights(500, 500, 900);
    let regular = resolved(font(), REGULAR);
    assert_eq!((box_and_advance(&regular.face, 'A'), regular.face.weight()), ((450.0, 600.0), 500));
    let bold = resolved(font(), BOLD);
    assert_eq!((box_and_advance(&bold.face, 'A'), bold.face.weight(), bold.synthetic_bold), ((650.0, 800.0), 700, false));
}

#[test]
fn a_font_with_no_weight_axis_is_one_face_that_is_made_bold_by_strokes() {
    let width = WeightAxis { tag: *b"wdth", ..WeightAxis::new(50, 100, 700) };
    // The heaviest of an old axis whose regular weight is 1.
    let old = WeightAxis::new(0, 1, 3);
    for font in [SynthFont::new("One Face").chars("A", 600), SynthFont::new("One Face").chars("A", 600).varying(width)] {
        let db = only(&[font]);
        let (regular, bold) = (db.resolve("One Face", REGULAR), db.resolve("One Face", BOLD));
        assert_eq!(regular.face.id(), bold.face.id());
        assert_eq!((box_and_advance(&bold.face, 'A'), bold.face.weight(), bold.synthetic_bold), ((450.0, 600.0), 400, true));
    }
    let db = only(&[SynthFont::new("Old Axis").chars("A", 600).varying(old)]);
    let (regular, bold) = (db.pick("Old Axis", REGULAR), db.pick("Old Axis", BOLD));
    assert_eq!((regular.id(), box_and_advance(&regular, 'A')), (bold.id(), (450.0, 600.0)), "an axis on another scale is left alone");
}

#[test]
fn a_file_that_is_a_weight_by_itself_goes_before_a_font_that_is_set_to_it() {
    let variable = || SynthFont::new("Both").chars("A", 600).weights(100, 100, 900);
    let fixed = |style: &str| SynthFont::new("Both").styled(style).chars("A", 500);
    let bold = only(&[variable(), fixed("Bold")]);
    assert_eq!((bold.pick("Both", BOLD).style_name(), width(&bold, "Both", BOLD)), ("Bold", 500.0));
    assert_eq!(width(&bold, "Both", REGULAR), 900.0, "no file is regular by itself, so the variable font is set to it");
    let regular = only(&[variable(), fixed("Regular")]);
    assert_eq!(width(&regular, "Both", REGULAR), 500.0);
    assert_eq!(width(&regular, "Both", BOLD), 1200.0, "the axis' own bold beats strokes about the regular file");
}

#[test]
fn a_search_takes_a_variable_font_for_regular_and_for_bold_alike() {
    let db = only(&[SynthFont::new("Other").styled("Bold").chars("λ", 500), thin("Thin Han")]);
    assert_eq!(found(&db, REGULAR), of("Thin Han", "Regular", 400));
    assert_eq!(found(&db, BOLD), of("Thin Han", "Regular", 700), "a family that has both weights goes first");
    assert_eq!(found(&db, REGULAR), of("Thin Han", "Regular", 400), "what is remembered is remembered for the weight");
    assert_eq!(db.cover_searches(), 2);
}

#[test]
fn a_search_holds_a_font_to_the_weight_it_draws_and_not_to_the_one_with_nothing_set() {
    // A medium file of the same family is nearer 400 than 100 is, and no nearer than the variable font is once it is set.
    let mut medium = SynthFont::new("Weights").styled("Medium").chars("λ", 500);
    medium.weight = Some(500);
    let db = only(&[medium, thin("Weights")]);
    assert_eq!(found(&db, REGULAR), of("Weights", "Regular", 400));
    assert_eq!(db.pick("Weights", REGULAR).weight(), 400);
}

/// The family and the weight class of the one face for all of two Han letters, which is never a thin one.
fn for_all(fonts: &[SynthFont], style: FontStyle) -> Option<(String, u16)> {
    match only(fonts).covering_letters(&['中', '文'], style) {
        Cover::Found(face) => Some((face.family().to_owned(), face.weight())),
        Cover::Missing | Cover::Cut => None,
    }
}

#[test]
fn a_font_that_is_thin_with_nothing_set_may_draw_all_the_letters_of_a_text() {
    let han = |family: &str| SynthFont::new(family).chars("中文", 600);
    let fonts = [han("Thin Han").weights(100, 100, 900), han("Plain Han")];
    assert_eq!(for_all(&fonts, REGULAR), Some(("Thin Han".to_owned(), 400)), "it is drawn at 400, which is not thin");
    assert_eq!(for_all(&fonts, BOLD), Some(("Thin Han".to_owned(), 700)));
    // The nearest weight of a family is looked for among the same fonts.
    let mut medium = han("One Family").styled("Medium");
    medium.weight = Some(500);
    assert_eq!(for_all(&[medium, han("One Family").weights(100, 100, 900)], REGULAR), Some(("One Family".to_owned(), 400)));
}

#[test]
fn a_font_whose_axis_ends_at_a_thin_weight_is_as_thin_as_a_file_of_that_weight() {
    let han = |family: &str| SynthFont::new(family).chars("中文", 600);
    let ends_at = |most: i16| [han("Thin Han").weights(100, 100, most), han("Plain Han")];
    for style in [REGULAR, BOLD] {
        assert_eq!(for_all(&ends_at(299), style), Some(("Plain Han".to_owned(), 400)), "{style:?}");
        assert_eq!(for_all(&ends_at(300), style), Some(("Thin Han".to_owned(), 300)), "{style:?}");
    }
}

#[test]
fn a_letter_whose_ink_comes_with_the_weight_is_drawn() {
    // A face of pictures: with nothing set the letter's box has no width, and the picture alone would be drawn as nothing.
    let db = only(&[SynthFont::new("Thin Signs").outlined_pictures("λ", 0).weights(100, 100, 900)]);
    assert_eq!(found(&db, REGULAR), of("Thin Signs", "Regular", 400));
    assert!(db.pick("Thin Signs", REGULAR).draws('λ'));
}

#[test]
fn a_font_of_a_folder_has_the_weights_of_the_same_bytes_and_is_read_once() {
    let dir = Dir::new("weights");
    let bytes = thin("On Disk").build();
    dir.write("on-disk.ttf", &bytes);
    let db = dir.db();
    for (style, weight, seen) in [(REGULAR, 400, (750.0, 900.0)), (BOLD, 700, (1050.0, 1200.0))] {
        let face = db.pick("On Disk", style);
        assert_eq!((face.weight(), box_and_advance(&face, 'A')), (weight, seen), "{style:?}");
        assert!(db.file_of(&face).is_some_and(|path| path.ends_with("on-disk.ttf")), "{style:?}");
    }
    assert_eq!(db.held_bytes(), bytes.len() as u64, "both weights are drawn from one copy of the file");
}

#[test]
fn a_font_whose_axes_are_damaged_is_drawn_with_nothing_set_or_not_at_all() {
    let base = thin("Damaged").build();
    // No axis can be read of these.
    for (what, table) in [("empty", Vec::new()), ("short", vec![0, 1, 0, 0, 0, 16]), ("of no version", vec![0xFF; 40])] {
        let bytes = with_table(&base, b"fvar", table);
        let dir = Dir::new("damaged-axes");
        dir.write("damaged.ttf", &bytes);
        let mut added = FontDb::empty();
        assert_eq!(added.add_font_data(bytes).added, 1, "{what}");
        for (how, db) in [("added", &added), ("from a folder", &dir.db())] {
            let bold = db.resolve("Damaged", BOLD);
            assert_eq!((bold.face.family(), bold.face.weight(), bold.synthetic_bold), ("Damaged", 100, true), "{what}, {how}");
            assert_eq!(box_and_advance(&bold.face, 'A').1, 600.0, "{what}, {how}");
        }
    }
}

#[test]
fn an_axis_whose_ends_are_the_wrong_way_round_and_changes_that_are_cut_off_stop_nothing() {
    let turned = SynthFont::new("Damaged").chars("A", 600).weights(900, 500, 100).build();
    let base = thin("Damaged").build();
    let gvar = crate::add::table_offset(&base, b"gvar").zip(crate::add::table_len(&base, b"gvar"));
    let (at, len) = gvar.expect("the made font has the table");
    let cut = |keep: usize| with_table(&base, b"gvar", base[at..at + keep].to_vec());
    for bytes in [turned, cut(0), cut(18), cut(len / 2), cut(len - 5)] {
        let mut db = FontDb::empty();
        db.add_font_data(bytes);
        for style in [REGULAR, BOLD] {
            let face = db.pick("Damaged", style);
            let _ = face.outline_glyph(face.glyph_for('A'));
            assert!(face.advance(face.glyph_for('A')).is_finite());
            assert!(!face.shape("AV", &ShapeParams::default()).is_empty());
        }
    }
}

/// Never panics, and the reader is never set aside: both are the claim.
#[test]
fn a_variable_font_with_every_byte_flipped_in_turn_stops_nothing() {
    let axis = WeightAxis { ascent: true, ..WeightAxis::new(100, 400, 900) };
    let mut font = SynthFont::new("Flip").chars("AV ", 500).varying(axis);
    font.kern = vec![('A', 'V', -40)];
    let bytes = font.build();
    for at in 0..bytes.len() {
        for xor in [0xFF, 0x80, 0x01] {
            let mut copy = bytes.clone();
            copy[at] ^= xor;
            let mut db = FontDb::empty();
            db.add_font_data(copy);
            for style in [REGULAR, BOLD] {
                let face = db.pick("Flip", style);
                let _ = (face.outline_glyph(1), face.advance(2), face.ascent_share());
                let _ = face.shape("AV", &ShapeParams { nominal: false, ..ShapeParams::default() });
                assert!(!face.is_broken(), "byte {at} with {xor:#x}");
            }
        }
    }
}
