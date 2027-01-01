use crate::state::UiState;
use crate::state::drawings::Drawings;

use super::*;

/// The views of the only drawing of a window, which gives them their ids.
struct Set {
    views: DrawingViews,
    window: Drawings,
    source: Arc<PictureSource>,
}

impl Set {
    fn add(&mut self) -> Option<ViewId> {
        self.views.add(parked(&self.source), || self.window.next_view())
    }
}

fn parked(source: &Arc<PictureSource>) -> ParkedView {
    ParkedView::opened_like(&UiState::default(), source)
}

fn set() -> Set {
    Set { views: DrawingViews::new(), window: Drawings::new(true), source: Arc::new(PictureSource::system()) }
}

#[test]
fn a_new_set_has_one_view_in_front_and_numbered_one() {
    let views = DrawingViews::new();
    assert_eq!((views.count(), views.active()), (1, 1));
    assert!(!views.several());
    assert_eq!(views.number(1), Some(1));
    assert!(views.contains(1) && !views.contains(2));
    assert_eq!(views.behind(), None, "no view behind the only one");
}

#[test]
fn an_id_is_never_given_twice_and_a_number_is_given_again() {
    let mut set = set();
    let two = set.add().unwrap();
    let three = set.add().unwrap();
    assert_eq!((two, three), (2, 3));
    assert_eq!((set.views.number(two), set.views.number(three)), (Some(2), Some(3)));
    assert!(set.views.remove(1).is_some());
    assert_eq!((set.views.number(two), set.views.number(three)), (Some(1), Some(2)), "the numbers close the gap");
    let four = set.add().unwrap();
    assert_eq!(four, 4, "the id 1 is not used again");
    assert_eq!(set.views.number(four), Some(3), "but the number 3 is");
    assert_eq!(set.views.ids().collect::<Vec<_>>(), [2, 3, 4], "in the order the views were opened");
}

#[test]
fn closing_the_first_of_two_views_numbers_the_one_left_one_and_a_new_view_two() {
    let mut set = set();
    let second = set.add().unwrap();
    assert_eq!(set.views.number(second), Some(2));
    assert!(set.views.remove(1).is_some());
    assert_eq!(set.views.number(second), Some(1), "the one window left is numbered 1");
    assert!(!set.views.several());
    assert_eq!(set.views.first(), Some(second), "and its boxes are the ones the file keeps");
    let third = set.add().unwrap();
    assert_eq!(third, 3, "its id is never given again");
    assert_eq!((set.views.number(second), set.views.number(third)), (Some(1), Some(2)));
    assert_eq!(set.views.first(), Some(second), "the window that was there keeps the boxes the file keeps");
    assert_eq!(set.views.ids().collect::<Vec<_>>(), [second, third]);
}

#[test]
fn closing_the_second_of_two_views_leaves_the_first_numbered_one() {
    let mut set = set();
    let second = set.add().unwrap();
    assert!(set.views.remove(second).is_some());
    assert_eq!(set.views.number(1), Some(1), "the one window left is numbered 1");
    assert!(!set.views.several());
    assert_eq!(set.views.first(), Some(1));
}

#[test]
fn closing_the_first_of_three_views_leaves_no_gap_in_the_numbers() {
    let mut set = set();
    let (second, third) = (set.add().unwrap(), set.add().unwrap());
    assert!(set.views.remove(1).is_some());
    assert_eq!((set.views.number(second), set.views.number(third)), (Some(1), Some(2)), "two left: numbered from 1, in their order");
    assert!(set.views.several());
    assert_eq!(set.views.first(), Some(second), "the window with the lowest number left keeps the file's boxes");
    let fourth = set.add().unwrap();
    assert_eq!(set.views.number(fourth), Some(3), "a new view takes the next number");
}

#[test]
fn a_ninth_view_is_refused_and_leaves_the_set_as_it_was() {
    let mut set = set();
    for expected in 2..=8 {
        assert_eq!(set.add(), Some(expected));
    }
    assert_eq!(set.views.count(), MOST_VIEWS);
    assert_eq!(set.add(), None);
    assert_eq!(set.views.count(), MOST_VIEWS);
    assert_eq!(set.views.ids().collect::<Vec<_>>(), (1..=8).collect::<Vec<_>>());
    assert_eq!(set.window.next_view(), Some(9), "the refusal used up no id");
}

