//! Why an importer does not take a file, for a window that shows the importer's own words.

/// Why an importer of a text or a model (Mermaid, DOT, GraphML, BPMN and XPDL) does not take a file. Its words say what a person can mend, so a window shows them as they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportRefusal {
    /// The file is whole, and DiaCraft does not take it: another kind of file, one the importer has no reader for, or one past its limits.
    Refused,
    /// The file is broken: its text or its XML cannot be read.
    Damaged,
}

impl ImportRefusal {
    /// A fixed word, as a program is told it: `refused` or `damaged`.
    pub fn word(self) -> &'static str {
        match self {
            ImportRefusal::Refused => "refused",
            ImportRefusal::Damaged => "damaged",
        }
    }
}
