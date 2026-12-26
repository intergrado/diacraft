//! Why a place that keeps data for the window did not do what it was asked: it is full, it may not be used, or it failed.

/// Why a store did not do what it was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreRefusal {
    /// There is no room left for what was to be kept: the disk or the browser's quota is full.
    Full,
    /// The store may not be used here: the browser or the system forbids it, or it cannot be reached.
    Forbidden,
    /// Anything else, in the words of the browser or the system.
    Failed(String),
}
