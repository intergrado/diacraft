//! The header and the body of a pane (`Form::parts`).
use super::*;

/// A place on the screen in eighths of a point, up to 4,096 points either way.
fn eighths() -> f32 {
    f32::from(kani::any::<i16>()) / 8.0
}

/// `Form::parts` of a pane in **any** rectangle on a grid of eighths of a point, one of no size included, over a tab row of 0 to 31 points: the body begins where the header ends, neither is
/// turned inside out, both begin at the pane's corner, and neither goes past its right edge.
#[kani::proof]
fn the_body_of_a_pane_begins_where_its_header_ends() {
    let rect = Rect::from_min_max(pos2(eighths(), eighths()), pos2(eighths(), eighths()));
    kani::assume((rect.left() <= rect.right()) & (rect.top() <= rect.bottom()));
    let tabs = f32::from(kani::any::<u8>() & 31);
    let form = if kani::any() { Form::Over } else { Form::Beside };
    let (head, body) = form.parts(rect, tabs);
    assert!((head.min == rect.min) & (head.right() <= rect.right()) & (body.right() == rect.right()));
    assert!((head.left() <= head.right()) & (head.top() <= head.bottom()));
    assert!((body.left() <= body.right()) & (body.top() <= body.bottom()));
    if form == Form::Over {
        assert!((body.top() == head.bottom()) & (body.left() == rect.left()) & (head.height() == HEAD_H));
    } else {
        assert!((body.left() == head.right()) & (body.top() == rect.top()) & (head.width() <= UPRIGHT_W));
        assert!(head.bottom() == body.bottom());
    }
    kani::cover!((form == Form::Beside) & (head.width() < UPRIGHT_W), "a pane narrower than its header");
    kani::cover!((form == Form::Over) & (body.height() == 0.0), "a pane lower than its header");
    kani::cover!((form == Form::Beside) & (body.width() > 200.0) & (tabs > 0.0), "a pane of several");
}
