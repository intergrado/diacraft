//! A picture of the report in the flow: its bytes, scaled to the room between the margins, and the text under it.

use std::sync::Arc;

use craft_flow::{FBlock, Img, Inline, Para};
use craft_wordmodel::{Align, ParaProps, SectionProps};
use diacraft_report::Picture;

use crate::bookmarks::Bookmarks;
use crate::runs::{Look, clean, inlines};

/// Points to an inch.
const POINTS: f64 = 72.0;

/// The room kept, in points, under a picture and above it for its caption and for the headings that stand with it.
const KEPT: f64 = 90.0;

/// How much a small picture may be made larger.
const MOST_ENLARGED: f64 = 1.5;

/// What gives the writer the picture of a slot, as the bytes of a PNG.
pub trait PngPictures {
    /// The PNG of `slot`, or why it cannot be drawn, in words for a person.
    fn png(&mut self, slot: u32) -> Result<Vec<u8>, String>;
}

/// The paragraph of the picture and, when it has a caption, the paragraph under it, on the page of `section`.
pub(crate) fn blocks(picture: &Picture, png: Vec<u8>, section: &SectionProps, bookmarks: &Bookmarks) -> Vec<FBlock> {
    let (width, height) = fitted(picture, section);
    let image = Img {
        data: Arc::new(png),
        ext: "png".to_owned(),
        w: width,
        h: height,
        alt: clean(&picture.alt),
        float: None,
        object: None,
        crop: [0.0; 4],
        link: None,
    };
    let captioned = picture.caption.iter().any(|run| !run.text.is_empty());
    let mut blocks =
        vec![FBlock::Para(Para { inlines: vec![Inline::Image(image)], align: Some(Align::Center), keep_next: captioned, ..Para::default() })];
    if captioned {
        let extra = Some(Box::new(ParaProps { style: Some("Caption".to_owned()), ..ParaProps::default() }));
        let text = inlines(&picture.caption, Look::default(), bookmarks);
        blocks.push(FBlock::Para(Para { inlines: text, align: Some(Align::Center), extra, ..Para::default() }));
    }
    blocks
}

/// The width and the height of `picture` in points, as large as fits the room of `section`. The scale is taken in inches, so that no size a report accepts overflows.
fn fitted(picture: &Picture, section: &SectionProps) -> (f32, f32) {
    let across = f64::from(section.text_width()) / POINTS;
    let down = ((f64::from(section.text_height()) - KEPT) / POINTS).max(1.0);
    let scale = MOST_ENLARGED.min(across / picture.width).min(down / picture.height);
    (points(picture.width * scale * POINTS), points(picture.height * scale * POINTS))
}

/// A length in points, held to what a page takes.
fn points(length: f64) -> f32 {
    #[expect(clippy::cast_possible_truncation, reason = "a length between 1 and 1584 points")]
    let length = length.clamp(1.0, 1584.0) as f32;
    length
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/docx/src/pictures/tests.rs"]
mod tests;
