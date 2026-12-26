//! What the store of the recovery copies needs of its page beside the database.

use std::sync::mpsc::Receiver;

/// What the store of the recovery copies needs of its page beside the database: the locks of the browser, by which a page holds its copies, the clock and a random number. Every call returns at once,
/// and an answer comes on its channel. `recovery_store/web.rs` is the browser's, and the tests have their own.
pub trait PageSide: Send + Sync {
    /// Milliseconds since 1970.
    fn now(&self) -> f64;

    /// A number that another page would hardly draw too.
    fn random(&self) -> u64;

    /// Whether the browser has locks. Where it has none, the time beside a copy says whether a page holds it, and [`PageSide::claim`] grants everything.
    fn has_locks(&self) -> bool;

    /// The names of the locks that the pages of the browser hold, this one too.
    fn held(&self) -> Receiver<Result<Vec<String>, String>>;

    /// Asks for the lock `id`, if nobody holds it: whether this page holds it from now on, until it ends, in whatever way.
    fn claim(&self, id: &str) -> Receiver<bool>;

    /// This page has no more use for the lock `id`, which it holds or has asked for.
    fn release(&self, id: &str);

    /// The browser had put the page aside and shows it again: asks anew for the locks `ids`, which it may have lost. → those that another page holds by now.
    fn claim_again(&self, ids: Vec<String>) -> Receiver<Vec<String>>;

    /// Tells the page when the newest copy it holds was written, `None` when it holds none: what the card of a stopped program says.
    fn show_copy(&self, written: Option<f64>);
}
