use egui::{Rect, pos2, vec2};

use super::*;

#[test]
fn the_header_is_over_the_body_at_the_right_and_beside_it_at_the_other_sides() {
    assert_eq!(Form::at(Side::Right), Form::Over);
    for side in [Side::Left, Side::Top, Side::Bottom] {
        assert_eq!(Form::at(side), Form::Beside);
    }
}

#[test]
fn a_header_and_a_body_share_the_pane_over_the_row_of_its_tabs() {
    let rect = Rect::from_min_size(pos2(10.0, 20.0), vec2(300.0, 400.0));
    let (head, body) = Form::Over.parts(rect, 26.0);
    assert_eq!(head, Rect::from_min_max(pos2(10.0, 20.0), pos2(310.0, 48.0)));
    assert_eq!(body, Rect::from_min_max(pos2(10.0, 48.0), pos2(310.0, 394.0)));
    let (head, body) = Form::Beside.parts(rect, 26.0);
    assert_eq!(head, Rect::from_min_max(pos2(10.0, 20.0), pos2(34.0, 394.0)));
    assert_eq!(body, Rect::from_min_max(pos2(34.0, 20.0), pos2(310.0, 394.0)));
    // A pane with no room gives neither a size under nothing.
    let none = Rect::from_min_size(pos2(0.0, 0.0), vec2(5.0, 5.0));
    for form in [Form::Over, Form::Beside] {
        let (head, body) = form.parts(none, 26.0);
        assert!(head.height() >= 0.0 && body.height() >= 0.0 && body.width() >= 0.0, "{form:?}: {head:?} {body:?}");
    }
}
