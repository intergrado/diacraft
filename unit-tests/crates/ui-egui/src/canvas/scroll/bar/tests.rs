use super::*;

/// The arrow at the start, the track and the arrow at the end of a bar follow one another from its start to its end, for every bar to 500 points in eighths of a point, thick for a mouse and for a
/// finger, wherever it stands on a screen. The arrows are square, but in a bar too short for two of them and a thumb, where each part has a third.
#[test]
fn the_parts_of_a_bar_follow_one_another_at_every_length() {
    for (dir, thick, start) in [Dir::Across, Dir::Down]
        .into_iter()
        .flat_map(|dir| [16.0, 24.0].map(|thick| (dir, thick)))
        .flat_map(|(dir, thick)| [0.0, 113.25, 1_047.6].map(|start| (dir, thick, start)))
    {
        for eighths in 0..=4_000_u16 {
            let long = f32::from(eighths) / 8.0;
            let size = if dir == Dir::Across { vec2(long, thick) } else { vec2(thick, long) };
            let bar = Bar { dir, rect: Rect::from_min_size(pos2(start, start), size) };
            let along = |r: Rect| if dir == Dir::Across { (r.left(), r.right()) } else { (r.top(), r.bottom()) };
            let (whole, less, track, more) =
                (along(bar.rect), along(bar.part(Part::Less)), along(bar.part(Part::Track)), along(bar.part(Part::More)));
            let what = || format!("{long} by {thick} at {start}, {dir:?}: {less:?}, {track:?}, {more:?}");
            assert!(less.0 == whole.0 && less.1 == track.0 && track.1 == more.0 && (more.1 - whole.1).abs() < 0.001, "{}", what());
            assert!(less.0 <= less.1 && track.0 <= track.1 && more.0 <= more.1, "{}", what());
            let third = long / 3.0;
            assert!((less.1 - less.0 - thick.min(third)).abs() < 0.001 && bar.track_length() > third - 0.001, "{}", what());
        }
    }
}
