//! The ways to a drawing by name, behind the `test-support` feature, so that a test of all of them cannot miss a new one.

use super::Then;
use crate::app::DiacraftApp;

/// Writes the names once for both: a variant of [`Then`] with no line here does not compile, and one with a line is in the list.
macro_rules! ways {
    ($($way:pat => $name:literal),* $(,)?) => {
        fn name_of(then: &Then) -> Option<&'static str> {
            match then {
                $($way => Some($name),)*
                Then::CloseDrawing(_) | Then::CloseMaster(..) | Then::CloseStencil(_) | Then::EndEditing(_) | Then::Close => None,
            }
        }

        const WAYS: &[&str] = &[$($name),*];
    };
}

ways! {
    Then::New => "New",
    Then::Template(..) => "Template",
    Then::Sample(_) => "Sample",
    Then::FinishWizard(_) => "FinishWizard",
    Then::Open(_) => "Open",
    Then::OpenRecent(_) => "OpenRecent",
    Then::OpenCopy(_) => "OpenCopy",
}

impl DiacraftApp {
    /// The name of every way to a drawing: each `Then` but the closes. For tests.
    pub fn ways_to_a_drawing() -> &'static [&'static str] {
        let _every_way_has_a_name: fn(&Then) -> Option<&'static str> = name_of;
        WAYS
    }
}
