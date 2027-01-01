//! Kani proofs of which `Id`s of what a shape shows name a relationship ([`counts_read_pictures`], [`counts`]).
//!
//! **Not proved here:** the walk of the shapes and of the markup they keep, whose prefixes are in a hash map. The `Id`s of kept markup always count, by any prefix where none may be missed.

use super::{Care, counts, counts_read_pictures};

fn any_care() -> Care {
    if kani::any() { Care::Named } else { Care::MayBe }
}

/// Whether the walk gives the `Id` of a shape that shows a picture alone (`is_picture`) or an object, whose picture was read or not, with `care`, on a page or master with a part or without.
fn given(care: Care, in_a_part: bool, is_picture: bool, was_read: bool) -> bool {
    counts(counts_read_pictures(care, in_a_part), is_picture, was_read)
}

/// **Never an `Id` too few:** an object, and a picture that was not read, name their relationship wherever they stand and whoever asks, for nothing else leads to what they show. For a caller that
/// must not miss a name, every `Id` on a page or master with a part counts, that of a picture that was read too.
#[kani::proof]
fn an_object_and_a_picture_that_was_not_read_always_name_their_relationship() {
    let (care, in_a_part, is_picture, was_read) = (any_care(), kani::any(), kani::any(), kani::any());
    let given = given(care, in_a_part, is_picture, was_read);
    if !is_picture || !was_read {
        assert!(given);
    }
    if care == Care::MayBe && in_a_part {
        assert!(given);
    }
    kani::cover!(!in_a_part & !is_picture & was_read, "an object with its preview, on the copy of a page");
    kani::cover!(!in_a_part & is_picture & !was_read, "a picture that was not read, on the copy of a page");
}

/// **No `Id` too many:** a picture that was read is held whole, so on a page or master with no part of its own its `Id` names nothing, whoever asks: it was a row of the part that the page left. Where
/// only a sure name counts it names nothing anywhere.
#[kani::proof]
fn a_picture_that_was_read_names_nothing_on_a_page_or_master_with_no_part() {
    let (care, in_a_part) = (any_care(), kani::any());
    let given = given(care, in_a_part, true, true);
    assert!(given == (in_a_part && care == Care::MayBe));
    kani::cover!(given, "a picture on its own page");
    kani::cover!(!given & (care == Care::MayBe), "a picture on the copy of a page");
}
