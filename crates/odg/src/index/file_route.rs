//! The route that the file holds of a connector whose rows are others, since a save kept its path beside them.

/// The route that the file holds of a connector, on the page (inches, y up).
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct FileRoute {
    /// Its corners, hops and points on a leg taken out (`write::route::corners`).
    pub corners: Vec<(f64, f64)>,
    /// The line jumps that its path draws (`write::route::jumps`): the gaps of a path in pieces. **The jumps of the rows in DiaCraft's data beside it are not among them**: the path draws none of these,
    /// so it stays when they go. None for a connector whose element holds no path.
    pub jumps: Vec<(f64, f64)>,
}

impl FileRoute {
    /// The bytes that the index holds for it: 64 for the connector and 16 for each corner and each line jump.
    pub(crate) fn bytes(&self) -> u64 {
        let points = (self.corners.len() as u64).saturating_add(self.jumps.len() as u64);
        points.saturating_mul(16).saturating_add(64)
    }
}
