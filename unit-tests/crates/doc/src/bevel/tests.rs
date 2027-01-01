use super::*;

/// Every type of the pane has an entry, no other number has one, and every share is a share.
#[test]
fn the_tables_cover_the_pane_s_types_and_hold_shares() {
    for n in -1..=20 {
        assert_eq!(rig(n).is_some(), (1..=15).contains(&n), "rig {n}");
        assert_eq!(material(n).is_some(), (1..=11).contains(&n), "material {n}");
    }
    let share = |v: f64| (0.0..=1.0).contains(&v);
    for r in (1..=15).filter_map(rig) {
        assert!(share(r.ambient) && r.key.iter().chain(&r.second).all(|k| share(k.share)), "{r:?}");
    }
    for m in (1..=11).filter_map(material) {
        assert!(share(m.diffuse) && share(m.specular) && share(m.opacity) && (0.0..=100.0).contains(&m.shininess), "{m:?}");
    }
}

/// Twelve profiles, one for each bevel type, and none for any other number.
#[test]
fn there_is_a_profile_for_each_of_the_twelve_types_and_for_no_other_number() {
    for n in -2..=20 {
        assert_eq!(profile(n).is_some(), (1..=PROFILES).contains(&n), "type {n}");
    }
}

/// A profile runs from the outer edge to the flat face, in at most the 64 points of a custom `craft-effects` profile, inward all the way.
#[test]
fn a_profile_runs_from_the_outer_edge_to_the_face_inward_all_the_way() {
    for n in 1..=PROFILES {
        let points = profile(n).expect("a profile");
        assert!((2..=64).contains(&points.len()), "type {n}: {} points", points.len());
        assert_eq!(points.first(), Some(&(0.0, 0.0)), "type {n}");
        let last = points.last().expect("a last point");
        assert!((last.0 - 1.0).abs() < 1e-12 && (last.1 - 1.0).abs() < 1e-12, "type {n}: {last:?}");
        assert!(points.iter().all(|(a, u)| (0.0..=1.0 + 1e-12).contains(a) && (0.0..=1.0 + 1e-12).contains(u)), "type {n}: {points:?}");
        assert!(points.windows(2).all(|w| w[1].0 >= w[0].0 - 1e-12), "type {n} turns back across the width: {points:?}");
    }
}

/// The reading of the table: no two profiles alike, and none made only of level and upright pieces, which a shape seen face on shows as
/// nothing.
#[test]
fn no_two_profiles_are_alike_and_each_has_a_sloped_piece() {
    let all: Vec<Profile> = (1..=PROFILES).filter_map(profile).collect();
    for (i, a) in all.iter().enumerate() {
        for (j, b) in all.iter().enumerate().skip(i + 1) {
            assert_ne!(a, b, "types {} and {} share a profile", i + 1, j + 1);
        }
        let sloped = a.windows(2).any(|w| (w[1].0 - w[0].0).abs() > 1e-9 && (w[1].1 - w[0].1).abs() > 1e-9);
        assert!(sloped, "type {} has no sloped piece: {a:?}", i + 1);
    }
}

/// The convex quarter round (1) bulges above the straight slope between its ends and the concave one (8) lies below it: a profile read the wrong
/// way round, from the face outward, swaps them.
#[test]
fn the_convex_profile_bulges_above_the_chord_and_the_concave_one_below_it() {
    let height_at = |points: &Profile, a: f64| {
        let k = points.windows(2).find(|w| w[0].0 <= a && a <= w[1].0).expect("a piece across a");
        let t = (a - k[0].0) / (k[1].0 - k[0].0);
        k[0].1 + (k[1].1 - k[0].1) * t
    };
    let convex = profile(1).expect("convex");
    let concave = profile(8).expect("concave");
    for a in [0.1, 0.3, 0.5, 0.7] {
        assert!(height_at(&convex, a) > a + 0.02, "convex at {a}: {}", height_at(&convex, a));
        assert!(height_at(&concave, a) < a - 0.02, "concave at {a}: {}", height_at(&concave, a));
    }
}

/// A lighting angle is radians with or without the unit `DEG`; with no unit a whole number or a size above a whole turn is the degrees of an older drawing.
#[test]
fn a_lighting_angle_reads_radians_and_old_degrees_for_whole_numbers_or_above_a_turn() {
    let close = |a: f64, b: f64| (a - b).abs() < 1.0e-4;
    let turned: f64 = "0.5236".parse().unwrap();
    assert!(close(lighting_angle(turned, true), 30.0), "0.5236 with DEG");
    assert!(close(lighting_angle(turned, false), 30.0), "0.5236 with no unit");
    assert_eq!(lighting_angle(30.0, false), 30.0, "30 with no unit is degrees");
    assert_eq!(lighting_angle(6.0, false), 6.0, "6 with no unit is degrees");
    assert_eq!(lighting_angle(5.0, false), 5.0, "5 with no unit is degrees");
    assert!(close(lighting_angle(6.0, true), 343.774_677), "6 with DEG is radians");
    assert!(close(lighting_angle(5.5, false), 315.126_760), "5.5 with no unit is radians");
    assert_eq!(lighting_angle(400.0, false), 40.0, "400 with no unit is degrees");
    assert!(close(lighting_angle(-90.0, false), 270.0), "negative old degrees wrap");
    assert_eq!(lighting_angle(f64::NAN, false), 0.0);
    assert_eq!(lighting_angle(f64::INFINITY, true), 0.0);
}

/// The upper-left key is left of, above and in front of the face; a quarter turn clockwise puts it at the upper right.
#[test]
fn a_direction_is_a_unit_vector_that_turns_clockwise() {
    let near = |a: [f64; 3], b: [f64; 3]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12);
    let up = 0.5f64.sqrt();
    assert!(near(direction(UPPER_LEFT), [-0.5, -0.5, up]), "{:?}", direction(UPPER_LEFT));
    assert!(near(direction(UPPER_LEFT + 90.0), [0.5, -0.5, up]), "{:?}", direction(UPPER_LEFT + 90.0));
    assert!(near(direction(f64::NAN), direction(0.0)));
    assert!(near(direction(f64::INFINITY), direction(0.0)));
}
