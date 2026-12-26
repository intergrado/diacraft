//! The groups whose own words ask the page's theme for their colour and their face.
//!
//! Such a group draws nothing and follows no style for its words (`docs/commands/themes.md`), so a name that stands on the group itself would be plain black in the drawing's own
//! face beside members that follow the theme. A master listed here holds what it takes to ask for itself.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, RowKey, Shape, Value};

/// The masters of the BPMN and the UML stencils that are groups with a name of their own, and three of the software stencils (the views and the Start state), **in the order of the ids**: the name of a classifier, a node, an
/// artifact, a component or a view, the guard or the operator of a sequence fragment, the words of a BPMN Text Annotation, and what a command writes on a BPMN activity, event, gateway or Data Object
/// (a person's typing goes to its `Label` member, which follows the theme). A group whose name is a member's alone (a Data Type, a Combined Fragment) is not one of them.
const NAMED: [&str; 28] = [
    "bpmn.call-activity",
    "bpmn.data-object",
    "bpmn.end-event",
    "bpmn.gateway",
    "bpmn.intermediate-event",
    "bpmn.start-event",
    "bpmn.sub-process",
    "bpmn.task",
    "bpmn.text-annotation",
    "data-flow.start-state",
    "entity-relationship.view",
    "object-relational.view",
    "uml-class.class",
    "uml-class.enumeration",
    "uml-class.interface",
    "uml-component.component",
    "uml-deployment.artifact",
    "uml-deployment.artifact-instance",
    "uml-deployment.component",
    "uml-deployment.component-instance",
    "uml-deployment.deployment-spec",
    "uml-deployment.deployment-spec-instance",
    "uml-deployment.node",
    "uml-deployment.node-instance",
    "uml-sequence.alternative-fragment",
    "uml-sequence.loop-fragment",
    "uml-sequence.optional-fragment",
    "uml-sequence.other-fragment",
];

/// Has the words of the master `id` ask the theme, where it is one of [`NAMED`]: the group holds the numbers of the `Theme` style that say which theme and which of its entries it reads (the page's
/// scheme, and the style's own entries), and `THEMEVAL()` for the colour and the face of its first run and for its fill's transparency, each answered by the cell's own property. It is
/// answered on the group as on its members, in every format: an `.odg` says nothing of a group that follows no style. A group draws nothing, so what it asks of the theme shows on its words alone.
///
/// The build calls it after it has forgotten the values it works out again: it has no theme to work these out from. So the colour holds black, which is what the name shows with no theme. The face
/// and the transparency hold the theme's marker, as a style's themed cells do: with no theme the face reads the root style's, as that of a row with no `Font` does. The Asian and the complex face stay
/// the styles': no theme answers them.
pub(super) fn ask_the_theme(id: &str, shape: &mut Shape) {
    if NAMED.binary_search(&id).is_err() {
        return;
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    let numbers = crate::theme::selection_numbers().map(|(name, value)| (CellAddr::direct(name), Cell::constant(Value::from_text(value))));
    let of_the_words = |name: &str| CellAddr::in_row("Character", None, RowKey::Ix(0), name);
    let asked = |held: &str| Cell::with_formula("THEMEVAL()", Some(Value::from_text(held)));
    let answers =
        [(of_the_words("Color"), asked("#000000")), (of_the_words("Font"), asked("Themed")), (CellAddr::direct("FillForegndTrans"), asked("Themed"))];
    for (addr, cell) in numbers.chain(answers) {
        let written = sheet.set_cell(&addr, cell);
        debug_assert!(written.is_ok(), "{written:?}");
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/stencil/master_parts/theme_words/tests.rs"]
mod tests;
