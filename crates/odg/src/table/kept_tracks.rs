//! What the rows and columns of a `table:table` element that a drawing keeps say of their sizes, for a table that a save writes anew: the save gives a row or a column another
//! style only where opening would find another size than the drawing shows.

use diacraft_doc::{KeptStyle, RawElement, RawNode, local_name};

use super::MAX_TABLE_CELLS;
use super::counts::stated_in;
use crate::read::values::units::length;

/// The hundredths of a millimetre in an inch.
const PER_INCH: f64 = 2540.0;

/// The containers of the kept styles that a name is looked for in, for an element of `content.xml`: the automatic ones first.
const OF_CONTENT: [&str; 5] = ["auto", "unused", "auto-styles", "unused-styles", "common"];

/// The same for an element of `styles.xml`.
const OF_STYLES: [&str; 5] = ["auto-styles", "unused-styles", "auto", "unused", "common"];

/// The rows of a table.
pub(crate) const ROWS: Track = Track {
    family: "table-row",
    properties: "table-row-properties",
    size: "row-height",
    least: "min-row-height",
    fitted: "use-optimal-row-height",
    names: "ro",
};

/// The columns of a table.
pub(crate) const COLUMNS: Track = Track {
    family: "table-column",
    properties: "table-column-properties",
    size: "column-width",
    least: "",
    fitted: "use-optimal-column-width",
    names: "co",
};

/// How the styles of one direction of a table say the size of a track.
pub(crate) struct Track {
    /// The `style:family` of the styles.
    pub family: &'static str,
    /// The element of a style that holds the size.
    pub properties: &'static str,
    /// The attribute that says the size.
    pub size: &'static str,
    /// The attribute that says it for another program, when the style states none, or `""`.
    pub least: &'static str,
    /// The attribute that says that another program fits the size.
    pub fitted: &'static str,
    /// What the name of a style made here starts with.
    pub names: &'static str,
}

/// The kept style of the family of `track` that is called `name`, `of_styles_part` for an element of `styles.xml`, with the word of its container (`common` for a common style).
pub(crate) fn kept_style<'a>(styles: &'a [KeptStyle], track: &Track, name: &str, of_styles_part: bool) -> Option<(&'static str, &'a KeptStyle)> {
    let containers = if of_styles_part { OF_STYLES } else { OF_CONTENT };
    containers.iter().find_map(|container| {
        let found = styles.iter().find(|style| &*style.name == name && style.family.split_once(':') == Some((*container, track.family)))?;
        Some((*container, found))
    })
}

/// The properties element of a style of a track.
pub(crate) fn properties<'a>(style: &'a RawElement, track: &Track) -> Option<&'a RawElement> {
    style.children.iter().find_map(|node| match node {
        RawNode::Element(child) if local_name(&child.name) == track.properties => Some(child),
        _ => None,
    })
}

/// The value of the attribute whose name without a prefix is `local`.
pub(crate) fn attribute<'a>(element: &'a RawElement, local: &str) -> Option<&'a str> {
    element.attrs.iter().find(|(name, _)| local_name(name) == local).map(|(_, value)| value)
}

/// The size the style states, in whole hundredths of a millimetre: its own, else what its common parent states.
pub(crate) fn size_of(styles: &[KeptStyle], track: &Track, style: &RawElement) -> Option<i64> {
    own_size(track, style).or_else(|| {
        let parent = attribute(style, "parent-style-name")?;
        let common = styles.iter().find(|held| &*held.name == parent && held.family.split_once(':') == Some(("common", track.family)))?;
        own_size(track, &common.element)
    })
}

#[expect(clippy::cast_possible_truncation, reason = "a length of a table is far below 2^63 hundredths of a millimetre")]
fn own_size(track: &Track, style: &RawElement) -> Option<i64> {
    let properties = properties(style, track)?;
    let said = attribute(properties, track.size).or_else(|| attribute(properties, track.least))?;
    let inches = length(said)?.inches;
    (inches.is_finite() && inches >= 0.0).then(|| (inches * PER_INCH).round() as i64)
}

/// The height that each row of `table` states, a repeated row as often as it stands, at most as many as a table has places.
pub fn stated_row_heights(table: &RawElement, styles: &[KeptStyle], of_styles_part: bool) -> Vec<Option<i64>> {
    let mut out = Vec::new();
    // The rows in the order of the table: a group of rows is gone through where it stands.
    let mut open = vec![table.children.iter()];
    while let Some(nodes) = open.last_mut() {
        let Some(node) = nodes.next() else {
            open.pop();
            continue;
        };
        let RawNode::Element(child) = node else { continue };
        match local_name(&child.name) {
            "table-row" => {
                let style = attribute(child, "style-name").and_then(|name| kept_style(styles, &ROWS, name, of_styles_part));
                let height = style.and_then(|(_, style)| size_of(styles, &ROWS, &style.element));
                let left = MAX_TABLE_CELLS.saturating_sub(out.len());
                let times = (stated_in(child, "number-rows-repeated") as usize).min(left);
                out.extend(std::iter::repeat_n(height, times));
            }
            "table-rows" | "table-header-rows" | "table-row-group" => open.push(child.children.iter()),
            _ => {}
        }
        if out.len() >= MAX_TABLE_CELLS {
            break;
        }
    }
    out
}
