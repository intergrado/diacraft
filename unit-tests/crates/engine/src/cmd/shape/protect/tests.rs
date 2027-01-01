//! The words of a layout, a replace and a theme that locked layers refused whole: what they were before each was one whole sentence.

use crate::cmd::relayout::layer_refusal;

/// The reason of the refusal of a layout of `shapes` shapes, all on a locked layer, that was not `done`.
fn refused(shapes: u32, done: &str) -> String {
    let ids: Vec<u32> = (1..=shapes).collect();
    layer_refusal("page.layout", &ids, done).reason().into_owned()
}

#[test]
fn the_refusal_of_a_layout_names_the_shapes_and_what_was_not_done() {
    let rest = |done: &str| format!("on a locked layer, so nothing was {done}: unlock the layer first");
    for done in ["laid out", "spaced", "turned", "moved", "lined up", "lined up and spaced"] {
        assert_eq!(refused(0, done), format!("shapes  are {}", rest(done)));
        assert_eq!(refused(1, done), format!("shape 1 is {}", rest(done)));
        assert_eq!(refused(2, done), format!("shapes 1, 2 are {}", rest(done)));
        assert_eq!(refused(5, done), format!("shapes 1, 2, 3, 4, 5 are {}", rest(done)));
        assert_eq!(refused(6, done), format!("shapes 1, 2, 3, 4, 5 and 1 more are {}", rest(done)));
        assert_eq!(refused(1000, done), format!("shapes 1, 2, 3, 4, 5 and 995 more are {}", rest(done)));
    }
}
