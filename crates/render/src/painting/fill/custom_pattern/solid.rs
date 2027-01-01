//! A tile that a file holds as a picture has no clear part: another program draws a clear part of a repeated picture black. What the pattern does not paint is the ground, and the
//! transparency of the whole fill is said beside the picture, not in it.

use diacraft_color::Rgba;

use super::{Mark, Part, TileColours};

/// The color under the marks of a tile that is written as a picture: the paper, white. Nothing is painted between the marks of a pattern.
pub(super) const fn ground() -> Rgba {
    Rgba::WHITE
}

/// The alpha of the most opaque color that a mark of `parts` is painted in, in `colours`: how opaque the fill is as a whole, all of it for a tile with no mark.
pub(super) fn whole(parts: &[Part], colours: TileColours) -> u8 {
    let painted = parts.iter().flat_map(|part| {
        let fill = part.fill_colour.filter(|_| !part.fill.is_empty()).map(|own| colours.of(own, Mark::Fill));
        let line = part.stroke_colour.filter(|_| !part.stroke.is_empty()).map(|own| colours.of(own, Mark::Line));
        [fill, line]
    });
    painted.flatten().map(|colour| colour.a).max().unwrap_or(u8::MAX)
}

/// `colour` as it is painted on the tile of a fill that is `whole` opaque as a whole: the part of its transparency that the fill's own opacity does not say.
pub(super) fn within(colour: Rgba, whole: u8) -> Rgba {
    let whole = u32::from(whole);
    let a = (u32::from(colour.a) * 255 + whole / 2).checked_div(whole).unwrap_or(0);
    Rgba { a: u8::try_from(a).unwrap_or(u8::MAX), ..colour }
}

/// The alpha `whole` as whole percent.
pub(super) fn percent(whole: u8) -> u8 {
    u8::try_from((u16::from(whole) * 100 + 127) / 255).unwrap_or(100)
}
