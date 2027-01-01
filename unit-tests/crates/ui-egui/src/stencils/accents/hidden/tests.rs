use super::super::tests::figure;
use super::*;
use crate::stencils::tests::ink::{Ink, SCALINGS, SIDE};

/// The ink of the tile of `id` on a screen of `scaling` inside the circle round `middle`, `reach` across to its edge, both in points of the tile.
fn ink_in(id: &str, scaling: f32, middle: (f32, f32), reach: f32) -> f32 {
    let ink = Ink::of_tile(figure(id), scaling, 0.0);
    let place = |at: usize| (at as f32 + 0.5) / scaling;
    let inside = |at: usize| (place(at % ink.side) - middle.0).hypot(place(at / ink.side) - middle.1) <= reach;
    ink.pixels.iter().enumerate().filter(|(at, _)| inside(*at)).map(|(_, pixel)| pixel).sum()
}

#[test]
fn a_disc_in_perspective_has_no_line_across_its_face() {
    let circle = figure("blocks-perspective.circle");
    let (face, _) = circle.areas.last().unwrap();
    let (lo, hi) = bounds_of(face).unwrap();
    let (origin, scale) = circle.placed_in(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(SIDE, SIDE)).shrink(SIDE * 0.12));
    let middle = (origin.x + ((lo.0 + hi.0) / 2.0 * scale) as f32, origin.y - ((lo.1 + hi.1) / 2.0 * scale) as f32);
    let reach = ((hi.0 - lo.0) / 2.0 * scale) as f32 - 2.0;
    for scaling in SCALINGS {
        let found = ink_in("blocks-perspective.circle", scaling, middle, reach);
        assert!(found < 0.05, "scaling {scaling}: {found} pixels of ink on the face");
    }
    // The back of the disc is still seen above it.
    let back: f64 =
        circle.accents.bridged.iter().flat_map(|(_, pieces)| pieces).flat_map(|piece| piece.windows(2)).map(|w| distance(w[0], w[1])).sum();
    assert!(back > 0.5, "{back} of the back is left");
}

#[test]
fn a_part_with_a_hole_and_a_pane_hide_nothing() {
    // The last part of a complement is a sheet with the two sets cut out of it, and the sets are see-through.
    for id in ["venn.complement-of-2-sets", "venn.union-of-2-sets", "venn.intersection-of-2-sets"] {
        let accents = figure(id).accents;
        assert!(accents.bridged.is_empty() && accents.retraced.is_empty(), "{id}: {accents:?}");
    }
}

#[test]
fn what_stands_on_a_face_stays_and_a_corner_seen_through_one_too() {
    // The page fills all the paths of one shape and then draws their lines: a ball with its number, a cabinet with the sign on its door.
    for id in
        ["icons-games.pool-8-ball", "ldap.dmd", "network-3d.user", "vehicles.fire-truck", "icons-bugs.spider-web", "blocks-raised.up-down-arrow"]
    {
        let accents = figure(id).accents;
        assert!(accents.bridged.is_empty() && accents.retraced.is_empty(), "{id}: {accents:?}");
    }
}

#[test]
fn a_line_that_runs_along_an_edge_of_a_face_is_not_across_it() {
    let face = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    let point = 1.0 / ROOM;
    assert_eq!(length_across((0.0, 0.0), (1.0, 0.0), &face, point), 0.0);
    assert_eq!(length_across((0.0, 0.02), (1.0, 0.02), &face, point), 0.0);
    let through = length_across((-1.0, 0.5), (1.0, 0.5), &face, point);
    assert!((0.85..=1.0).contains(&through), "{through}");
}
