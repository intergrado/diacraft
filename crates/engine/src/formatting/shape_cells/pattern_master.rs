//! A master that a format names as a fill pattern, a line pattern or a line end.

use diacraft_doc::Document;

use crate::draw::Problem;
use crate::line_styles;

/// A master that a format names as a fill pattern, a line pattern or a line end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternMaster {
    /// A built-in master, by its id: it is copied into the drawing unless the drawing holds it.
    BuiltIn(String),
    /// A master of the drawing, by its `ID`.
    Held(u32),
    /// A master of an open stencil file, which the command brings into the drawing before it formats.
    Coming,
}

impl PatternMaster {
    /// The `USE` formula that names it in `doc`, where a built-in one is copied in first.
    pub(super) fn formula(&self, doc: &mut Document) -> Result<String, Problem> {
        let id = match self {
            PatternMaster::BuiltIn(key) => {
                let spec =
                    crate::stencil::find_master(key).ok_or_else(|| Problem::bad(format!("no built-in master `{}`", crate::error::shown(key))))?;
                crate::stencil::ensure_master(doc, spec).map_err(|e| {
                    let problem = Problem::from(e);
                    Problem { message: format!("the pattern's master: {}", problem.message), ..problem }
                })?
            }
            PatternMaster::Held(id) => *id,
            PatternMaster::Coming => return Err(Problem::failed("the pattern's master is not in the drawing")),
        };
        line_styles::build::use_formula(doc, id).ok_or_else(|| Problem::failed("the pattern's master has no name to use"))
    }
}
