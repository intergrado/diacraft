//! The own size of an SVG: its root's `width` and `height`, else its view box (a `px` is 1/96 inch).

use diacraft_container::Work;
use diacraft_container::xml::{ParseOptions, XmlLimits};
use diacraft_container::xml_scan::{AttrSpan, scan_tags_with, tag_attributes};

use super::{INCH, sized};

/// The sides of the drawing, in micrometres.
pub(super) fn size(bytes: &[u8]) -> Option<[u32; 2]> {
    let (start, end) = root_tag(bytes)?;
    let mut spans = Vec::new();
    tag_attributes(bytes, start, end, &mut spans)?;
    let said = |name: &str| {
        let span: &AttrSpan = spans.iter().find(|a| bytes.get(a.name.0..a.name.1) == Some(name.as_bytes()))?;
        std::str::from_utf8(bytes.get(span.value.0..span.value.1)?).ok()
    };
    if let (Some(width), Some(height)) = (said("width").and_then(pixels), said("height").and_then(pixels)) {
        return sized(width * INCH / 96.0, height * INCH / 96.0);
    }
    let mut numbers = said("viewBox")?.split(|c: char| c == ',' || c.is_ascii_whitespace()).filter(|n| !n.is_empty()).map(str::parse::<f64>);
    let (width, height) = (numbers.nth(2)?.ok()?, numbers.next()?.ok()?);
    sized(width * INCH / 96.0, height * INCH / 96.0)
}

/// Where the root's start tag lies.
fn root_tag(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut found = None;
    let options = ParseOptions { allow_external_doctype: true, ..ParseOptions::default() };
    // The visit stops the scan at the first tag.
    let _stopped = scan_tags_with(bytes, &XmlLimits::default(), options, &mut Work::default(), |tag| {
        found = Some((tag.start, tag.end));
        Err(())
    });
    found
}

/// A length of an SVG's root in `px`: a number alone or with a unit of length; `None` for a percentage or another unit.
fn pixels(said: &str) -> Option<f64> {
    let said = said.trim();
    let units = [("px", 1.0), ("cm", 96.0 / 2.54), ("mm", 96.0 / 25.4), ("in", 96.0), ("pt", 96.0 / 72.0), ("pc", 16.0)];
    let (number, factor) = units.iter().find_map(|(unit, factor)| said.strip_suffix(unit).map(|n| (n, *factor))).unwrap_or((said, 1.0));
    let number: f64 = number.trim_end().parse().ok()?;
    (number > 0.0).then_some(number * factor)
}