#[test]
fn closing_all_but_the_one_in_front_leaves_it_numbered_one() {
    let mut set = set();
    set.add();
    set.add();
    set.views.close_all_but_active();
    assert_eq!((set.views.count(), set.views.active()), (1, 1));
    assert_eq!(set.views.number(1), Some(1));
    assert!(!set.views.several());
}

/// Four hidden images of 8 million pixels leave the three hidden last.
#[test]
fn the_view_hidden_longest_loses_its_image_first() {
    let eight = 8_000_000;
    assert_eq!(images_to_drop(&[(1, eight), (2, eight), (3, eight), (4, eight)], HIDDEN_PIXELS), [0], "the first hidden goes");
    assert_eq!(images_to_drop(&[(4, eight), (3, eight), (2, eight), (1, eight)], HIDDEN_PIXELS), [3], "by when it was hidden, not by its place");
    assert!(images_to_drop(&[(1, eight), (2, eight), (3, eight)], HIDDEN_PIXELS).is_empty(), "three of them are the budget exactly");
    // The oldest goes until the rest fit: a big newer image takes the room of two older ones.
    assert_eq!(images_to_drop(&[(1, 3_000_000), (2, 8_000_000), (3, 20_000_000)], HIDDEN_PIXELS), [0, 1]);
    assert!(images_to_drop(&[], HIDDEN_PIXELS).is_empty());
}

#[test]
fn a_sum_of_pixels_that_overflows_is_checked() {
    assert_eq!(images_to_drop(&[(1, u64::MAX), (2, u64::MAX)], HIDDEN_PIXELS), [0, 1], "nothing wraps round: both are over the budget");
}

/// The windows by the order in which they opened have the numbers 1, 2, 3 and so on.
fn assert_no_gap(views: &DrawingViews, open: &[ViewId], what: &str) {
    let numbers: Vec<Option<u32>> = open.iter().map(|id| views.number(*id)).collect();
    let expected: Vec<Option<u32>> = (1..).take(open.len()).map(Some).collect();
    assert_eq!(numbers, expected, "{what}");
    assert_eq!((views.count(), views.first(), views.several()), (open.len(), open.first().copied(), open.len() > 1), "{what}");
}

/// Goes on from `steps`, which leave `open` windows (`None` opens one, a number closes the window at that place in the order of opening), to every order of `left` more, with one window to six.
/// → how many orders there are.
fn in_every_order(source: &Arc<PictureSource>, steps: &mut Vec<Option<usize>>, open: usize, left: usize) -> usize {
    if left == 0 {
        let source = Arc::clone(source);
        let views = DrawingViews::with_first(1, Arc::clone(&source));
        let (mut set, mut windows) = (Set { views, window: Drawings::new(true), source }, vec![1]);
        for (done, step) in steps.iter().enumerate() {
            match step {
                None => windows.push(set.add().unwrap()),
                Some(place) => assert!(set.views.remove(windows.remove(*place)).is_some()),
            }
            assert_no_gap(&set.views, &windows, &format!("{:?}", &steps[..=done]));
        }
        return 1;
    }
    let mut orders = 0;
    let closes = (0..open).filter(|_| open > 1).map(Some);
    for step in closes.chain((open < 6).then_some(None)) {
        steps.push(step);
        orders += in_every_order(source, steps, if step.is_none() { open + 1 } else { open - 1 }, left - 1);
        steps.pop();
    }
    orders
}

#[test]
fn the_numbers_have_no_gap_after_every_order_of_eight_openings_and_closings() {
    let source = Arc::new(PictureSource::system());
    assert_eq!(in_every_order(&source, &mut Vec::new(), 1, 8), 2_144);
}

#[test]
fn the_numbers_have_no_gap_while_six_windows_close_in_every_order() {
    let source = Arc::new(PictureSource::system());
    // Six windows are open after five steps. Each order closes five of them, and then one more opens.
    for order in 0..720_usize {
        let mut steps = vec![None; 5];
        let mut rest = order;
        for open in (2..=6_usize).rev() {
            steps.push(Some(rest % open));
            rest /= open;
        }
        steps.push(None);
        assert_eq!(in_every_order(&source, &mut steps, 2, 0), 1);
    }
}
