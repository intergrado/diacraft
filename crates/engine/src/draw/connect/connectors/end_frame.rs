//! The frame of a connector whose ends a way past other shapes moved (item 5): where the frame is for the new ends, and the cells that are written for it. The rows of the new
//! route are laid in that frame before a recalculation works it out, so the frame here is the one that the connector's own formulas give.

use diacraft_doc::{CachedUnit, CellAddr, CellEdit, CellWrite, SheetRef, Value, WriteOrigin};

use crate::draw::group::lift::along::sized_by_ends;
use crate::draw::read::{Pose, Reader};
use crate::draw::route::{P, distance_squared};
use crate::stencil::number_text;

/// The new ends of a connector, on the page, and its frame between them.
pub(super) struct EndFrame {
    sheet: SheetRef,
    ends: [P; 2],
    pose: Pose,
    /// Whether the frame lies level on the page: its size is the differences of the ends, and it is not turned with them.
    is_level: bool,
}

impl EndFrame {
    /// The frame of the connector at `sheet` for ends at `begin` and `end`, where `was` is its frame for the ends that it had. A connector that DiaCraft made is as wide as its ends are
    /// apart and turned along them ([`frame_cells`](super::frame_cells)). One of a stencil's Dynamic connector is `EndX-BeginX` wide and `EndY-BeginY` high and keeps its angle.
    pub(super) fn between(reader: &Reader<'_>, sheet: &SheetRef, [begin, end]: [P; 2], was: &Pose) -> EndFrame {
        let is_level = sized_by_ends(reader, sheet);
        let pin = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
        let (across, up) = (end.0 - begin.0, end.1 - begin.1);
        let (loc, angle) =
            if is_level { ((across / 2.0, up / 2.0), was.angle) } else { ((distance_squared(begin, end).sqrt() / 2.0, was.loc.1), up.atan2(across)) };
        EndFrame { sheet: sheet.clone(), ends: [begin, end], pose: Pose { pin, loc, angle, flip_x: was.flip_x, flip_y: was.flip_y }, is_level }
    }

    /// The frame that the rows of the route are laid in.
    pub(super) fn pose(&self) -> Pose {
        self.pose
    }

    /// The cells of the ends and the frame with what they hold. The angle of a level frame is no formula of the ends, and the height of a turned one does not follow them: neither is among
    /// them.
    fn values(&self) -> Vec<(&'static str, f64)> {
        let [begin, end] = self.ends;
        let Pose { pin, loc, angle, .. } = self.pose;
        let mut values = vec![
            ("BeginX", begin.0),
            ("BeginY", begin.1),
            ("EndX", end.0),
            ("EndY", end.1),
            ("PinX", pin.0),
            ("PinY", pin.1),
            ("Width", loc.0 * 2.0),
            ("LocPinX", loc.0),
        ];
        values.extend(if self.is_level { vec![("Height", loc.1 * 2.0), ("LocPinY", loc.1)] } else { vec![("Angle", angle)] });
        values
    }

    /// The cells that [`EndFrame::writes`] writes.
    pub(super) fn written(&self) -> Vec<(SheetRef, CellAddr)> {
        self.values().into_iter().map(|(name, _)| (self.sheet.clone(), CellAddr::direct(name))).collect()
    }

    /// The cached values of the cells of the ends and the frame, as an evaluation writes them: their formulas stay.
    pub(super) fn writes(&self) -> Vec<(SheetRef, CellWrite)> {
        self.values()
            .into_iter()
            .map(|(name, value)| {
                let edit = CellEdit::Cached { value: Value::from_text(&number_text(value)), error: None, unit: CachedUnit::Keep };
                (self.sheet.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Evaluation })
            })
            .collect()
    }
}
