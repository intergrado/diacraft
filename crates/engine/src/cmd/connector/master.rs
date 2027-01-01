//! The connector master that `connector.add` is given by `stencil` and `master` (**Connector tool uses the selected master**): found as `shape.drop`
//! finds it, and drawn as the instance that a drop of it makes, whose two ends are then put as `connector.add` puts them.

use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::{AddEnds, added, bpmn_check, hold_new_ends, tell_guides};
use crate::Session;
use crate::cmd::optional_text;
use crate::cmd::params::units_per_inch;
use crate::cmd::shape::dropping::{Bare, bare_built_in, bare_opened};
use crate::draw::{self, Problem, of_master};
use crate::error::{Result, bad, shown};
use crate::solutions::process::graph;
use crate::solutions::process::may_join::FlowKind;
use crate::stencil;
use crate::undo_label;

/// A master of a built-in stencil, of a stencil opened from a file or of the Document Stencil.
pub(super) enum ConnectorMaster {
    BuiltIn(&'static stencil::MasterSpec, &'static str),
    File(Arc<stencil::OpenedStencil>, stencil::MasterEntry),
    Document(stencil::MasterEntry),
}

impl ConnectorMaster {
    /// The master `p` names; `None` when it names none. `stencil` or `master` alone is refused, and so is a master that is no connector.
    pub(super) fn asked(s: &mut Session, p: &Value, cmd: &str) -> Result<Option<Self>> {
        let id = optional_text(p, "stencil", cmd)?;
        let named = p.get("master").is_some_and(|master| !master.is_null());
        let (Some(id), true) = (id, named) else {
            return if id.is_some() || named { Err(bad(cmd, "give `stencil` and `master` together, or neither")) } else { Ok(None) };
        };
        let key = crate::cmd::stencils::master_key(p, cmd)?;
        let found = Self::find(s, id, &key, cmd)?;
        if found.is_connector() { Ok(Some(found)) } else { Err(bad(cmd, format!("`{}` is not a connector", shown(found.name())))) }
    }

    /// The master `key` of the stencil `id`, as `shape.drop` finds it.
    fn find(s: &mut Session, id: &str, key: &str, cmd: &str) -> Result<Self> {
        let missing = |of: String| bad(cmd, format!("no master `{}` in {of} (see stencil.list)", shown(key)));
        if id == stencil::document_stencil::ID {
            return Ok(match crate::cmd::stencils::document_stencil::DocumentMaster::find(s, key, cmd)? {
                crate::cmd::stencils::document_stencil::DocumentMaster::Own(entry) => Self::Document(entry),
                crate::cmd::stencils::document_stencil::DocumentMaster::Brought(opened, entry) => Self::File(opened, entry),
            });
        }
        if let Some(built_in) = stencil::named_stencil(id) {
            let found = stencil::find_master_in(built_in, key).map(|spec| Self::BuiltIn(spec, built_in.id));
            return found.ok_or_else(|| missing(format!("the built-in stencil `{}`", shown(id))));
        }
        let opened = crate::cmd::stencils::stencil_for_use(s, id, cmd)?
            // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
            .ok_or_else(|| bad(cmd, format!("no stencil `{}` is open (see stencil.list; stencil.open opens a file)", shown(id))))?;
        let entry = opened.find(key).cloned().ok_or_else(|| missing(format!("the stencil `{}`", opened.id())))?;
        Ok(Self::File(opened, entry))
    }

    /// Whether the master is drawn along a line and is no part of a structure.
    fn is_connector(&self) -> bool {
        match self {
            Self::BuiltIn(spec, _) => spec.is_connector() && !spec.is_part(),
            Self::File(_, entry) | Self::Document(entry) => entry.one_d && !entry.part,
        }
    }

    pub(super) fn name(&self) -> &str {
        match self {
            Self::BuiltIn(spec, _) => spec.name,
            Self::File(_, entry) | Self::Document(entry) => &entry.name,
        }
    }

    /// Makes the instance that a drop of the master makes at `bare`'s place → its `ID` and the drop's notes.
    fn instance(&self, doc: &mut Document, bare: &Bare<'_>) -> std::result::Result<(u32, Vec<String>), Problem> {
        let k = units_per_inch(doc, bare.page);
        let (x, y) = (bare.at.0 * k, bare.at.1 * k);
        let done = match self {
            Self::BuiltIn(spec, stencil) => return bare_built_in(doc, k, bare, spec, stencil),
            Self::File(opened, entry) => stencil::drop_opened(doc, bare.page, opened, entry, x, y, bare.above)?,
            Self::Document(entry) => stencil::drop_own(doc, bare.page, entry.id, (x, y), bare.above, draw::Follow::Page)?,
        };
        bare_opened(doc, k, bare, done)
    }
}

/// `connector.add` with a master, in one step: the instance is dropped halfway between the two ends, and they are then put and glued. → the answer of `connector.add`, and `master`, the
/// master's name.
pub(super) fn add(s: &mut Session, p: &Value, master: &ConnectorMaster, ends: &AddEnds) -> Result<Value> {
    const ID: &str = "connector.add";
    let check = bpmn_check(p, ID)?;
    let AddEnds { page, from, to, guides, zoom, .. } = *ends;
    let doc = s.document_or(ID)?;
    let k = units_per_inch(doc, page);
    let (x, y) = of_master::halfway(doc, page, &from, &to);
    let now = s.local_now();
    let bare = Bare { page, at: (x / k, y / k), above: s.id_floor(page), follow: s.apply_theme_to_new_shapes(), now: &now, zoom };
    let (info, notes) = s.edit(undo_label::DROP_ON_PAGE, |doc| {
        let (id, mut notes) = master.instance(doc, &bare).map_err(|e| e.into_engine(ID))?;
        let (info, glued) = of_master::join_ends(doc, page, id, &from, &to, check).map_err(|e| e.into_engine(ID))?;
        notes.extend(glued);
        hold_new_ends(doc, page, id, guides).map_err(|e| e.into_engine(ID))?;
        // A page with Auto Size on takes the route in, in this same undo step.
        draw::fit_page(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
        Ok((info, notes))
    })?;
    // Every `ID` the drop gave, the members of a group master's instance included, is below the next shape's.
    let highest = s.page_stats(page).map_or(info.id, |(highest, _)| highest.max(info.id));
    s.note_id(page, highest);
    let flow = s.document().and_then(|doc| flow_of(doc, page, info.id));
    let mut out = added(page, &info, flow, ends, notes);
    out["master"] = json!(master.name());
    tell_guides(&mut out, s.document_or(ID)?, page, info.id);
    Ok(out)
}

/// The kind of flow the connector `id` is; `None` for a plain one.
fn flow_of(doc: &Document, page: u32, id: u32) -> Option<FlowKind> {
    let at = draw::require_shape_indexed(doc, page, id).ok()?;
    graph::flow_kind(&draw::Reader::new(doc), &at).map(FlowKind::from)
}
