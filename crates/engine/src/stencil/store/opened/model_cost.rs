//! What a stencil took of the reader's limits, by the figures of its report, and what it holds.

/// What a stencil took of the reader's limits, by the figures of its report, and what it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModelCost {
    pub xml_bytes: u64,
    pub items: u64,
    pub media_bytes: u64,
    /// The bytes of memory that are held: what a read of another file leaves room for while the stencil is open. Of a stencil kept as its file they are the bytes of the file, its document
    /// part and its listing, and the masters kept are counted beside them ([`OpenedStencil::memory_bytes`](super::OpenedStencil::memory_bytes)). **The sums above are caps of what the
    /// stencils may take of one file's limits; this is what they hold of the memory** (the items are summed, and a file kept is not its items).
    pub memory_bytes: u64,
}

impl ModelCost {
    /// The cost the reader reports for a file it read.
    pub fn of(stats: &diacraft_vsdx::Stats) -> ModelCost {
        ModelCost {
            xml_bytes: stats.xml_bytes,
            items: u64::try_from(stats.items).unwrap_or(u64::MAX),
            media_bytes: stats.media_bytes,
            memory_bytes: stats.memory_bytes,
        }
    }
}
