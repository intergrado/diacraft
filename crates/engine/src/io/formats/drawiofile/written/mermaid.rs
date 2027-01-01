//! The sentences of a write of a Mermaid flowchart.

use super::row;
use crate::{counted, said, uncounted};

/// Every class, in order, each with its one and its many sentence: `{n}` is the count.
pub(super) const MERMAID_CLASSES: &[(&str, &str, &str)] = &[
    row(
        "mermaid_write_shape_as_box",
        counted!(
            "{n} shape was written as a box, because a Mermaid flowchart has no such shape.",
            "{n} shapes were written as boxes, because a Mermaid flowchart has no such shapes."
        ),
    ),
    row("mermaid_write_picture_left_out", counted!("{n} picture was left out.", "{n} pictures were left out.")),
    row(
        "mermaid_write_text_left_out",
        counted!("{n} text that belongs to no shape was left out.", "{n} texts that belong to no shape were left out."),
    ),
    row(
        "mermaid_write_shape_left_out",
        counted!("{n} shape with no text and no connector was left out.", "{n} shapes with no text and no connector were left out."),
    ),
    row(
        "mermaid_write_connector_left_out",
        counted!("{n} line that does not join two shapes was left out.", "{n} lines that do not join two shapes were left out."),
    ),
    row("mermaid_write_hidden_left_out", counted!("{n} shape on a hidden layer was left out.", "{n} shapes on hidden layers were left out.")),
    row(
        "mermaid_write_phase_left_out",
        counted!("{n} phase was left out. Its steps are in their lanes.", "{n} phases were left out. Their steps are in their lanes."),
    ),
    row(
        "mermaid_write_link_text_dropped",
        counted!("The text of {n} hidden connector was left out.", "The texts of {n} hidden connectors were left out."),
    ),
    row(
        "mermaid_write_line_end_dropped",
        counted!(
            "{n} connector lost the mark at its start, because a link has the same mark at both ends.",
            "{n} connectors lost the mark at their start, because a link has the same mark at both ends."
        ),
    ),
    row("mermaid_write_text_format_dropped", counted!("{n} text lost the format of single words.", "{n} texts lost the format of single words.")),
    row("mermaid_write_label_cut", counted!("{n} text was cut at 8,192 characters.", "{n} texts were cut at 8,192 characters.")),
    row(
        "mermaid_write_fill_approximated",
        counted!("{n} gradient or pattern was written as one color.", "{n} gradients or patterns were written as one color."),
    ),
    row("mermaid_write_theme_left_out", uncounted!(said!("The colors of the theme were left out."))),
    row("mermaid_write_past_usual_limits", uncounted!(said!("The text is longer than many pages that show Mermaid allow."))),
];
