//! The `attach` of `shape.drop`: the shape is attached to a side of an activity or a container in the step that drops it (`docs/commands/containers.md`).

use serde_json::Value;

use crate::Session;
use crate::cmd::bpmn::attach::{ATTACH_EVENT, note_attached, place_of};
use crate::cmd::required_u32;
use crate::draw::attached::{Side, attach_to_side};
use crate::error::{Result, bad};

const ID: &str = "shape.drop";

/// Where a shape that is dropped is attached.
pub(super) struct DropAttach {
    /// The `ID` of the activity or the container.
    to: u32,
    side: Side,
    /// How far along the side, in paper inches from its left or its bottom end.
    along: Option<f64>,
}

impl DropAttach {
    /// The `attach` of the parameters `p`.
    pub(super) fn read(p: &Value) -> Result<Option<DropAttach>> {
        let Some(attach) = p.get("attach").filter(|attach| !attach.is_null()) else { return Ok(None) };
        let is_known = |key: &String| matches!(key.as_str(), "to" | "edge" | "along");
        if !attach.as_object().is_some_and(|fields| fields.keys().all(is_known)) {
            return Err(bad(ID, "`attach` is an object {to, edge, along}"));
        }
        let (side, along) = place_of(attach, ID)?;
        Ok(Some(DropAttach { to: required_u32(attach, "to", ID)?, side, along }))
    }

    /// Attaches the shape that the drop with the answer `out` made, and adds to the answer where it is attached. A master that placed no shape of its own attaches nothing, and `notes` says so.
    pub(super) fn run(&self, s: &mut Session, page: u32, out: &mut Value) -> Result<()> {
        let made = out.get("id").and_then(Value::as_u64).and_then(|id| u32::try_from(id).ok());
        let Some(id) = made.filter(|_| out.get("master").is_some_and(|master| !master.is_null())) else {
            super::add_notes(
                out,
                vec!["`attach` is not used by this master, which places what it makes by its own rule: nothing was attached".to_owned()],
            );
            return Ok(());
        };
        let along = self.along.map(|along| along * super::page_scale(s, page));
        let done = s.edit(ATTACH_EVENT, |doc| {
            let done = attach_to_side(doc, page, id, self.to, self.side, along).map_err(|e| e.into_engine(ID))?;
            note_attached(doc, page, id, out);
            Ok(done)
        })?;
        super::note_move_locks(&done.locked, out);
        crate::cmd::protect::note_guarded(&done.guarded, out);
        Ok(())
    }
}
