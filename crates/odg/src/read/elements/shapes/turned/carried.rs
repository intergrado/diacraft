//! What the tier-2 data of a shape carried over the markup's turn: a cell that DiaCraft's data holds stays a cell of the model, whatever its value comes to in the frame it is taken into, and a route it holds is already in the shape's own axes.

/// What the tier-2 data of a shape carried over the markup's turn: a cell that DiaCraft's data holds stays a cell of the model, whatever its value comes to in the frame it is taken into, and a
/// route it holds is already in the shape's own axes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::read::elements::shapes) struct Carried {
    pub angle: bool,
    /// The carried angle is the turn the markup says, as DiaCraft wrote it, and not the markup's own number in its place: it may be a turn past a half turn, which stays one.
    pub angle_stands: bool,
    pub flip_x: bool,
    pub flip_y: bool,
    pub geometry: bool,
    /// What the master's formulas give the turn, the flip across and the flip down, where the shape has them.
    pub masters_turns: [Option<MastersTurn>; 3],
    /// The shape is a line that the file has as the outline it draws, and its data stands: its turn and its flips are the data's, as the page shows them.
    pub segment: bool,
}

/// What a formula of the master of a shape gives its turn or one of its flips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::read::elements::shapes) struct MastersTurn {
    /// The number that the master's formula gives.
    pub value: f64,
    /// The number that the shape has is the markup's, and not what the data's formula was reckoned for.
    pub is_markups: bool,
}

impl Carried {
    pub(in crate::read::elements::shapes) fn of(tier2: &crate::ext::payload::Tier2, geometry: bool) -> Carried {
        Carried {
            angle: tier2.cells.contains_key("Angle"),
            angle_stands: false,
            flip_x: tier2.cells.contains_key("FlipX"),
            flip_y: tier2.cells.contains_key("FlipY"),
            geometry,
            masters_turns: [None; 3],
            segment: false,
        }
    }
}
