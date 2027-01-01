use diacraft_doc::{Owner, ShapeRef};

use super::{Band, MAX_PIECES, clip, cut, outline, outside_gap, segments};
use crate::draw::Pose;

/// A wall 1,000 long and 1 thick along the x axis.
fn long_wall() -> Band {
    let pose = Pose { pin: (500.0, 0.5), loc: (500.0, 0.5), angle: 0.0, flip_x: false, flip_y: false };
    let at = ShapeRef { owner: Owner::Page(1), path: vec![0] };
    Band { id: 1, at, pose, length: 1000.0, thickness: 1.0, line_y: 0.5, stretch: (0.0, 0.0), side: None }
}

#[test]
fn a_wall_that_openings_cut_into_more_stretches_than_it_draws_takes_its_plain_band() {
    let band = long_wall();
    let union = segments(&band.path());
    // Each opening cuts both long sides once more and closes its two edges.
    let open: Vec<(f64, f64)> = (1..=3_000).map(|k| (f64::from(k) * 0.3, f64::from(k) * 0.3 + 0.1)).collect();
    let drawn = outline(&band, std::slice::from_ref(&band), &union, &open);
    assert!(drawn.is_none(), "{} stretches are past the {MAX_PIECES} a wall draws", drawn.map_or(0, |p| p.len()));
}

#[test]
fn the_openings_stop_being_read_once_the_stretches_pass_what_a_wall_draws() {
    let read = std::cell::Cell::new(0_usize);
    let open = (0..10_000_u32).inspect(|_| read.set(read.get() + 1)).map(|k| (f64::from(k) + 0.25, f64::from(k) + 0.75));
    assert!(cut(vec![((0.0, 0.0), (10_000.0, 0.0))], open).is_none());
    assert!(read.get() <= MAX_PIECES + 1, "{} openings read", read.get());
}

#[test]
fn a_segment_is_clipped_to_a_box_and_one_outside_it_is_dropped() {
    assert_eq!(clip(((-1.0, 0.5), (2.0, 0.5)), (0.0, 1.0), (0.0, 1.0)), Some(((0.0, 0.5), (1.0, 0.5))));
    assert_eq!(clip(((-1.0, 2.0), (2.0, 2.0)), (0.0, 1.0), (0.0, 1.0)), None);
}

#[test]
fn a_gap_takes_the_middle_out_of_a_side_and_keeps_an_edge_on_its_border() {
    let kept = outside_gap(((0.0, 0.0), (10.0, 0.0)), (4.0, 6.0));
    assert_eq!(kept, vec![((0.0, 0.0), (4.0, 0.0)), ((6.0, 0.0), (10.0, 0.0))]);
    assert_eq!(outside_gap(((4.0, 0.0), (4.0, 1.0)), (4.0, 6.0)).len(), 1);
    assert!(outside_gap(((5.0, 0.0), (5.0, 1.0)), (4.0, 6.0)).is_empty());
}
