use super::*;

/// Every profile of the table is one `craft-effects` takes, and it starts at the face's edge: a profile read from the wrong end would start at the outer edge.
#[test]
fn every_profile_is_one_the_solid_builder_takes_and_runs_from_the_face_outward() {
    for kind in 1..=table::PROFILES {
        let made = crate_profile(kind).expect("a profile the crate takes");
        let ours = table::profile(kind).expect("a profile");
        let points: Vec<(f64, f64)> = made.points().collect();
        assert_eq!(points.len(), ours.len(), "type {kind}");
        // The crate's first point is the table's last, taken from 1, and its last point is the table's first.
        let (a, u) = ours[ours.len() - 2];
        let (x, y) = points[1];
        assert!((x - (1.0 - a)).abs() < 1.0e-3 && (y - (1.0 - u)).abs() < 1.0e-3, "type {kind}: {points:?}");
    }
    assert!(crate_profile(0).is_none() && crate_profile(13).is_none());
}

#[test]
fn a_colour_is_taken_by_a_share_and_held_to_the_channels() {
    let matte = Shading::stand_in();
    let by = |share: f64| Light { share, gloss: 0.0 };
    assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(0.5)), Rgba::rgb(50, 100, 125));
    assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(2.0)), Rgba::rgb(200, 255, 255));
    assert_eq!(matte.colour(Rgba::rgba(100, 200, 250, 7), by(0.0)), Rgba::rgba(0, 0, 0, 7));
    assert_eq!(matte.colour(Rgba::rgb(100, 200, 250), by(f64::NAN)), Rgba::rgb(0, 0, 0));
}

/// The bevel of type `kind`, 12 pt wide and high, as its cells make it.
fn twelve(kind: i64) -> Bevel {
    let shape = BevelShape::Custom(crate_profile(kind).expect("a profile"));
    Bevel { shape, width: 12.0, height: 12.0, repeat: 1, space: 0.0, inside: true, both_sides: false }
}

fn points_of(bevel: Bevel) -> Vec<(f64, f64)> {
    let BevelShape::Custom(profile) = bevel.shape else { panic!("a custom profile") };
    profile.points().collect()
}

/// The depth of `points` at the share `x` of the width.
fn depth_at(points: &[(f64, f64)], x: f64) -> f64 {
    let after = points.iter().position(|p| p.0 >= x && p.0 > 0.0).expect("a point past x");
    let ((ax, ay), (bx, by)) = (points[after - 1], points[after]);
    ay + (by - ay) * (x - ax) / (bx - ax)
}

/// That `bevel` is `width` by `height` with the points `want`.
#[track_caller]
fn is_cut(bevel: Bevel, (width, height): (f64, f64), want: &[(f64, f64)]) {
    let points = points_of(bevel);
    assert!(
        (bevel.width - width).abs() < 1.0e-3 && (bevel.height - height).abs() < 1.0e-3,
        "{} by {}, wanted {width} by {height}",
        bevel.width,
        bevel.height
    );
    assert_eq!(points.len(), want.len(), "{points:?}");
    for ((x, y), (wx, wy)) in points.iter().zip(want) {
        assert!((x - wx).abs() < 1.0e-3 && (y - wy).abs() < 1.0e-3, "{points:?}, wanted {want:?}");
    }
}

#[test]
fn a_bevel_under_no_line_is_the_one_asked_for() {
    for kind in 1..=table::PROFILES {
        for off in [0.0, -1.0, f64::NAN] {
            assert_eq!(under_line(twelve(kind), off), twelve(kind), "type {kind}, {off}");
        }
    }
}

#[test]
fn a_line_cuts_a_profile_at_a_point_of_it() {
    // Cross is two steps, from the face (0, 0): (0.4, 0), (0.5, 0.5), (0.9, 0.5), (1, 1). A tenth of the 12 pt cuts on the point half way down.
    let cut = under_line(twelve(3), 1.2);
    is_cut(cut, (10.8, 6.0), &[(0.0, 0.0), (0.4 / 0.9, 0.0), (0.5 / 0.9, 1.0), (1.0, 1.0)]);
}

#[test]
fn a_line_cuts_a_profile_between_two_points() {
    // Angle is one slope: a quarter of it gone leaves three quarters of its width and of its height. coolSlant cut at 0.625 keeps its shallow slope alone, a third as high as it is wide.
    is_cut(under_line(twelve(5), 3.0), (9.0, 9.0), &[(0.0, 0.0), (1.0, 1.0)]);
    is_cut(under_line(twelve(4), 7.5), (4.5, 1.5), &[(0.0, 0.0), (1.0, 1.0)]);
}

#[test]
fn a_line_near_the_width_of_a_bevel_leaves_a_sliver_and_one_as_wide_or_wider_none() {
    is_cut(under_line(twelve(5), 11.99), (0.01, 0.01), &[(0.0, 0.0), (1.0, 1.0)]);
    for off in [12.0, 30.0, f64::INFINITY] {
        let gone = under_line(twelve(5), off);
        assert_eq!((gone.width, gone.height), (0.0, 0.0), "{off}");
    }
}

#[test]
fn a_cut_that_leaves_a_flat_top_alone_leaves_no_band() {
    // Cross is flat from 0.6 of the width inward: a line that takes 0.7 of it leaves nothing that rises.
    let gone = under_line(twelve(3), 8.4);
    assert_eq!((gone.width, gone.height), (0.0, 0.0));
}

#[test]
fn a_groove_that_would_go_below_the_foot_of_a_cut_profile_is_level_at_it() {
    // Riblet's grooves are 0.1 deep from the top. Cut at 0.55 the foot is half way down the outer groove's side, 0.05 deep: the rest of each groove is level at that depth.
    let want = [
        (0.0, 0.0),
        (0.1 / 0.45, 0.0),
        (0.15 / 0.45, 1.0),
        (0.2 / 0.45, 1.0),
        (0.25 / 0.45, 1.0),
        (0.3 / 0.45, 0.0),
        (0.35 / 0.45, 1.0),
        (0.4 / 0.45, 1.0),
        (1.0, 1.0),
    ];
    is_cut(under_line(twelve(10), 6.6), (5.4, 0.6), &want);
}

#[test]
fn the_slopes_of_each_of_the_twelve_stay_what_they_were() {
    for kind in 1..=table::PROFILES {
        let whole = points_of(twelve(kind));
        for off in [0.6, 3.0, 6.0, 9.0, 11.4] {
            let cut = under_line(twelve(kind), off);
            if cut.width == 0.0 {
                continue;
            }
            // Every point of the cut profile, and the middle of every piece, is on the whole profile: the same place as wide and as high, but no lower than the foot.
            let points = points_of(cut);
            assert_eq!((points.first(), points.last()), (Some(&(0.0, 0.0)), Some(&(1.0, 1.0))), "type {kind}, {off}");
            let (end, rise) = (cut.width / 12.0, cut.height / 12.0);
            for pair in points.windows(2) {
                for (x, y) in [pair[1], ((pair[0].0 + pair[1].0) / 2.0, (pair[0].1 + pair[1].1) / 2.0)] {
                    let was = depth_at(&whole, x * end).min(rise);
                    assert!((y * rise - was).abs() < 2.0e-3, "type {kind}, {off}: at {x} the depth is {} and was {was}: {points:?}", y * rise);
                }
            }
        }
    }
}
