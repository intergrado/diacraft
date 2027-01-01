//! The part of a drawing that a picture is of: what `scope` and `shapes` say.

use serde_json::Value;

use crate::Result;
use crate::cmd::optional_text;
use crate::cmd::params::required_ids;
use crate::error::bad;

/// The part of a drawing that a picture is of.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Scope {
    /// The page, on its paper.
    Page,
    /// The box round every shape of the page, those of its background pages counted.
    Content,
    /// The shapes chosen, alone.
    Selection(Vec<u32>),
}

impl Scope {
    /// What `p` asks: the page when `scope` is left out.
    pub(super) fn of(p: &Value, cmd: &str) -> Result<Scope> {
        let named = p.get("shapes").is_some_and(|v| !v.is_null());
        let scope = match optional_text(p, "scope", cmd)? {
            None | Some("page") => Scope::Page,
            Some("content") => Scope::Content,
            Some("selection") if named => return Ok(Scope::Selection(required_ids(p, "shapes", cmd)?)),
            Some("selection") => return Err(bad(cmd, "a `scope` of `selection` needs `shapes`, the ids of the shapes chosen")),
            Some(_) => return Err(bad(cmd, "`scope` must be `page`, `content` or `selection`")),
        };
        if named {
            return Err(bad(cmd, "`shapes` is for a `scope` of `selection`"));
        }
        Ok(scope)
    }

    pub(super) fn name(&self) -> &'static str {
        match self {
            Scope::Page => "page",
            Scope::Content => "content",
            Scope::Selection(_) => "selection",
        }
    }
}
