//! What an import leaves out or reads another way, counted by class.

use std::collections::BTreeMap;

/// The most cases a class keeps.
pub const MAX_CASES: usize = 5;

/// The most characters of a case.
const CASE_CHARS: usize = 60;

/// Parts of the root the drawing does not take.
pub const PART_LEFT_OUT: &str = "vdx_part_left_out";
/// Rows of sections the drawing does not take, and geometry past the most one shape has.
pub const SECTION_LEFT_OUT: &str = "vdx_section_left_out";
/// Cells the ShapeSheet index does not list in their section.
pub const CELL_LEFT_OUT: &str = "vdx_cell_left_out";
/// Elements of another program, or of no known place.
pub const ELEMENT_UNKNOWN: &str = "vdx_element_unknown";
/// Pictures and objects that are not drawn.
pub const PICTURE_LEFT_OUT: &str = "vdx_picture_left_out";
/// A macro project.
pub const MACROS_LEFT_OUT: &str = "vdx_macros_left_out";
/// Base64 that does not decode.
pub const BINARY_INVALID: &str = "vdx_binary_invalid";
/// Font numbers that name no font.
pub const FONT_UNKNOWN: &str = "vdx_font_unknown";
/// Style links reset to style 0.
pub const STYLE_LINK_INVALID: &str = "vdx_style_link_invalid";
/// `Master` or `MasterShape` numbers that name nothing.
pub const MASTER_MISSING: &str = "vdx_master_missing";
/// Instances that list fewer members than their master holds.
pub const INSTANCE_SPARSE: &str = "vdx_instance_sparse";
/// Text markers that name no row.
pub const TEXT_MARKER_INVALID: &str = "vdx_text_marker_invalid";
/// Connections that name no shape.
pub const CONNECT_INVALID: &str = "vdx_connect_invalid";
/// Ends a connection glues and no formula does.
pub const GLUE_UNSET: &str = "vdx_glue_unset";
/// Ends a list of connections names that no formula glues and that stay as the file has them.
pub const GLUE_LOOSE: &str = "vdx_glue_loose";
/// Values that are not of their kind.
pub const VALUE_INVALID: &str = "vdx_value_invalid";
/// Texts cut at the limit.
pub const TEXT_CUT: &str = "vdx_text_cut";
/// Parts, pages, masters and styles that repeat an earlier one.
pub const PARTS_REPEATED: &str = "vdx_parts_repeated";
/// Rows whose key repeats an earlier row's.
pub const ROW_REPEATED: &str = "vdx_row_repeated";

/// Every class, in the order the summary tells them.
pub const CLASSES: [&str; 19] = [
    PICTURE_LEFT_OUT,
    MACROS_LEFT_OUT,
    PART_LEFT_OUT,
    SECTION_LEFT_OUT,
    CELL_LEFT_OUT,
    ELEMENT_UNKNOWN,
    PARTS_REPEATED,
    ROW_REPEATED,
    MASTER_MISSING,
    INSTANCE_SPARSE,
    CONNECT_INVALID,
    GLUE_UNSET,
    GLUE_LOOSE,
    STYLE_LINK_INVALID,
    FONT_UNKNOWN,
    TEXT_MARKER_INVALID,
    TEXT_CUT,
    BINARY_INVALID,
    VALUE_INVALID,
];

/// One class that applied: how often, and the first different cases.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Noted {
    pub count: u64,
    pub cases: Vec<String>,
}

/// What an import counted. A case is text of the file, cut short and not escaped: whoever shows one escapes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub notes: BTreeMap<&'static str, Noted>,
}

impl Report {
    /// Counts one more of `class`, and keeps `case` when it is a new one and there is room.
    pub(crate) fn note(&mut self, class: &'static str, case: &str) {
        let noted = self.notes.entry(class).or_default();
        noted.count = noted.count.saturating_add(1);
        if case.is_empty() || noted.cases.len() >= MAX_CASES {
            return;
        }
        let case = match case.char_indices().nth(CASE_CHARS) {
            Some((end, _)) => case.get(..end).unwrap_or(case),
            None => case,
        };
        if !noted.cases.iter().any(|kept| kept == case) {
            noted.cases.push(case.to_owned());
        }
    }

    /// Counts a value that is not of its kind, as `name=value`.
    pub(crate) fn bad_value(&mut self, name: &str, value: &str) {
        // The case is cut anyway: a value of a mebibyte is not copied for it.
        let value: String = value.chars().take(CASE_CHARS).collect();
        self.note(VALUE_INVALID, &format!("{name}={value}"));
    }

    /// How often `class` applied.
    pub fn count(&self, class: &str) -> u64 {
        self.notes.get(class).map_or(0, |noted| noted.count)
    }

    /// The cases kept of `class`.
    pub fn cases(&self, class: &str) -> &[String] {
        self.notes.get(class).map_or(&[], |noted| &noted.cases)
    }
}
