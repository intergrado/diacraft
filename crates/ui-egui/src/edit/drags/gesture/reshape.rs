//! Where the end of a line that is dragged lands: the snap's place, or the direction from its other end that the Drawing aids hold it on.

use diacraft_engine::draw::pen::Tool as PenTool;

use super::{Gesture, Landing, Target, Which};
use crate::app::DiacraftApp;
use crate::edit::Cx;
use crate::edit::drawing::draw::aids;

impl DiacraftApp {
    /// The end of a line that a drag moves, landed by the snap and then pulled by the Drawing aids onto a direction from its other end. A pulled end on a
    /// guide goes where the direction meets the guide. Both are sent where the direction put them, without a snap: a ruler or a grid would take them off it.
    pub(super) fn land_reshape(&mut self, cx: &Cx, g: &Gesture, (id, end): (u32, Which), out: &mut Landing) {
        let (mut marks, mut snap) = (Vec::new(), out.snap);
        out.end = Some(self.land_end(cx, g.target, &[id], g.alt, &mut marks, &mut snap));
        (out.marks, out.snap) = (marks, snap);
        if let Some(first) = self.drawing_aid_start(cx, id, end)
            && let Some(pull) = self.drawing_pull(cx, (PenTool::Line, first, g.now, None), (false, g.alt), out, &out.marks)
        {
            out.pull = Some(pull);
            out.snap = false;
            aids::keep_guide_marks(&mut out.marks, 0);
            if let Some(Target::Guides { at, .. }) = &mut out.end {
                *at = pull.end;
            } else {
                out.end = Some(Target::Free(pull.end));
            }
        }
    }
}
