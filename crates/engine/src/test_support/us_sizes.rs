//! The test hook of the table of US sizes as shipped: no rows are installed on a thread.

use crate::stencil::model::us_sizes::UsSize;

/// What the rows a test installed on the calling thread say of the master `id`; `None` where none are: always, in the program.
pub(crate) fn installed(_: &str) -> Option<Option<&'static UsSize>> {
    None
}
