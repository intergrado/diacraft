//! The name of a table, with its schema and its database.

/// A name as the script writes it, without its quotes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Name {
    pub(crate) text: String,
    pub(crate) quoted: bool,
    /// Whether it is longer than is kept.
    pub(crate) cut: bool,
}

/// The name of a table, with its schema and its database when the script gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Path {
    pub(crate) database: Option<Name>,
    pub(crate) schema: Option<Name>,
    pub(crate) name: Name,
}

impl Path {
    /// The schema's name.
    pub(crate) fn schema(&self) -> Option<&str> {
        self.schema.as_ref().map(|schema| schema.text.as_str())
    }

    /// The whole of it, its parts apart at periods.
    pub(crate) fn written(&self) -> String {
        let parts: Vec<&str> = [&self.database, &self.schema].into_iter().flatten().chain([&self.name]).map(|name| name.text.as_str()).collect();
        parts.join(".")
    }

    /// The bytes of its parts.
    pub(crate) fn len(&self) -> usize {
        [&self.database, &self.schema].into_iter().flatten().chain([&self.name]).fold(0, |sum, name| sum.saturating_add(name.text.len()))
    }
}
