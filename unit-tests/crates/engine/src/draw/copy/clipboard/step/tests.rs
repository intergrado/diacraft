use super::*;

#[test]
fn paste_step_takes_only_positive_sides_and_falls_back_to_eleven_inches_when_neither_counts() {
    use diacraft_testkit::build::{DocBuilder, PageBuilder};
    let step = |width: Option<&str>, height: Option<&str>, scale: Option<(&str, &str)>| {
        let mut page = PageBuilder::new();
        if let Some(width) = width {
            page = page.cell("PageWidth", width);
        }
        if let Some(height) = height {
            page = page.cell("PageHeight", height);
        }
        if let Some((paper, drawing)) = scale {
            page = page.cell("PageScale", paper).cell("DrawingScale", drawing);
        }
        let doc = DocBuilder::new().page(1, page).build();
        paste_step(&doc, 1)
    };
    assert!((step(Some("8.5"), Some("11"), None) - 0.33).abs() < 1e-12, "upright Letter steps by its height");
    assert!((step(Some("11"), Some("8.5"), None) - 0.33).abs() < 1e-12, "Letter across steps by its width");
    assert!((step(Some("8.5"), None, None) - 0.255).abs() < 1e-12, "a missing height does not count");
    assert!((step(None, Some("5"), None) - 0.15).abs() < 1e-12, "the height alone counts");
    assert!((step(Some("0"), Some("11"), None) - 0.33).abs() < 1e-12, "zero width is no width");
    assert!((step(Some("-4"), Some("0"), None) - 0.33).abs() < 1e-12, "neither side counts, so eleven inches");
    assert!((step(None, None, Some(("1", "10"))) - 3.3).abs() < 1e-12, "eleven inches on paper at ten drawing units to the inch");
}
