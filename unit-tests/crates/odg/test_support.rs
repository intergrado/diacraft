//! What this crate's tests, and the tests that turn its `test-support` feature on, ask of a save, of an index, of a look for a scale and of a read: the edits a save found, what the entries of an index
//! say of each shape, the bytes read for the scale's numbers, a read that keeps, notes or skips each shape, and a save that reads the file whole.

#[path = "test_support/edits.rs"]
pub mod edits;

#[path = "test_support/entries.rs"]
pub mod entries;

#[path = "test_support/scale_reads.rs"]
pub mod scale_reads;
#[path = "test_support/stamps.rs"]
pub mod stamps;

#[path = "test_support/scopes.rs"]
pub mod scopes;

#[path = "test_support/weights.rs"]
pub mod weights;

#[path = "test_support/whole_reads.rs"]
pub mod whole_reads;

#[path = "test_support/in_order.rs"]
pub(crate) mod in_order;
