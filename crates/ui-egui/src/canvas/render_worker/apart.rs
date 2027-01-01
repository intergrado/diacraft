//! A page to draw in parts: the page without some of its shapes, those shapes alone on one picture, and what stood in their place before.

mod apart_images;
mod drawn;

pub use drawn::Drawn;

pub(crate) use apart_images::ApartImages;

use std::sync::Arc;
use std::time::Duration;

use diacraft_engine::doc::Document;
use diacraft_render::Part;

/// What to draw of the page of a [`Job`](super::Job) in place of its picture: up to three pictures at the job's pixels to the inch, all of them or none.
pub struct Apart {
    /// The shapes that stand alone, in parts that move by themselves. The page is drawn without all of them.
    pub parts: Vec<Part>,
    /// The shapes that are shown as they were.
    pub before: Option<Earlier>,
    /// Whether the page without the shapes is wanted too.
    pub ground: bool,
    /// The most pixels a side of a picture may have.
    pub most: u32,
    /// How long the pictures may take together; `None` for the job's own limits.
    pub time: Option<Duration>,
}

/// Shapes of the page as a drawing before this one has them: through the job's view, on clear ground.
pub struct Earlier {
    pub doc: Arc<Document>,
    /// How far the page was carried since, in paper inches: what stood somewhere then stands that much farther now.
    pub carried: (f64, f64),
    pub shapes: Vec<u32>,
}

impl Apart {
    /// The `ID`s of the shapes that stand alone.
    pub(super) fn taken_out(&self) -> Vec<u32> {
        self.parts.iter().flat_map(|part| part.shapes.iter().copied()).collect()
    }
}
