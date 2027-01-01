//! The recovery copies of a window in a page: the browser keeps them for the page, and the window asks for them through a [`RecoveryStore`].
//!
//! On the desktop the window writes its copies in a folder and holds each by a lock of the file system (`files/recovery/store.rs`). A page has neither, so it gives the window a store of its
//! own (`DiacraftApp::with_recovery_store`): what is in a copy, when one is written and when it goes is the window's, and where the bytes are and which copies another page holds is the
//! store's. The window knows nothing of the browser, so the tests of this flow run on the desktop with a store of their own.

mod kept;

pub use kept::Kept;

use std::sync::mpsc::Receiver;

use super::store_refusal::StoreRefusal;

/// The page's store of recovery copies. Every call returns at once, and an answer comes later on its channel; the store wakes the window (`Context::request_repaint`) when it has sent one, and
/// a channel that ends without an answer counts as a failure. **The calls are taken in the order they are made**: a [`RecoveryStore::discard`] after a write takes away what that write left.
///
/// **A copy is held by the page that wrote or read it** until that page lets go of it ([`RecoveryStore::release`], [`RecoveryStore::discard`], [`RecoveryStore::retire`]) or ends, in whatever
/// way it ends. A held copy is in no list, of its own page too, and no other page reads or discards it.
pub trait RecoveryStore: Send + Sync {
    /// The copies that no living page holds. A store that may not be used at all lists none, and says so when it is written to.
    fn list(&self) -> Receiver<Result<Vec<Kept>, String>>;

    /// A new id for a copy, which no other copy of the store has.
    fn new_id(&self) -> String;

    /// A copy will be written soon, the first perhaps when the page is left: the store makes ready what a write needs. It is called again and again, and a visit that has nothing to keep never does.
    fn prepare(&self) {}

    /// Puts the copy `id` in the store, whole, in the place of the one of that id: `info` is the text beside it, which [`Kept::info`] gives back, and `bytes` the drawing. A write that fails
    /// leaves the copy that was there. This page holds the copy from now on. [`StoreRefusal::Forbidden`] is for the whole visit: the window asks for no more writes after it.
    fn write(&self, id: &str, info: &str, bytes: Vec<u8>) -> Receiver<Result<(), StoreRefusal>>;

    /// The drawing of the copy `id`, which this page holds from now on. The `Err` says in words why there is none, as when another page has it open; the window then asks for the list again.
    fn read(&self, id: &str) -> Receiver<Result<Vec<u8>, String>>;

    /// This page has no use for the copy `id` that it read, whose drawing could not be opened: the copy stays, and every list has it again.
    fn release(&self, id: &str);

    /// Takes the copy `id` away. One that is gone already is taken away. The `Err` says in words why it stays, as when another page holds it.
    fn discard(&self, id: &str) -> Receiver<Result<(), String>>;

    /// The copy `id` of this page is not to be offered again, **at once and for good**, also when the page ends before the [`RecoveryStore::discard`] that follows has.
    fn retire(&self, id: &str);

    /// Whether the page is being hidden or left: what no copy holds is written now, and not when its time comes.
    fn leaving(&self) -> bool;

    /// Whether the page is inside its browser's `beforeunload` step, where what is typed is ended before the copies are written. The page's host sets it true round that step and false after it; it stays false while the page is only hidden.
    fn closing(&self) -> bool;
}
