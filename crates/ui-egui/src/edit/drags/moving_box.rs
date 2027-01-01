//! The box round what a drag moves, in paper inches, as the ruler marks show it.
//!
//! The box of a shape is its own box, width by height, turned with the shape, and not what it paints. A move goes by the distance each shape really goes: a move lock holds some shapes
//! back ([`Gesture::gone`]). The shapes are read from the editing scene once for the drag, those that go the same way joined into one box, so that a frame moves a few boxes and walks no shape.

use std::collections::HashMap;

use super::gesture::{Gesture, Mode};
use crate::app::DiacraftApp;
use crate::edit::geom::{P, bounds_of, union};
use crate::edit::scene::Scene;

/// The boxes of the shapes of a move, as the scene had them when it was read, and what it was read for.
pub(crate) struct MovingBoxes {
    /// The drawing's generation, the scene's revision and its page.
    key: (u64, u64, u32),
    ids: Vec<u32>,
    copy: bool,
    groups: Vec<Joined>,
}

/// The shapes that go the same way: where one inch along x and along y takes them, and the box round them where they are.
type Joined = ([P; 2], (P, P));

impl MovingBoxes {
    fn read(scene: &Scene, moving: &[u32], rates: impl Fn(u32) -> [P; 2]) -> Vec<Joined> {
        crate::work::count(|w| w.moving_box_walks += 1);
        let mut groups: Vec<Joined> = Vec::new();
        let mut places: HashMap<[u64; 4], usize> = HashMap::new();
        for id in moving {
            let Some(own) = scene.get(*id).and_then(|item| bounds_of(item.corners.iter())) else { continue };
            let to = rates(*id);
            let [x, y] = to;
            let place = *places.entry([x.0.to_bits(), x.1.to_bits(), y.0.to_bits(), y.1.to_bits()]).or_insert(groups.len());
            match groups.get_mut(place) {
                Some((_, round)) => *round = union(*round, own),
                None => groups.push((to, own)),
            }
        }
        groups
    }

    /// The box round all the shapes where the pointer has gone `delta`.
    fn moved(&self, delta: P) -> Option<(P, P)> {
        let moved = self.groups.iter().map(|([x, y], (lo, hi))| {
            let by = (x.0 * delta.0 + y.0 * delta.1, x.1 * delta.0 + y.1 * delta.1);
            ((lo.0 + by.0, lo.1 + by.1), (hi.0 + by.0, hi.1 + by.1))
        });
        moved.reduce(union)
    }
}

impl DiacraftApp {
    /// The box round what is being moved, resized or carried in from the Shapes window, where it would land: lower left and upper right in paper inches. `None` with no such drag, and
    /// for a turn, a guide, the end of a connector and text.
    pub(crate) fn moving_box(&self) -> Option<(P, P)> {
        if self.ui.edit.tile.is_some() {
            return self.ghost_box();
        }
        let gesture = self.ui.edit.gesture.as_ref().filter(|g| g.active && g.landing.worked_out())?;
        match &gesture.mode {
            Mode::Move { ids, copy } if !gesture.held => self.box_of_move(gesture, ids, *copy),
            Mode::Resize { handle, basis, .. } => {
                let (lo, hi) = gesture.new_frame(*handle, *basis);
                bounds_of(basis.corners_of(lo, hi).iter())
            }
            Mode::ResizeSet { handle, basis, margin, frame: None, .. } => Some(gesture.new_joint(*handle, *basis, *margin)),
            Mode::ResizeSet { handle, basis, margin, frame: Some(frame), .. } => {
                let (lo, hi) = gesture.new_turned(*handle, *basis, *margin, *frame);
                bounds_of(basis.corners_of(lo, hi).iter())
            }
            _ => None,
        }
    }

    /// The box of a move of `ids` (the shapes copied, for a Ctrl copy-drag), at the distance it has landed at.
    fn box_of_move(&self, gesture: &Gesture, ids: &[u32], copy: bool) -> Option<(P, P)> {
        let delta = gesture.move_delta();
        let scene = self.ui.edit.scene()?;
        let key = (self.ui.generation, scene.revision, scene.page);
        let mut kept = self.ui.moving_boxes.try_borrow_mut().ok()?;
        if kept.as_ref().is_none_or(|kept| kept.key != key || kept.copy != copy || kept.ids != ids) {
            let moving = if copy { ids.to_vec() } else { self.moving_of(ids) };
            let groups = MovingBoxes::read(scene, &moving, |id| [gesture.gone(id, (1.0, 0.0)), gesture.gone(id, (0.0, 1.0))]);
            *kept = Some(MovingBoxes { key, ids: ids.to_vec(), copy, groups });
        }
        kept.as_ref()?.moved(delta)
    }
}
