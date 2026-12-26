//! What a drawing whose own file is a BPMN model keeps beside the path. No byte of the file is kept.

/// What a drawing whose own file is a BPMN model keeps beside the path. Every save writes the file whole from the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BpmnState {
    /// Whether the simulation is written, as the Save As chose it.
    pub simulation: bool,
    /// Whether the last save left out something a person drew: the drawing then stays unsaved, so that closing it asks.
    pub lacks_drawn: bool,
}
