//! Bounded scene import notes in the shared report and card.
use diacraft_scenejson::Report;
use diacraft_sort::SharedSort as _;

use crate::import::{CASES_KEPT, Imported, MAX_NOTES, Note, SentenceParts, of_count};
use crate::{counted, said};

/// The class of the note that the scene came out of a picture. It is said before every other note.
const FROM_PICTURE: &str = "scenejson_from_picture";

/// The classes in the order their notes are said, most important first, as draw.io's `SAYS` is its order: what was left out, then what was drawn without something, then what was
/// approximated. The names are the class without the reader's `scenejson_` prefix. A class this table does not name is said after every class of it, in the report's order.
const ORDER: &[&str] = &[
    "element_dropped",
    "empty_element_dropped",
    "elements_missing",
    "image_unavailable",
    "stroke_dropped",
    "link_dropped",
    "binding_unresolved",
    "frame_membership_unresolved",
    "label_detached",
    "label_owner_conflict",
    "label_inconsistent",
    "key_repeated",
    "id_repaired",
    "size_repaired",
    "path_repaired",
    "geometry_defaulted",
    "degenerate_shape",
    "group_flattened",
    "label_position_clamped",
    "image_mime_mismatch",
    "style_defaulted",
    "text_sanitized",
    "font_substituted",
    "text_wrap_approximated",
    "sketch_approximated",
    "fill_approximated",
    "frame_clipping_approximated",
    "frame_coupling_approximated",
    "page_background_approximated",
    "image_opacity_approximated",
    "image_crop_approximated",
    "image_corners_approximated",
    "freehand_approximated",
    "pressure_approximated",
    "label_approximated",
    "binding_approximated",
    "curve_approximated",
    "corner_approximated",
    "arrow_approximated",
    "element_approximated",
    "sticky_approximated",
];

/// Where a class stands in the order of the notes: its place in the table, and after every class of it a class the table does not have.
fn rank(class: &str) -> usize {
    let class = class.strip_prefix("scenejson_").unwrap_or(class);
    ORDER.iter().position(|name| *name == class).unwrap_or(ORDER.len())
}

pub(super) fn from_report(name: &str, r: &Report) -> Imported {
    let mut notes: Vec<Note> = r
        .notes
        .iter()
        .map(|(class, n)| Note {
            class: class.clone(),
            count: n.count,
            cases: n.cases.iter().take(CASES_KEPT).cloned().collect(),
            libraries: Vec::new(),
        })
        .collect();
    // The order of the notes, before the most the field holds is kept, so that a class that matters is never cut in favour of one that does not.
    notes.shared_sort_by(|a, b| rank(&a.class).cmp(&rank(&b.class)));
    notes.truncate(MAX_NOTES);
    Imported { name: crate::shown(name, 64), notes, routed: 0, left_unrouted: 0 }
}

/// Adds to `imported`, as its first note, that the scene came out of a picture.
pub(super) fn say_from_picture(imported: &mut Imported) {
    imported.notes.insert(0, Note { class: FROM_PICTURE.to_owned(), count: 1, cases: Vec::new(), libraries: Vec::new() });
    imported.notes.truncate(MAX_NOTES);
}

/// The card's first sentence for a scene that came out of a picture, which no save replaces. `None` for any other open.
pub(crate) fn opened_picture(imported: &Imported) -> Option<String> {
    let from_picture = imported.notes.iter().any(|note| note.class == FROM_PICTURE);
    (from_picture && !imported.name.is_empty()).then(|| crate::import::opened_for_good(&imported.name))
}

