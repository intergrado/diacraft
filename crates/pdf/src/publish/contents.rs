//! The contents list of a published file: one open entry for the drawing, with a line for each page under it.

use craft_pdf::write::backend as krilla;
use krilla::destination::XyzDestination;
use krilla::geom::Point;
use krilla::outline::{Outline, OutlineNode};

use super::PublishPage;

/// The contents list `contents` over `pages`, each entry going to the top left of its page.
pub(super) fn outline(contents: &str, pages: &[PublishPage]) -> Outline {
    let top = |page: usize| XyzDestination::new(page, Point::from_xy(0.0, 0.0));
    let mut drawing = OutlineNode::new(contents.to_owned(), top(0)).with_open(true);
    for (n, page) in pages.iter().enumerate() {
        drawing.push_child(OutlineNode::new(page.name.clone(), top(n)));
    }
    let mut outline = Outline::new();
    outline.push_child(drawing);
    outline
}
