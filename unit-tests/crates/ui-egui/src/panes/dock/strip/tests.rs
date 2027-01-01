use super::*;
use crate::panes::Pane;

#[test]
fn the_folded_panes_of_a_side_share_its_strip_equally() {
    let upright = Rect::from_min_size(pos2(0.0, 100.0), vec2(34.0, 600.0));
    assert_eq!(part_of(upright, Side::Left, 0, 1), upright, "one has it all");
    assert_eq!(part_of(upright, Side::Right, 1, 3), Rect::from_min_size(pos2(0.0, 300.0), vec2(34.0, 200.0)));
    let level = Rect::from_min_size(pos2(200.0, 100.0), vec2(900.0, 34.0));
    assert_eq!(part_of(level, Side::Top, 2, 3), Rect::from_min_size(pos2(800.0, 100.0), vec2(300.0, 34.0)));
    assert_eq!(part_of(level, Side::Bottom, 0, 0), level, "no division by none");
}

/// The parts of a strip follow one another from its start to its end, within a hundredth of a point: for every strip to 4,000 points and every number of panes there are, with the Shapes window.
#[test]
fn the_parts_of_a_strip_follow_one_another() {
    let near = |a: f32, b: f32| (a - b).abs() < 0.01;
    for long in 1..=4_000_u16 {
        let upright = Rect::from_min_size(pos2(0.0, 113.0), vec2(34.0, f32::from(long)));
        let level = Rect::from_min_size(pos2(113.0, 0.0), vec2(f32::from(long), 34.0));
        for count in 1..=Pane::ALL.len() + 1 {
            let (mut down, mut across) = (upright.top(), level.left());
            for at in 0..count {
                let (a, b) = (part_of(upright, Side::Left, at, count), part_of(level, Side::Bottom, at, count));
                assert!(near(a.top(), down) && near(b.left(), across), "{at} of {count} in {long}: {a:?}, {b:?}");
                (down, across) = (a.bottom(), b.right());
            }
            assert!(near(down, upright.bottom()) && near(across, level.right()), "{count} in {long}");
        }
    }
}
