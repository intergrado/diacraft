use diacraft_engine::doc::Document;

use super::*;

fn work(by: P) -> Option<RouteWork> {
    Some(RouteWork { doc: Document::new_blank(), page: 1, ids: vec![], by, connectors: vec![] })
}

/// Waits for the thread's answer, with the pointer where the routes were asked for.
fn answered(routes: &mut Routes, ctx: &Context, clock: &Clock, by: P) {
    for _ in 0..6_000 {
        routes.update(ctx, (clock, false), by, || None);
        if !routes.are_awaited() {
            return;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    panic!("the thread did not answer");
}

/// Asks for the routes of one place after another until the thread has not answered by the time the call comes back: it may be that fast. Gives the place still asked for and the one before it.
fn asked(routes: &mut Routes, ctx: &Context, clock: &Clock, from: P) -> (P, P) {
    let mut last = from;
    for step in 1..=10_000 {
        let by = (from.0 + f64::from(step), from.1);
        let mut is_made = false;
        routes.update(ctx, (clock, false), by, || {
            is_made = true;
            work(by)
        });
        assert!(is_made, "another place is asked for");
        if routes.are_awaited() {
            return (by, last);
        }
        assert_eq!(routes.came.as_ref().map(|(of, _)| *of), Some(by), "the answer that came at once");
        last = by;
    }
    panic!("the thread always answered at once");
}

#[test]
fn one_place_is_worked_out_at_a_time_and_the_newest_is_next() {
    let (ctx, clock, mut routes) = (Context::default(), Clock::manual(), Routes::default());
    let (first, _) = asked(&mut routes, &ctx, &clock, (0.0, 0.0));
    answered(&mut routes, &ctx, &clock, first);
    assert_eq!(routes.came.as_ref().map(|(by, _)| *by), Some(first));
    routes.update(&ctx, (&clock, false), first, || panic!("the pointer stands still"));
    let (_, shown) = asked(&mut routes, &ctx, &clock, first);
    assert_eq!(routes.came.as_ref().map(|(by, _)| *by), Some(shown), "the last ones show meanwhile");
}

#[test]
fn routes_that_took_too_long_are_not_asked_for_again() {
    let (ctx, clock, mut routes) = (Context::default(), Clock::manual(), Routes::default());
    let (by, _) = asked(&mut routes, &ctx, &clock, (0.0, 0.0));
    clock.advance(TOO_LONG + Duration::from_millis(1));
    answered(&mut routes, &ctx, &clock, by);
    assert!(routes.came.is_none(), "the lines are straight");
    routes.update(&ctx, (&clock, false), (by.0 + 1.0, 0.0), || panic!("and stay so"));
    let mut inline = Routes::default();
    inline.update(&ctx, (&clock, true), (1.0, 0.0), || work((1.0, 0.0)));
    assert!(inline.came.is_some() && !inline.are_awaited(), "with no thread the answer is there at once");
}
