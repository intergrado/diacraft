//! Bounded scene import notes in the shared report and card.
use crate::import::{CASES_KEPT, Imported, MAX_NOTES, Note};
use diacraft_scenejson::Report;
pub(super) fn from_report(name: &str, r: &Report) -> Imported {
    Imported {
        name: crate::shown(name, 64),
        notes: r
            .notes
            .iter()
            .take(MAX_NOTES)
            .map(|(class, n)| Note { class: class.clone(), count: n.count, cases: n.cases.iter().take(CASES_KEPT).cloned().collect() })
            .collect(),
        routed: 0,
        left_unrouted: 0,
    }
}
pub(crate) fn sentence(n: &Note) -> Option<String> {
    let what = match n.class.strip_prefix("scenejson_")? {
        "sketch_approximated" => "sketch appearances drawn with clean geometry",
        "fill_approximated" => "patterned fills drawn with a solid background colour",
        "style_defaulted" => "invalid appearance values replaced with defaults",
        "font_substituted" => "text elements using a fallback font",
        "text_wrap_approximated" => "text elements keeping the saved line breaks",
        "text_sanitized" => "text elements with invalid control characters replaced",
        "lock_approximated" => "locked elements protected from edits while remaining selectable",
        "link_dropped" => "links with unsupported addresses left out",
        "degenerate_shape" => "zero-sized closed shapes given a minimum size",
        "group_flattened" => "groups with conflicting or interleaved membership left ungrouped to preserve drawing order",
        "frame_clipping_approximated" => "frames kept as editable named boundaries; contents outside them remain visible",
        "frame_coupling_approximated" => "frame memberships left separate to preserve existing groups and drawing order",
        "frame_membership_unresolved" => "elements kept without a frame because the named frame is missing",
        "page_background_approximated" => "transparent page backgrounds using the normal paper and export settings",
        "image_opacity_approximated" => "pictures keeping embedded alpha; separate picture opacity is not applied",
        "image_unavailable" => "images shown as editable placeholders because embedded pixels are missing or unsupported",
        "image_mime_mismatch" => "embedded images identified by their actual bytes instead of their MIME label",
        "image_crop_approximated" => "cropped images shown whole inside their saved frame",
        "freehand_approximated" => "freehand strokes drawn as editable clean paths",
        "pressure_approximated" => "pressure-sensitive strokes drawn at a fixed width",
        "label_approximated" => "editable labels following their owners with native geometry; text layout may differ",
        "label_detached" => "labels kept as free text because their owners have no usable geometry",
        "label_inconsistent" => "stale reverse label references ignored in favour of the text owner",
        "binding_approximated" => "endpoints attached with native connection points; binding movement may differ",
        "binding_unresolved" => "endpoints left free because their targets could not be attached",
        "curve_approximated" => "curved routes drawn through their saved points as straight segments",
        "arrow_approximated" => "line ends drawn with a native substitute",
        "element_approximated" => "unsupported elements shown as labelled rectangles",
        _ => return None,
    };
    Some(format!("{} {what}.", n.count))
}
