//! The sentences of a write of a scene.

use super::row;
use crate::counted;

/// Every class of the table, in order, each with its one and its many sentence: `{n}` is the count, `{names}` the names of the cases and `{saved}` `saved`, or `copied` for a copy.
pub(super) const SCENE_CLASSES: &[(&str, &str, &str)] = &[
    row(
        "excalidraw_write_pages_left_out",
        counted!(
            // i18n: saved = saved | copied
            "{n} other page was not {saved}: {names}.",
            "{n} other pages were not {saved}: {names}."
        ),
    ),
    row(
        "excalidraw_write_hidden_left_out",
        counted!(
            // i18n: saved = saved | copied
            "{n} shape on hidden layers was not {saved}.",
            "{n} shapes on hidden layers were not {saved}."
        ),
    ),
    row("excalidraw_write_shape_dropped", counted!("{n} line too long for the file was left out.", "{n} lines too long for the file were left out.")),
    row(
        "excalidraw_write_shape_as_outline",
        counted!(
            // i18n: saved = saved | copied
            "{n} shape was {saved} as its outline, so it edits as lines.",
            "{n} shapes were {saved} as their outlines, so they edit as lines."
        ),
    ),
    row(
        "excalidraw_write_holes_filled",
        counted!(
            // i18n: saved = saved | copied
            "{n} shape with holes or several pieces was {saved} with each piece filled.",
            "{n} shapes with holes or several pieces were {saved} with each piece filled."
        ),
    ),
    row(
        "excalidraw_write_outline_approximated",
        counted!(
            // i18n: saved = saved | copied
            "{n} outline was {saved} with fewer points, and its curves are less smooth.",
            "{n} outlines were {saved} with fewer points, and their curves are less smooth."
        ),
    ),
    row(
        "excalidraw_write_corner_approximated",
        counted!(
            // i18n: saved = saved | copied
            "{n} shape was {saved} with smaller or differently rounded corners.",
            "{n} shapes were {saved} with smaller or differently rounded corners."
        ),
    ),
    row(
        "excalidraw_write_picture_dropped",
        counted!(
            // i18n: saved = saved | copied
            "{n} picture of a kind the file cannot hold, or too large for it, was {saved} as a rectangle.",
            "{n} pictures of a kind the file cannot hold, or too large for it, were {saved} as rectangles."
        ),
    ),
    row(
        "excalidraw_write_picture_crop_dropped",
        counted!(
            // i18n: saved = saved | copied
            "{n} cropped picture was {saved} whole.",
            "{n} cropped pictures were {saved} whole."
        ),
    ),
    row(
        "excalidraw_write_fill_pattern",
        counted!(
            // i18n: saved = saved | copied
            "{n} shape with a fill pattern was {saved} with a solid fill.",
            "{n} shapes with a fill pattern were {saved} with a solid fill."
        ),
    ),
    row(
        "excalidraw_write_hatch_approximated",
        counted!(
            // i18n: saved = saved | copied
            "{n} hatched shape was {saved} with the nearest hatch, and nothing between its marks.",
            "{n} hatched shapes were {saved} with the nearest hatch, and nothing between its marks."
        ),
    ),
    row(
        "excalidraw_write_gradient_dropped",
        counted!(
            // i18n: saved = saved | copied
            "{n} gradient was {saved} as a solid fill of its first color.",
            "{n} gradients were {saved} as a solid fill of their first color."
        ),
    ),
    row(
        "excalidraw_write_line_pattern_approximated",
        counted!(
            // i18n: saved = saved | copied
            "{n} line was {saved} with a plain dashed pattern.",
            "{n} lines were {saved} with a plain dashed pattern."
        ),
    ),
    row(
        "excalidraw_write_line_end_approximated",
        counted!(
            // i18n: saved = saved | copied
            "{n} line end was {saved} as the nearest kind of end.",
            "{n} line ends were {saved} as the nearest kind of end."
        ),
    ),
    row("excalidraw_write_effect_dropped", counted!("{n} shape lost shadows or other effects.", "{n} shapes lost shadows or other effects.")),
    row(
        "excalidraw_write_sketch_weight_dropped",
        counted!(
            // i18n: saved = saved | copied
            "{n} hand-drawn shape was {saved} without its added line weight.",
            "{n} hand-drawn shapes were {saved} without their added line weight."
        ),
    ),
    row(
        "excalidraw_write_sketch_curve_straightened",
        counted!(
            // i18n: saved = saved | copied
            "{n} hand-drawn shape had its curves {saved} as short straight pieces, so its look differs.",
            "{n} hand-drawn shapes had their curves {saved} as short straight pieces, so their looks differ."
        ),
    ),
    row(
        "excalidraw_write_text_moved",
        counted!("The text of {n} connector was placed on the line.", "The text of {n} connectors was placed on the line."),
    ),
    row(
        "excalidraw_write_text_format_dropped",
        counted!(
            "{n} text lost bold, italic, underline, several sizes or colors, indents or other text formats.",
            "{n} texts lost bold, italic, underline, several sizes or colors, indents or other text formats."
        ),
    ),
    row(
        "excalidraw_write_font_substituted",
        counted!(
            // i18n: saved = saved | copied
            "{n} text was {saved} in another font: {names}.",
            "{n} texts were {saved} in another font: {names}."
        ),
    ),
    row(
        "excalidraw_write_field_as_text",
        counted!(
            // i18n: saved = saved | copied
            "{n} field was {saved} as the text it showed.",
            "{n} fields were {saved} as the text they showed."
        ),
    ),
    row(
        "excalidraw_write_glue_dropped",
        counted!(
            // i18n: saved = saved | copied
            "{n} connector end was {saved} unglued, because it was glued to something the file cannot hold.",
            "{n} connector ends were {saved} unglued, because they were glued to something the file cannot hold."
        ),
    ),
    row(
        "excalidraw_write_container_flattened",
        counted!(
            // i18n: saved = saved | copied
            "{n} container or list was {saved} as plain shapes: its members no longer move with it.",
            "{n} containers or lists were {saved} as plain shapes: their members no longer move with them."
        ),
    ),
    row(
        "excalidraw_write_link_dropped",
        counted!(
            // i18n: saved = saved | copied
            "{n} link was not {saved}: a shape keeps only its first web or email link.",
            "{n} links were not {saved}: a shape keeps only its first web or email link."
        ),
    ),
    row(
        "excalidraw_write_lock_dropped",
        counted!("{n} shape lost protections the file has no place for.", "{n} shapes lost protections the file has no place for."),
    ),
];
