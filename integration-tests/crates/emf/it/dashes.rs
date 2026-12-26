//! Long dashed lines: a line of far more dashes than its picture can show is laid out only where it crosses the picture, and
//! one of more than the renderer's limit inside the picture is drawn solid, so that the cost of a line follows the picture.
//!
//! The cost is held to a count of the elements of dashes laid out (`diacraft_emf::test_support::work`), never to a time.

use diacraft_color::Rgba;
use diacraft_emf::test_support::work;
use diacraft_render::{Paint, Target, line_pattern_lengths};
use kurbo::{BezPath, Cap, Join, Stroke};

use crate::fuzz::law;
use crate::support::{line, outline_figures, poly, read, target, target_dual};

const BLACK: Rgba = Rgba { r: 0, g: 0, b: 0, a: 255 };

/// The most elements of dashes laid out for one of the lines below, every pass over it counted.
const MOST_STEPS: u64 = 200_000;

/// The length and the FNV-1a hash of the file each `LinePattern` of 2 to 23 gives, as the writer gave them before long lines were cut.
const BEFORE: [(i64, usize, u64); 22] = [
    (2, 14_120, 0x4050_2d17_f994_a1a1),
    (3, 27_616, 0x6aba_473e_13b8_55c5),
    (4, 19_996, 0x2bcc_c0e6_a82d_c2ee),
    (5, 21_536, 0x7583_e334_523c_fa04),
    (6, 18_664, 0x4f8c_c7ae_cc4f_f073),
    (7, 10_756, 0xa258_9280_26a1_847e),
    (8, 11_548, 0x688d_7f87_cfd8_548f),
    (9, 24_672, 0xa38a_b431_8e61_7ba0),
    (10, 44_364, 0x2f0a_17d3_458e_5ac2),
    (11, 34_636, 0x2495_d25f_df28_2aaa),
    (12, 36_944, 0xba21_68ce_096d_c38f),
    (13, 32_608, 0x38f6_3165_48fa_0078),
    (14, 17_832, 0x6fe3_0f13_9017_66c5),
    (15, 19_508, 0x303d_847b_f31f_b33d),
    (16, 8_840, 0x9f00_e087_46fe_7c9d),
    (17, 16_472, 0xbf6e_1a19_007a_dc67),
    (18, 11_972, 0xb39e_31da_dacb_840d),
    (19, 12_844, 0x21ad_7e20_b167_ae4d),
    (20, 11_084, 0x00c2_3e57_e1b9_824d),
    (21, 7_324, 0xc708_7ba5_8e18_227c),
    (22, 7_780, 0xedf4_edfe_b48d_17e5),
    (23, 46_044, 0x50b8_e8f9_d8af_a454),
];

/// A recipe of the fuzz target that held the writer for seconds: a line some 900 to 1,000 inches long of which a sliver lies in the picture.
fn recipe_lays_out_only_what_shows(data: &[u8]) {
    work::reset();
    let _ = law::play(data);
    let steps = work::dash_steps();
    assert!(steps <= MOST_STEPS, "{steps} steps of dashes");
    law::check(data);
}

#[test]
fn a_recipe_of_a_dotted_line_along_the_picture_s_foot_lays_out_only_what_shows() {
    recipe_lays_out_only_what_shows(&[147, 4, 4, 76, 86, 85, 1, 0, 0, 140, 85, 5, 255, 255]);
}

#[test]
fn a_recipe_of_a_butt_capped_dotted_line_across_the_picture_lays_out_only_what_shows() {
    recipe_lays_out_only_what_shows(&[9, 1, 16, 1, 16, 33, 37, 22, 0, 0, 0, 1, 16, 33, 16]);
}

#[test]
fn a_recipe_of_a_round_capped_dotted_line_up_the_picture_lays_out_only_what_shows() {
    recipe_lays_out_only_what_shows(&[9, 1, 16, 1, 16, 33, 0, 0, 22, 37, 0, 1, 16, 33, 16]);
}

