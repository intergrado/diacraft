//! Which cells of words that run down the shape's own style says.

use std::collections::HashSet;

use super::{Kind, P, turn_own};

fn owned(keys: &[P], across: bool) -> Vec<&'static str> {
    let keys: HashSet<(Kind, P)> = keys.iter().map(|p| (Kind::Graphic, *p)).collect();
    // (The names that level words give the own style, a line's color beside them.)
    let mut own = vec!["LineColor", "VerticalAlign", "TopMargin"];
    turn_own(&keys, across, &mut own);
    own
}

#[test]
fn a_margin_of_words_that_run_down_is_own_by_the_padding_it_is_read_from_once_turned() {
    assert_eq!(owned(&[P::PaddingTop], false), ["LineColor", "RightMargin"]);
    assert_eq!(owned(&[P::PaddingLeft], false), ["LineColor", "TopMargin"]);
    assert_eq!(owned(&[P::PaddingRight, P::PaddingBottom], false), ["LineColor", "BottomMargin", "LeftMargin"]);
    assert_eq!(owned(&[P::Padding], false), ["LineColor", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin"]);
}

#[test]
fn the_place_across_is_own_where_the_own_style_states_the_alignment_across() {
    assert_eq!(owned(&[], false), ["LineColor"]);
    assert_eq!(owned(&[P::TextareaVerticalAlign], true), ["LineColor", "VerticalAlign"]);
}