/// The two forms of a class's sentence, with `{n}` the count and no full stop.
#[expect(clippy::too_many_lines, reason = "message table: one arm per message")]
fn pair(class: &str) -> Option<(&'static str, &'static str)> {
    // What follows a count of one, and what follows any other count.
    Some(match class.strip_prefix("scenejson_")? {
        // A sketch is the shape's own cells, so only a path past a sketch's cap of points is drawn clean; of the hatches only the zigzag is near.
        "sketch_approximated" => {
            counted!(
                "{n} line with too many points for the hand-drawn look drawn clean",
                "{n} lines with too many points for the hand-drawn look drawn clean"
            )
        }
        "fill_approximated" => counted!("{n} zigzag fill drawn as straight hatching", "{n} zigzag fills drawn as straight hatching"),
        "style_defaulted" => {
            counted!("{n} invalid appearance value replaced with the default", "{n} invalid appearance values replaced with defaults")
        }
        "font_substituted" => counted!("{n} text element using a fallback font", "{n} text elements using a fallback font"),
        "text_wrap_approximated" => counted!("{n} text element keeping the saved line breaks", "{n} text elements keeping the saved line breaks"),
        // Counted for a text element, a frame's name and the text of an embed.
        "text_sanitized" => counted!("{n} text with invalid control characters replaced", "{n} texts with invalid control characters replaced"),
        "link_dropped" => counted!("{n} link with an unsupported address left out", "{n} links with unsupported addresses left out"),
        // Counted for a text and a picture as for a closed shape.
        "degenerate_shape" => {
            counted!("{n} element without a width or a height given a small one", "{n} elements without a width or a height given a small one")
        }
        "group_flattened" => counted!(
            "{n} group with conflicting or interleaved membership left ungrouped to preserve drawing order",
            "{n} groups with conflicting or interleaved membership left ungrouped to preserve drawing order"
        ),
        "frame_clipping_approximated" => counted!(
            "{n} frame kept as an editable named boundary; contents outside it remain visible",
            "{n} frames kept as editable named boundaries; contents outside them remain visible"
        ),
        // Counted once for a frame, however many members it has.
        "frame_coupling_approximated" => counted!(
            "{n} frame's memberships left separate to preserve existing groups and drawing order",
            "{n} frames' memberships left separate to preserve existing groups and drawing order"
        ),
        "frame_membership_unresolved" => {
            counted!(
                "{n} element kept without a frame because the named frame is missing",
                "{n} elements kept without a frame because the named frame is missing"
            )
        }
        "page_background_approximated" => counted!(
            "{n} transparent page background using the normal paper and export settings",
            "{n} transparent page backgrounds using the normal paper and export settings"
        ),
        "image_opacity_approximated" => counted!(
            "{n} picture keeping embedded alpha; separate picture opacity is not applied",
            "{n} pictures keeping embedded alpha; separate picture opacity is not applied"
        ),
        "image_unavailable" => counted!(
            "{n} image shown as an editable placeholder because embedded pixels are missing or unsupported",
            "{n} images shown as editable placeholders because embedded pixels are missing or unsupported"
        ),
        "image_mime_mismatch" => counted!(
            "{n} embedded image identified by its actual bytes instead of its MIME label",
            "{n} embedded images identified by their actual bytes instead of their MIME label"
        ),
        "image_crop_approximated" => {
            counted!("{n} cropped image shown whole inside its saved frame", "{n} cropped images shown whole inside their saved frame")
        }
        "image_corners_approximated" => {
            counted!("{n} picture with rounded corners drawn with square ones", "{n} pictures with rounded corners drawn with square ones")
        }
        "freehand_approximated" => {
            counted!("{n} freehand stroke drawn as an editable clean path", "{n} freehand strokes drawn as editable clean paths")
        }
        "pressure_approximated" => {
            counted!("{n} pressure-sensitive stroke drawn at a fixed width", "{n} pressure-sensitive strokes drawn at a fixed width")
        }
        "label_approximated" => counted!(
            "{n} editable label following its owner with native geometry; text layout may differ",
            "{n} editable labels following their owners with native geometry; text layout may differ"
        ),
        // Also counted for a sticky note's label and for one whose named shape is missing.
        "label_detached" => counted!(
            "{n} label kept as free text because it has no shape that can hold it",
            "{n} labels kept as free text because they have no shape that can hold them"
        ),
        "label_inconsistent" => counted!(
            "{n} stale reverse label reference ignored in favor of the text owner",
            "{n} stale reverse label references ignored in favor of the text owner"
        ),
        "binding_approximated" => counted!(
            "{n} endpoint attached with a native connection point; binding movement may differ",
            "{n} endpoints attached with native connection points; binding movement may differ"
        ),
        "binding_unresolved" => {
            counted!(
                "{n} endpoint left free because its target could not be attached",
                "{n} endpoints left free because their targets could not be attached"
            )
        }
        "curve_approximated" => counted!(
            "{n} curved route drawn through its saved points as straight segments",
            "{n} curved routes drawn through their saved points as straight segments"
        ),
        // Counted once for a shape, which has several corners.
        "corner_approximated" => counted!("{n} shape's rounded corners drawn as circular arcs", "{n} shapes' rounded corners drawn as circular arcs"),
        "arrow_approximated" => counted!("{n} line end drawn with a native substitute", "{n} line ends drawn with a native substitute"),
        "element_approximated" => {
            counted!("{n} embedded element shown as a labeled rectangle", "{n} embedded elements shown as labeled rectangles")
        }
        "sticky_approximated" => counted!(
            "{n} sticky note drawn as a filled rectangle; its label stays free text",
            "{n} sticky notes drawn as filled rectangles; their labels stay free text"
        ),
        "element_dropped" => counted!("{n} element of an unknown type left out", "{n} elements of an unknown type left out"),
        "empty_element_dropped" => counted!(
            "{n} empty element left out: a text with no words or a shape with no size",
            "{n} empty elements left out: texts with no words and shapes with no size"
        ),
        "key_repeated" => {
            counted!("{n} element says one thing twice; the last one was used", "{n} elements say one thing twice; the last one was used")
        }
        "elements_missing" => {
            counted!("{n} scene with no elements opened as an empty drawing", "{n} scenes with no elements opened as an empty drawing")
        }
        "id_repaired" => {
            counted!(
                "{n} element given a new id because its own was missing or repeated",
                "{n} elements given a new id because theirs was missing or repeated"
            )
        }
        "geometry_defaulted" => {
            counted!("{n} element with a missing position or size set to 0", "{n} elements with a missing position or size set to 0")
        }
        "size_repaired" => counted!("{n} element with a negative size turned positive", "{n} elements with a negative size turned positive"),
        "path_repaired" => counted!(
            "{n} path mended: unusable points or attach places left out, or two default points given",
            "{n} paths mended: unusable points or attach places left out, or two default points given"
        ),
        "stroke_dropped" => counted!("{n} freehand stroke with no points left out", "{n} freehand strokes with no points left out"),
        "label_position_clamped" => counted!("{n} label position held within 0 to 1", "{n} label positions held within 0 to 1"),
        // Counted only when one of the two gets the label: the one it names, else the first that can hold it.
        "label_owner_conflict" => counted!(
            "{n} label listed by two shapes kept with the shape it names, or with the first that can hold it if it names none",
            "{n} labels listed by two shapes kept with the shapes they name, or with the first that can hold them if they name none"
        ),
        _ => return None,
    })
}

/// What `n` says, apart; `None` for a class that is no scene's.
pub(crate) fn parts(n: &Note) -> Option<SentenceParts> {
    if n.class == FROM_PICTURE {
        return Some(SentenceParts::whole_of(said!("The shapes come from the scene inside the picture.").to_owned()));
    }
    pair(&n.class).map(|pair| SentenceParts::whole_of(of_count(pair, n.count)))
}
