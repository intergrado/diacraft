use std::cell::Cell;

use diacraft_units::Unit;

use super::*;

fn key(strip_left: f32) -> RulerKey {
    RulerKey {
        side: Side::Top,
        depth: 12.0,
        axis: RulerAxis { unit: Unit::InchFine, drawing_scale: 1.0, origin: 0.0 },
        density: 32.0,
        strip: Rect::from_min_max(Pos2::new(strip_left, 0.0), Pos2::new(strip_left + 200.0, 22.0)),
        zero: Pos2::new(0.0, 0.0),
        scale: 96.0,
        ppp: 1.0,
        colours: (Color32::BLACK, Color32::WHITE),
    }
}

fn kept_count(ctx: &Context, id: Id) -> usize {
    ctx.data(|d| d.get_temp::<Vec<Arc<RulerCache>>>(id)).map_or(0, |kept| kept.len())
}

#[test]
fn a_hundred_rulers_at_a_hundred_places_leave_sixteen_and_one_that_stands_still_is_made_once() {
    let ctx = Context::default();
    let id = Id::unique("test.ruler.cache");
    let made = Cell::new(0_usize);
    let first = ruler_cache(&ctx, id, key(0.0), || {
        made.set(made.get() + 1);
        (Mesh::default(), Vec::new())
    });
    let second = ruler_cache(&ctx, id, key(0.0), || {
        made.set(made.get() + 1);
        (Mesh::default(), Vec::new())
    });
    assert_eq!(made.get(), 1, "a ruler that stands still is drawn once");
    assert!(Arc::ptr_eq(&first, &second), "and the same cache comes back");
    for place in 1..100_u16 {
        let strip_left = f32::from(place);
        let _ = ruler_cache(&ctx, id, key(strip_left), || (Mesh::default(), Vec::new()));
    }
    assert_eq!(kept_count(&ctx, id), 16, "the last sixteen places are kept");
}
