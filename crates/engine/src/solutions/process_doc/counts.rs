//! What a process report tells, counted for the answer of the command that writes it.

/// What a process report tells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    /// The pages told, in the order of the report.
    pub pages: Vec<PageCount>,
    /// The elements told on all of them.
    pub elements: usize,
    /// The resources told.
    pub resources: usize,
    /// The links of documentations whose words stay without a link, for their address is none that a click follows.
    pub links_dropped: u32,
    /// The documentations shown as they were typed, for they are past a limit of the reader of Markdown.
    pub documentation_plain: u32,
}

/// A page told.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageCount {
    /// The page's `ID`.
    pub id: u32,
    /// Its name.
    pub name: String,
    /// The elements told on it.
    pub elements: usize,
}
