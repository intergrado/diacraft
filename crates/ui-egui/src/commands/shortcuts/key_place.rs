//! Where a key of the window works: on the drawing, in a shape's open text too, or in the text alone.

/// Where a key of the window works.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyPlace {
    /// On the drawing, and not while a shape's text box is open.
    Drawing,
    /// On the drawing, and while a shape's text is edited, where it formats the characters selected.
    DrawingAndText,
    /// Only while a shape's text is edited: elsewhere the press is another command's.
    Text,
}

impl KeyPlace {
    /// Whether a key of this place runs now: `editing` is whether a shape's text box is open, and `ends_the_edit` whether the command ends it and then runs.
    pub(super) fn allows(self, editing: bool, ends_the_edit: bool) -> bool {
        match self {
            KeyPlace::Drawing => !editing || ends_the_edit,
            KeyPlace::DrawingAndText => true,
            KeyPlace::Text => editing,
        }
    }
}
