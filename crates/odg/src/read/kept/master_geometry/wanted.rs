//! The shapes of masters that the items of some styles can name (item 1).

use std::collections::HashSet;

use diacraft_sheetxml::passthrough::canonical_u32;

use crate::ext::names;
use crate::read::styling::styles::OdfStyle;

/// The shapes of masters that the items of some styles can name.
#[derive(Clone, Debug, Default)]
pub(crate) struct Wanted {
    /// The masters a style names itself: the shape is their one top-level shape.
    pub(crate) instances: HashSet<u32>,
    /// The shapes named in the master of whatever group the shape is in.
    pub(crate) members: HashSet<u32>,
}

impl Wanted {
    /// What the items of `styles` can name.
    pub(super) fn of(styles: &[OdfStyle]) -> Wanted {
        let mut wanted = Wanted::default();
        for style in styles {
            let pairs = &style.dia.tier2;
            if !pairs.iter().any(|(local, _)| local == names::AS_MASTER || local == names::FRAME_AS_MASTER) {
                continue;
            }
            let number = |name: &str| pairs.iter().find(|(local, _)| local == name).and_then(|(_, value)| canonical_u32(value));
            wanted.add(number(names::MASTER), number(names::MASTER_SHAPE));
        }
        wanted
    }

    /// Adds what the item of a shape with these links can name.
    pub(crate) fn add(&mut self, master: Option<u32>, master_shape: Option<u32>) {
        match (master, master_shape) {
            (Some(master), _) => self.instances.insert(master),
            (None, Some(shape)) => self.members.insert(shape),
            (None, None) => false,
        };
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.instances.is_empty() && self.members.is_empty()
    }
}
