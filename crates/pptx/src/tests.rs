use super::*;
use diacraft_opc::{Limits, Package};

#[test]
fn each_slide_has_its_image_part_title_and_layout_relationship() {
    let mut deck = Deck::new(2).unwrap();
    deck.add("First <view>", 1600, 900, b"one").unwrap();
    deck.add("Second & view", 800, 900, b"two").unwrap();
    let bytes = deck.finish().unwrap();
    let package = Package::read(&bytes, &Limits::default()).unwrap();
    assert!(package.parts().any(|name| name == "/ppt/presentation.xml"));
    let presentation = package.rels("/ppt/presentation.xml").unwrap();
    assert_eq!(presentation.len(), 4);
    assert!(presentation.items.iter().any(|row| row.target.as_deref() == Some("/ppt/presProps.xml")));
    for (number, escaped_name) in [(1, "First &lt;view&gt;"), (2, "Second &amp; view")] {
        let slide = format!("/ppt/slides/slide{number}.xml");
        let image = format!("/ppt/media/image{number}.png");
        let xml = std::str::from_utf8(package.part(&slide).unwrap()).unwrap();
        assert!(xml.contains(escaped_name));
        assert!(xml.contains("<p:pic>"));
        assert_eq!(package.content_type(&image), Some("image/png"));
        assert_eq!(package.rels(&slide).unwrap().len(), 2);
    }
}

#[test]
fn portrait_and_landscape_are_fitted_without_stretching() {
    assert_eq!(fit(1600, 900), Some((0, 0, SLIDE_W, SLIDE_H)));
    assert_eq!(fit(900, 1600), Some(((SLIDE_W - SLIDE_H * 9 / 16) / 2, 0, SLIDE_H * 9 / 16, SLIDE_H)));
    assert_eq!(fit(1, 0), None);
}
