//! A recovery copy that was read, on its way into a session.

use diacraft_native::Kind;

/// A pending recovered model retains a memory charge until the UI installs or discards it.
pub struct Recovered {
    pub(crate) read: crate::nativefile::Read,
    /// What the window calls the document, where the store says it.
    pub(crate) title: Option<String>,
    pub(crate) _memory: crate::memory::Hold,
}

impl Recovered {
    /// Whether the copy is of a stencil, which `Session::accept_recovered_stencil` takes. Any other is a drawing's (`Session::accept_recovery`).
    pub fn is_stencil(&self) -> bool {
        self.read.opened.kind == Kind::Stencil
    }

    /// The same copy, whose stencil is listed as `title`: the name the window gave it, which the document of a stencil with no file does not hold.
    #[must_use]
    pub fn titled(self, title: &str) -> Recovered {
        Recovered { title: Some(title.to_owned()), ..self }
    }
}
