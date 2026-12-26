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
    let four = set.add().unwrap();
    assert_eq!(four, 4, "the id 1 is not used again");
    assert_eq!(set.views.number(four), Some(1), "but the number 1 is");
    assert_eq!(set.views.ids().collect::<Vec<_>>(), [2, 3, 4], "in the order the views were opened");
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
