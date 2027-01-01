use super::*;
use crate::read::elements::geometry::ViewBox;
use crate::read::elements::shapes::Units;
use crate::read::elements::stretch::Stretch;

fn space(vb: ViewBox, stretch: Stretch) -> Space {
    Space { w: 12.0, h: 4.0, u: Units { width: None, height: None }, vb, stretch }
}

#[test]
fn components_of_a_handle_position() {
    let space = space(ViewBox { left: 10.0, top: 20.0, width: 100.0, height: 200.0 }, Stretch::default());
    let read = |text: &str| component(text, &space, Axis::X);
    assert!(matches!(read("$3"), Comp::Modifier(3)));
    assert!(matches!(read(" $0 "), Comp::Modifier(0)));
    for (word, want) in
        [("left", 10.0), ("top", 20.0), ("right", 110.0), ("bottom", 220.0), ("width", 100.0), ("height", 200.0), ("7", 7.0), ("-7.5", -7.5)]
    {
        assert!(matches!(read(word), Comp::Constant(q) if q.v == want), "{word}");
    }
    for text in ["?f0", "$x", "$-1", "1+1", "", "nope"] {
        assert!(matches!(read(text), Comp::Formula), "{text:?}");
    }
}

#[test]
fn on_a_way_that_stretches_the_far_side_of_a_handle_goes_out_with_the_box() {
    let vb = ViewBox { left: 0.0, top: 0.0, width: 1000.0, height: 1000.0 };
    let space = space(vb, Stretch::of(Some("500"), Some("500"), None, (12.0, 4.0)));
    for word in ["right", "1000"] {
        let Comp::Constant(q) = component(word, &space, Axis::X) else { panic!("{word}") };
        assert_eq!((q.v, q.e.as_deref()), (3000.0, Some("User.ODFViewWidth")), "{word}");
    }
    for word in ["1000.0", "width", "500"] {
        assert!(matches!(component(word, &space, Axis::X), Comp::Constant(q) if q.e.is_none()), "{word}");
    }
}