#[test]
fn a_recipe_of_a_dashed_line_that_misses_the_picture_lays_out_only_what_shows() {
    recipe_lays_out_only_what_shows(&[0, 3, 52, 252, 246, 0, 4, 193, 0, 3, 52, 4, 0, 253, 1, 16]);
}

/// A line 900 inches long with a single mark and 14 marks of no length in each repeat of its pattern, round-capped, along the foot of a
/// picture half an inch wide: without the cut to the picture, about a quarter of a million dashes are laid out for the half inch.
#[test]
fn a_recipe_of_a_line_of_zero_length_dots_along_the_picture_s_foot_lays_out_only_what_shows() {
    recipe_lays_out_only_what_shows(&[147, 4, 4, 76, 86, 85, 85, 85, 85, 85, 85, 5, 255, 255]);
}

/// A coordinate past 10⁹ twips leaves the path out, before any dash of it is laid.
#[test]
fn a_line_from_1e9_inches_away_through_the_picture_lays_out_no_dash() {
    work::reset();
    let mut t = target(2.0, 1.0);
    let dashed = line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.01, 0.01]);
    t.stroke(&poly(&[(-1.0e9, 0.5), (1.0, 0.5)], false), &dashed, &Paint::Solid(BLACK));
    t.fill(&poly(&[(0.1, 0.1), (0.2, 0.1), (0.2, 0.2)], true), &Paint::Solid(BLACK), false);
    assert_eq!(work::dash_steps(), 0);
    read(&t.finish().unwrap());
}

/// Dashes 0.1 in long with gaps 0.1 in from 600,000 inches to the right of the picture: three million dashes, of which the 4 inches of the
/// picture show 20. They keep the step of the whole line, so the dashes of the picture cover x from 0.1 to 0.2 in, 0.3 to 0.4 in, and so on.
#[test]
fn a_line_from_600000_inches_away_is_dashed_in_step_where_it_shows() {
    work::reset();
    let mut t = target_dual(4.0, 1.0);
    let dashed = line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.1, 0.1]);
    t.stroke(&poly(&[(600_000.0, 0.5), (-1.0, 0.5)], false), &dashed, &Paint::Solid(BLACK));
    let bytes = t.finish().expect("written, not refused");
    assert!(work::dash_steps() <= MOST_STEPS, "{}", work::dash_steps());
    read(&bytes);
    let figures = outline_figures(&bytes);
    assert!((20..=24).contains(&figures.len()), "{} dashes", figures.len());
    // A dash on from 144 twips, every 288, for 144.
    for p in figures.iter().flatten() {
        let phase = (p[0] - 144).rem_euclid(288);
        assert!(phase <= 146 || phase >= 286, "x {} is in a gap", p[0]);
    }
    let covers = |x: i32| figures.iter().any(|f| f.iter().any(|p| p[0] <= x) && f.iter().any(|p| p[0] >= x));
    assert!(covers(216) && !covers(360), "a dash at 0.15 in and none at 0.25 in");
}

/// A straight cubic 600,000 inches long through the picture, dashed as the line above from its far end at the left.
#[test]
fn a_far_curve_is_dashed_in_step_where_it_crosses_the_picture() {
    work::reset();
    let mut t = target(4.0, 1.0);
    let mut p = BezPath::new();
    p.move_to((-300_000.0, 0.5));
    p.curve_to((-100_000.0, 0.5), (100_000.0, 0.5), (300_000.0, 0.5));
    t.stroke(&p, &line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.1, 0.1]), &Paint::Solid(BLACK));
    let bytes = t.finish().expect("written, not refused");
    assert!(work::dash_steps() <= MOST_STEPS, "{}", work::dash_steps());
    read(&bytes);
    let figures = outline_figures(&bytes);
    assert!((20..=28).contains(&figures.len()), "{} dashes", figures.len());
    // A dash on from 0 twips, every 288, for 144.
    for point in figures.iter().flatten() {
        let phase = point[0].rem_euclid(288);
        assert!(phase <= 150 || phase >= 282, "x {} is in a gap", point[0]);
    }
}

