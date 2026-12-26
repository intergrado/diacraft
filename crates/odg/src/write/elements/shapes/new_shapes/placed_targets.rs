//! Which shapes a connector is glued to have their standard points named by place ([`Placed`]), the file's and the new ones.

use std::collections::{HashMap, HashSet};

use super::super::{Editor, Kind, NewShape, Prepared, Target, WriteError};
use crate::read::{Placed, quarter_turns};
use crate::write::changes::compare::{Flip, PageDiff};
use crate::write::elements::picture_words::is_object;
use crate::write::markup::scan::ScanPage;
use crate::write::model::shapes_as_read::{ObjectKind, text_box_keeps_element};

impl Editor<'_, '_> {
    /// The shapes of the file glued to whose element says no flips or no turn of its own, by `ID`: their standard points are named by place (R38 under the bullet on flips, item 6, and its bullet
    /// on objects written again, item 7).
    pub(super) fn placed_targets(
        &mut self,
        scan: &ScanPage,
        diff: &PageDiff,
        target_of: &impl Fn(u32) -> Result<Target, WriteError>,
    ) -> Result<HashMap<u32, Placed>, WriteError> {
        let mut placed: HashMap<u32, Placed> = HashMap::new();
        if diff.target_poses.is_empty() {
            return Ok(placed);
        }
        // The turned shapes whose frame the save writes: it stands upright then, whatever the file's said.
        let written: HashSet<u32> = diff.shapes.iter().filter(|s| s.flip.as_ref().is_some_and(Flip::turned)).map(|s| s.ord).collect();
        for (&c, &pose) in &diff.target_poses {
            if let Ok(Target::Ord(o)) = target_of(c)
                && let Some(shape) = scan.shape(o)
                && let Some(found) = self.placed_glue(shape, pose, written.contains(&o))?
            {
                placed.insert(c, found);
            }
        }
        Ok(placed)
    }
}

/// **A new object, the frame of an embedded one or of a table, and a new text box that holds more than its text, are written unflipped with their flips in DiaCraft's data**, and a callout or a 3-D scene upright with its turn there too, so that
/// their standard points are named by place, as those of a shape of the file whose element says none of them are (item 7 of the bullet on objects written again): `placed` gets
/// the shapes among `prepared`, which are the new shapes a connector is glued to at a point, that are written so.
pub(super) fn placed_new_targets(placed: &mut HashMap<u32, Placed>, news: &[NewShape], prepared: &HashMap<usize, Prepared>, diff: &PageDiff) {
    for (i, made) in prepared {
        let Some(n) = news.get(*i) else { continue };
        let Some(pose) = diff.target_poses.get(&n.shape.id) else { continue };
        let quarters = match made.kind {
            Kind::Object if made.read.as_ref().is_some_and(|read| read.object == Some(ObjectKind::Measure)) => 0,
            Kind::Object => quarter_turns(pose.angle),
            Kind::Plain if made.read.as_ref().is_some_and(text_box_keeps_element) => 0,
            _ => continue,
        };
        placed.insert(n.shape.id, Placed { beside: false, across: pose.mirrors(), quarters });
    }
    // The frame of an embedded object or a table says its turn and no flip.
    for n in news.iter().filter(|n| is_object(&n.shape)) {
        if let Some(pose) = diff.target_poses.get(&n.shape.id) {
            placed.insert(n.shape.id, Placed { beside: false, across: pose.mirrors(), quarters: 0 });
        }
    }
}
