use diacraft_testkit::build::{DocBuilder, PageBuilder};
use kurbo::Affine;

use super::super::moves::Way;
use super::super::pace::PATIENCE;
use super::*;

const ASKED: Duration = Duration::from_secs(3);

fn glide(redrawn: Vec<u32>) -> ShapesGlide {
    let ways = vec![Way { back: (2.0, 1.0), shapes: vec![4, 5] }, Way { back: (-1.0, 0.0), shapes: vec![6] }];
    let moves = Moves { ways, redrawn };
    ShapesGlide::new((1, 1, 7), moves, (DocBuilder::new().page(1, PageBuilder::new()).build(), (0.5, 0.0)), ASKED)
}

#[test]
fn the_pictures_are_waited_for_from_the_command_on_and_no_longer() {
    let glide = glide(Vec::new());
    assert_eq!(glide.step(ASKED, PATIENCE, false), Step::Waits(PATIENCE));
    let late = PATIENCE - Duration::from_millis(1);
    assert_eq!(glide.step(ASKED + late, PATIENCE, true), Step::Waits(Duration::from_millis(1)));
    assert_eq!(glide.step(ASKED + PATIENCE, PATIENCE, false), Step::Over);
}

#[test]
fn a_glide_that_set_out_ends_once_its_time_is_over_and_the_page_is_there() {
    let mut glide = glide(Vec::new());
    let began = ASKED + Duration::from_millis(20);
    glide.began = Some(began);
    assert_eq!(glide.step(began, PATIENCE, true), Step::On(0.0, Some(FRAME)));
    let almost = LASTS - Duration::from_millis(1);
    assert!(
        matches!(glide.step(began + almost, PATIENCE, true), Step::On(_, Some(next)) if next == Duration::from_millis(1)),
        "the last frame is due at the end"
    );
    assert_eq!(glide.step(began + LASTS, PATIENCE, true), Step::Over);
    assert_eq!(glide.step(began + LASTS, PATIENCE, false), Step::On(1.0, None), "the shapes are there, and the page's picture is not");
    assert_eq!(glide.step(began + LASTS + WAITS_FOR_THE_PAGE, PATIENCE, false), Step::Over);
}

#[test]
fn the_page_is_taken_apart_by_the_ways_and_the_redrawn_are_the_last_part() {
    let view = Seen { to_px: Affine::new([100.0, 0.0, 0.0, -100.0, 0.0, 850.0]), width: 1100, height: 850 };
    let apart = glide(vec![9]).apart(&view, 4096, Some(PATIENCE));
    assert_eq!(apart.parts.iter().map(|part| part.shapes.clone()).collect::<Vec<_>>(), [vec![4, 5], vec![6], vec![9]]);
    // A shape that comes from two inches to the right and one up is on its way over the view from as far beside its place.
    assert_eq!(apart.parts[0].within, Rect::new(-200.0, 0.0, 1100.0, 950.0));
    assert_eq!(apart.parts[1].within, Rect::new(0.0, 0.0, 1200.0, 850.0));
    assert_eq!(apart.parts[2].within, Rect::new(0.0, 0.0, 1100.0, 850.0));
    let before = apart.before.unwrap();
    assert_eq!((before.shapes, before.carried), (vec![9], (0.5, 0.0)));
    assert!(glide(Vec::new()).apart(&view, 4096, None).before.is_none(), "nothing to show as it was");
}

#[test]
fn a_part_is_as_far_from_its_place_as_the_way_that_is_left() {
    assert_eq!(still_away((2.0, -4.0), 0.0), (2.0, -4.0));
    assert_eq!(still_away((2.0, -4.0), 0.75), (0.5, -1.0));
    assert_eq!(still_away((2.0, -4.0), 1.0), (0.0, 0.0));
}