/// A flat curve 200,000 inches wide that runs through the middle of the picture.
#[test]
fn a_wide_quadratic_through_the_picture_is_dashed_where_it_shows() {
    work::reset();
    let mut t = target(4.0, 1.0);
    let mut p = BezPath::new();
    p.move_to((-100_000.0, 0.0));
    p.quad_to((0.0, 1.0), (100_000.0, 0.0));
    t.stroke(&p, &line(1.0, Cap::Butt, Join::Miter).with_dashes(0.0, [0.1, 0.1]), &Paint::Solid(BLACK));
    let bytes = t.finish().expect("written, not refused");
    assert!(work::dash_steps() <= MOST_STEPS, "{}", work::dash_steps());
    read(&bytes);
    let figures = outline_figures(&bytes);
    assert!((18..=28).contains(&figures.len()), "{} dashes", figures.len());
    assert!(figures.iter().flatten().all(|q| (700..=750).contains(&q[1])), "all along y = 0.5 in");
}

/// Marks of a millionth of an inch: far more dashes in the picture than a file should hold, so the line is drawn solid.
#[test]
fn a_dash_of_a_millionth_of_an_inch_draws_the_line_solid() {
    let path = poly(&[(0.1, 0.5), (0.9, 0.5)], false);
    let solid = line(1.0, Cap::Butt, Join::Miter);
    let fine = solid.clone().with_dashes(0.0, [1.0e-6, 1.0e-5]);
    let draw = |stroke: &Stroke| {
        let mut t = target_dual(1.0, 1.0);
        t.stroke(&path, stroke, &Paint::Solid(BLACK));
        t.finish().unwrap()
    };
    work::reset();
    let bytes = draw(&fine);
    assert!(work::dash_steps() <= MOST_STEPS, "{}", work::dash_steps());
    assert!(bytes == draw(&solid), "the bytes of the solid line");
}

/// A control: an ordinary dashed line, closed, curved and running past the picture, gives the bytes it gave.
#[test]
fn each_line_pattern_of_2_to_23_gives_the_bytes_it_gave_before() {
    let got: Vec<(i64, usize, u64)> = (2..=23).map(ordinary).map(|(n, bytes)| (n, bytes.len(), fnv(&bytes))).collect();
    assert!(got == BEFORE, "DIGESTS: {got:?}");
}

/// The file of `LinePattern` `number` at a weight of 1 pt: an open polyline past the picture's edge, a closed rectangle and a curve, with flat
/// and round caps.
fn ordinary(number: i64) -> (i64, Vec<u8>) {
    let weights = line_pattern_lengths(number).unwrap();
    let dashes: Vec<f64> = weights.iter().map(|w| w / 72.0).collect();
    let mut curve = BezPath::new();
    curve.move_to((0.2, 0.2));
    curve.curve_to((1.2, 1.8), (2.6, -0.6), (3.8, 1.6));
    let mut t = target_dual(4.0, 2.0);
    for cap in [Cap::Butt, Cap::Round] {
        let join = if cap == Cap::Round { Join::Round } else { Join::Miter };
        let stroke = line(1.0, cap, join).with_dashes(0.0, dashes.clone());
        t.stroke(&poly(&[(-1.0, 0.3), (2.0, 1.7), (5.5, 0.9)], false), &stroke, &Paint::Solid(BLACK));
        t.stroke(&poly(&[(0.5, 0.5), (3.5, 0.5), (3.5, 1.5), (0.5, 1.5)], true), &stroke, &Paint::Solid(BLACK));
        t.stroke(&curve, &stroke, &Paint::Solid(BLACK));
    }
    (number, t.finish().unwrap())
}

/// FNV-1a, 64 bits.
fn fnv(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(*b)).wrapping_mul(0x0000_0100_0000_01b3))
}
