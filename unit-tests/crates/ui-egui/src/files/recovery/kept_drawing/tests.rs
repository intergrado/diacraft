use std::io;

use super::super::store::NoRoom;
use super::*;

/// A drawing whose last version did not go into the store is named, with what stopped it.
#[test]
fn a_version_that_was_not_kept_says_why() {
    let full = not_kept("Plan", &io::Error::from(NoRoom));
    assert_eq!(full, "The last version of Plan was not kept: the recovery store has no room for it.");
    let failed = not_kept("Plan", &io::Error::other("the disk is read only"));
    assert_eq!(failed, "The last version of Plan was not kept: the disk is read only");
}
