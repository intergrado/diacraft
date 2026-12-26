//! The page that a draw.io page's colour becomes, by the names it has had.

use diacraft_testkit::build::DocBuilder;

use super::drawio_save_shapes::{colour_page, diagrams, letter, save};

/// A colour page named as saved before the name changed, or with the number of a second one, goes back to a `background` as one named as today does.
#[test]
fn a_colour_page_named_as_before_or_with_a_number_goes_back_to_a_background() {
    for name in ["Background color", "Background color (2)", "Background colour", "Background colour (2)"] {
        let doc = DocBuilder::new().page(0, letter().name("A").back_page(1)).page(1, colour_page(name, "0")).build();
        let (xml, saved) = save(&doc);
        assert_eq!(diagrams(&xml).len(), 1, "{name}: {xml}");
        assert_eq!(saved.pages, 1, "{name}");
        assert!(xml.contains(r##"background="#FFCC00""##), "{name}: {xml}");
        assert!(!xml.contains(r#"id="p1""#), "{name}: {xml}");
    }
}
