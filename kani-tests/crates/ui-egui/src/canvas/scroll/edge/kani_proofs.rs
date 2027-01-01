//! A drag held near an edge of the drawing area: which way it pushes the view (`toward`) and how far in a frame (`EdgeScroll::follow`).
use egui::pos2;

use super::*;

/// `toward` for **any** drawing area, one of no size, turned inside out or without end included, and **any** pointer: a push of one step or none each way, only from inside the area, toward the
/// edge that is 16 points away or nearer, and none where both are.
#[kani::proof]
fn a_pointer_pushes_the_view_toward_the_edge_it_is_near() {
    let area = Rect::from_min_max(pos2(kani::any(), kani::any()), pos2(kani::any(), kani::any()));
    let at = pos2(kani::any(), kani::any());
    kani::assume(at.x.is_finite() & at.y.is_finite());
    let push = toward(area, at);
    if !area.contains(at) {
        assert!((push.x == 0.0) & (push.y == 0.0));
        return;
    }
    let way = |low: f32, high: f32| f32::from(i8::from(high <= ZONE) - i8::from(low <= ZONE));
    assert!(push.x == way(at.x - area.left(), area.right() - at.x));
    assert!(push.y == way(at.y - area.top(), area.bottom() - at.y));
    kani::cover!((push.x == 1.0) & (push.y == -1.0), "the upper right corner");
    kani::cover!((push.x == 0.0) & (push.y == 0.0) & (area.width() > 100.0), "the middle");
    kani::cover!((push.x == 0.0) & (area.width() < 10.0) & (push.y == 1.0), "an area narrower than its zones");
}

/// Any time the window's clock can say in the 136 years after the program's start, to the nanosecond.
fn any_time() -> Duration {
    let nanos: u32 = kani::any();
    kani::assume(nanos < 1_000_000_000);
    Duration::new(u64::from(kani::any::<u32>()), nanos)
}

fn any_time_or_none() -> Option<Duration> {
    if kani::any() { Some(any_time()) } else { None }
}

/// `EdgeScroll::follow` for **any** state a drag can be in and any time after the pointer came to rest (the window's clock does not go back): the view waits no longer than 0.3 s, moves no farther
/// than 80 points each way in a frame, and only when the pointer has rested in the zone for 0.3 s. A drag that has not been clear of the zone moves nothing.
#[kani::proof]
fn a_drag_at_an_edge_moves_the_view_only_after_its_wait_and_a_little_at_a_time() {
    let area = Rect::from_min_max(pos2(0.0, 0.0), pos2(800.0, 600.0));
    let point = || pos2(f32::from(kani::any::<i16>()), f32::from(kani::any::<i16>()));
    let (began, at, now) = (point(), point(), any_time());
    let before = (any_time_or_none(), any_time_or_none());
    kani::assume(before.0.is_none_or(|since| since <= now));
    let armed: Option<bool> = kani::any();
    let mut edge = EdgeScroll { armed, since: before.0, moved: before.1, before: None };
    match edge.follow(area, began, at, now) {
        Edge::Clear => {
            assert!(edge.since.is_none() & edge.moved.is_none());
        }
        Edge::Wait(left) => {
            assert!((left > Duration::ZERO) & (left <= DELAY));
            assert!(armed != Some(false));
        }
        Edge::Scroll(by) => {
            assert!((by.x.abs() <= 80.0) & (by.y.abs() <= 80.0));
            assert!(armed != Some(false));
            assert!(before.0.is_some_and(|since| now >= since.saturating_add(DELAY)));
            assert!(edge.moved == Some(now));
            kani::cover!((by.x == 80.0) & (by.y == 0.0), "the most in a frame");
            kani::cover!((by.x == 0.0) & (by.y == 0.0), "the first frame after the wait");
        }
    }
    kani::cover!((armed == Some(false)) & (edge.armed == Some(true)), "a drag that has left the zone it began in");
}
