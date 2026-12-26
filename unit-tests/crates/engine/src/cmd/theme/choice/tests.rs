//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

/// The reason of a theme that `locked` shapes on a locked layer and `theme_locked` shapes with a theme lock refused whole.
fn refused(locked: usize, theme_locked: usize) -> String {
    let applied = Applied { locked, theme_locked, ..Applied::default() };
    refuse_if_all_locked("theme.apply", &applied).unwrap_err().reason().into_owned()
}

#[test]
fn a_theme_that_nothing_took_says_why_with_the_counts() {
    let clear = "; a lock is cleared in the Protection dialog or the ShapeSheet";
    assert!(refuse_if_all_locked("theme.apply", &Applied::default()).is_ok());
    let layer = "on a locked layer, so nothing was changed: unlock the layer first";
    assert_eq!(refused(1, 0), format!("1 shape is {layer}"));
    assert_eq!(refused(2, 0), format!("2 shapes are {layer}"));
    assert_eq!(refused(1000, 0), format!("1000 shapes are {layer}"));
    let one = "1 shape keeps its own look, as its theme locks say";
    let many = |n: usize| format!("{n} shapes keep their own look, as their theme locks say");
    assert_eq!(refused(0, 1), format!("{one}, so nothing was changed{clear}"));
    assert_eq!(refused(0, 2), format!("{}, so nothing was changed{clear}", many(2)));
    assert_eq!(refused(0, 1000), format!("{}, so nothing was changed{clear}", many(1000)));
    let both = |shapes: &str, kept: &str| format!("{shapes} on a locked layer and {kept}, so nothing was changed: unlock the layer first{clear}");
    assert_eq!(refused(1, 1), both("1 shape is", one));
    assert_eq!(refused(2, 1), both("2 shapes are", one));
    assert_eq!(refused(1, 2), both("1 shape is", &many(2)));
    assert_eq!(refused(1000, 1000), both("1000 shapes are", &many(1000)));
}
