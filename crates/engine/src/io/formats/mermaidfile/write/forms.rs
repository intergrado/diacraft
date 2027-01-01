//! The form a node takes: the table of node forms read from the built-in master, and the short name a shape keeps from the reader.

use diacraft_mermaid::{Form, Outline, kept_form};

use super::super::figures::{Figure, figure};

/// The form of a box: a shape a flowchart has no form for.
pub(super) const BOX: Form = Form::Outline(Outline::Process);

/// The built-in master and how a node of it is written.
pub(super) const TABLE: &[(&str, Form)] = &[
    ("process", outline(Outline::Process)),
    ("rectangle", outline(Outline::Process)),
    ("square", outline(Outline::Process)),
    ("rounded_rectangle", outline(Outline::Rounded)),
    ("flowchart-misc.rounded-process", outline(Outline::Rounded)),
    ("terminator", outline(Outline::Terminator)),
    ("audit.terminator", outline(Outline::Terminator)),
    ("predefined_process", outline(Outline::Subroutine)),
    ("database", outline(Outline::LyingCylinder)),
    ("can", outline(Outline::Cylinder)),
    ("flowchart-misc.database", outline(Outline::LyingCylinder)),
    ("circle", outline(Outline::Circle)),
    ("on_page_reference", outline(Outline::Circle)),
    ("flowchart-misc.process-circle", outline(Outline::Circle)),
    ("decision", outline(Outline::Decision)),
    ("diamond", outline(Outline::Decision)),
    ("audit.decision", outline(Outline::Decision)),
    ("preparation", outline(Outline::Hexagon)),
    ("hexagon", outline(Outline::Hexagon)),
    ("data", outline(Outline::LeanRight)),
    ("parallelogram", outline(Outline::LeanRight)),
    ("audit.i-o", outline(Outline::LeanRight)),
    ("trapezoid", outline(Outline::Trapezoid)),
    ("manual_operation", outline(Outline::ManualOperation)),
    ("audit.manual-operation", outline(Outline::ManualOperation)),
    ("document", outline(Outline::Document)),
    ("multiple_documents", outline(Outline::Documents)),
    ("audit.multi-document", outline(Outline::Documents)),
    ("delay", outline(Outline::Delay)),
    ("flowchart-misc.delay", outline(Outline::Delay)),
    ("display", outline(Outline::Display)),
    ("audit.display", outline(Outline::Display)),
    ("internal_storage", outline(Outline::InternalStorage)),
    ("manual_input", outline(Outline::ManualInput)),
    ("audit.manual-input", outline(Outline::ManualInput)),
    ("summing_junction", outline(Outline::CrossedCircle)),
    ("flowchart-misc.summing-junction", outline(Outline::CrossedCircle)),
    ("triangle", outline(Outline::Triangle)),
    ("flowchart-misc.extract", outline(Outline::Triangle)),
    ("flowchart-misc.merge", outline(Outline::FlippedTriangle)),
    ("flowchart-misc.tagged-process", Form::Named("tag-rect")),
    ("audit.tagged-process", Form::Named("tag-rect")),
    ("flowchart-misc.lined-shaded-process", Form::Named("lin-rect")),
    ("audit.lined-shaded-process", Form::Named("lin-rect")),
    ("flowchart-misc.divided-process-2", Form::Named("div-rect")),
    ("audit.divided-process", Form::Named("div-rect")),
    ("flowchart-misc.tagged-document", Form::Named("tag-doc")),
    ("audit.tagged-document", Form::Named("tag-doc")),
    ("flowchart-misc.lined-document", Form::Named("lin-doc")),
    ("audit.lined-document", Form::Named("lin-doc")),
    ("flowchart-misc.collate", Form::Named("hourglass")),
    ("external_data", Form::Named("bow-rect")),
];

/// The form of the built-in master `id`, when the table has it.
pub(super) fn of_master(id: &str) -> Option<Form> {
    TABLE.iter().find(|(master, _)| *master == id).map(|(_, form)| *form)
}

/// The form for the short name `kept` of a shape whose built-in master is `builtin` (`None` for a shape of no master): used only when the shape still is as the reader drew a node of
/// that name, so a shape changed to another master is written by its master.
pub(super) fn of_kept(kept: &str, builtin: Option<&str>, has_master: bool) -> Option<Form> {
    let (form, stands_for) = kept_form(kept)?;
    let still = match figure(stands_for) {
        Figure::Master(master, _) => builtin == Some(master),
        Figure::Own => !has_master,
    };
    still.then_some(form)
}

const fn outline(outline: Outline) -> Form {
    Form::Outline(outline)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/write/forms/tests.rs"]
mod tests;
