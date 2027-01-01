use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, ShapeType};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;

fn svg_media(n: usize) -> Arc<Media> {
    let svg = diacraft_testkit::mxfile::svg_square(n, false);
    Arc::new(Media { part: Arc::from(""), content_type: Arc::from("image/svg+xml"), bytes: Arc::from(svg.into_bytes()) })
}

fn picture(id: u32, media: &Arc<Media>) -> ShapeBuilder {
    let foreign = ForeignData { picture: Some(Arc::clone(media)), ..ForeignData::default() };
    ShapeBuilder::new(id).kind(ShapeType::Foreign).cell("Width", "1").cell("Height", "1").foreign(foreign)
}

/// The pages a command writes need the pictures of their shapes, of their backgrounds and of the masters those shapes are of, and no other page's; the drawing given is not changed.
#[test]
fn the_pictures_of_the_pages_written_their_backgrounds_and_masters_are_drawn_and_no_other() {
    let media = [1, 2, 3, 4].map(svg_media);
    let doc = DocBuilder::new()
        .master(5, MasterBuilder::new().shape(picture(1, &media[3])))
        .page(1, PageBuilder::new().back_page(2).shape(picture(1, &media[0])).shape(ShapeBuilder::new(2).master(5)))
        .page(2, PageBuilder::new().background().shape(picture(1, &media[1])))
        .page(3, PageBuilder::new().shape(picture(1, &media[2])))
        .build();
    let drawn = |doc: &Document| media.each_ref().map(|m| doc.stand_ins.png(m).is_some());
    let Cow::Owned(one) = for_output(&doc, Some(&[1])) else { panic!("pictures are missing") };
    assert_eq!(drawn(&one), [true, true, false, true]);
    let Cow::Owned(all) = for_output(&doc, None) else { panic!("pictures are missing") };
    assert_eq!(drawn(&all), [true; 4]);
    assert!(matches!(for_output(&all, None), Cow::Borrowed(_)), "with every PNG there, the drawing is as it is");
    assert_eq!(drawn(&doc), [false; 4], "the drawing given is not changed");
}
