//! Which end of a connector.

/// Which end of a connector.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Which {
    Begin,
    End,
}

impl Which {
    /// The end the `FromCell` of a `Connect` row is of; `None` for a cell that is no connector's end.
    pub(in crate::draw) fn of_cell(cell: Option<&str>) -> Option<Which> {
        [Which::Begin, Which::End].into_iter().find(|which| cell.is_some_and(|cell| cell == which.x_cell() || cell == which.y_cell()))
    }

    /// The other end of the connector.
    pub(in crate::draw) fn other(self) -> Which {
        match self {
            Which::Begin => Which::End,
            Which::End => Which::Begin,
        }
    }

    pub(in crate::draw) fn x_cell(self) -> &'static str {
        match self {
            Which::Begin => "BeginX",
            Which::End => "EndX",
        }
    }

    pub(in crate::draw) fn y_cell(self) -> &'static str {
        match self {
            Which::Begin => "BeginY",
            Which::End => "EndY",
        }
    }

    /// `FromPart` of the `Connect` row of this end (9 begin point, 12 end point).
    pub(super) fn part_code(self) -> u32 {
        match self {
            Which::Begin => 9,
            Which::End => 12,
        }
    }
}
