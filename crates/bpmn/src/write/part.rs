//! Which of the elements that the writer makes for a key an element is.

use super::model::{DataFlow, Key, Role};

/// Which of the elements that the writer makes for a key an element is. The comment of each is what stands after the id of the key in its own, when it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Part {
    /// The element of the key itself.
    Itself,
    /// Its shape or its edge in the diagram: `_di`.
    Drawn,
    /// The label of that. It has no id.
    Label,
    /// The plane of a diagram: `_plane`.
    Plane,
    /// A lane set of a process or a sub-process, by its place among them: `_lanes`.
    Lanes(usize),
    /// How many a pool stands for. It has no id.
    Multiplicity,
    /// How an activity repeats. It has no id.
    Loop,
    /// The condition of a sequence flow. It has no id.
    Condition,
    /// A definition of an event, by its place among them: `_definition`, `_definition_2`.
    Definition(usize),
    /// The data object behind a reference: `_object`.
    Object,
    /// The data store behind a reference: `_store`.
    Store,
    /// The state of a data element: `_state`.
    State,
    /// What goes into a process or an activity and comes out of it: `_io`.
    Io,
    /// The set of what goes in: `_inputs`.
    Inputs,
    /// The set of what comes out: `_outputs`.
    Outputs,
    /// The data input or output that a data association ends on: `_port`.
    Port,
    /// The data association out of the source of a flow that data is joined to: `_output`.
    HalfOutput,
    /// The one into its target: `_input`.
    HalfInput,
    /// What the first of the two ends on: `_output_port`.
    HalfOutputPort,
    /// What the second ends on: `_input_port`.
    HalfInputPort,
    /// The global task that a call activity calls: `_called`.
    Called,
    /// Who does the work of an activity: `_responsible_1`.
    Role(Role),
    /// The category of the file, of [`Key::Definitions`].
    Category,
    /// A value of the category by its place among them, of [`Key::Definitions`].
    Value(usize),
    /// A root element that details name, by its place in [`File::roots`](super::model::File::roots), of [`Key::Definitions`]. Its ids are the kept ones.
    Root(usize),
}

/// An element of the file: the key it is made for, and which of the elements of that key it is.
pub(super) type Place = (Key, Part);

/// The element of a data association and of what it ends on. `is_input` says that it brings data in.
pub(super) fn association(flow: &DataFlow, is_input: bool) -> (Place, Place) {
    let key = flow.common.key;
    let (own, port) = match (flow.is_half, is_input) {
        (false, _) => (Part::Itself, Part::Port),
        (true, true) => (Part::HalfInput, Part::HalfInputPort),
        (true, false) => (Part::HalfOutput, Part::HalfOutputPort),
    };
    ((key, own), (key, port))
}

/// Whether the element is one that every file gives an id.
pub(super) fn has_id(part: Part) -> bool {
    !matches!(part, Part::Label | Part::Multiplicity | Part::Loop | Part::Condition | Part::Root(_))
}
