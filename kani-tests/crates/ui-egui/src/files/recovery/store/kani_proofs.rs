//! Proofs of what the recovery store reads from disk, the byte of an `active` marker and the name of a slot's folder, and of who may open a copy.

use super::{PREFIX, may_be_opened, slot_name};

/// The longest name the harness tries: the prefix and four characters.
const N: usize = 13;

/// What a window does with a copy, one thing at a time: the store's lock lets no two of them happen at once.
#[derive(Clone, Copy, kani::Arbitrary)]
enum Deed {
    /// Asks for the copy that its card shows.
    Open,
    /// Saves the drawing that it opened from the copy: it marks the copy as done with and then lets go of its lock.
    Save,
    /// Ends without a save, as a crash does: the system lets go of its lock.
    End,
}

/// A name the store takes as a slot's folder is the prefix and then one or more digits and hyphens, so it holds no dot, slash, backslash or colon and
/// can name no folder outside the store's root. Every ASCII name of up to 13 characters is tried.
#[kani::proof]
#[kani::unwind(15)]
fn a_slot_name_names_no_folder_outside_the_root() {
    let bytes: [u8; N] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= N);
    for byte in bytes {
        kani::assume(byte.is_ascii());
    }
    let Ok(name) = core::str::from_utf8(&bytes[..len]) else { panic!("ASCII is UTF-8") };
    let taken = slot_name(name);
    if taken {
        assert!(len > PREFIX.len());
        for (at, byte) in bytes[..len].iter().enumerate() {
            assert!(*byte != b'.' && *byte != b'/' && *byte != b'\\' && *byte != b':');
            if at >= PREFIX.len() {
                assert!(byte.is_ascii_digit() || *byte == b'-');
            }
        }
    }
    // `&` and not `&&`: a branch on `taken` after the first cover makes the compiler copy it, once for each way, and the copy for a name refused can never be met.
    kani::cover!(taken, "a slot's name");
    kani::cover!(!taken & (len == N), "a name of full length refused");
}

/// Two windows that show one copy, and any five things they do: never do both have it, and a copy whose drawing one of them saved is opened by neither again. One that a window left without a save may
/// be opened again.
///
/// **The model:** the lock of a slot is the operating system's, and here it is the window that has it. What the store does with it is the shipped choice.
#[kani::proof]
#[kani::unwind(7)]
fn two_windows_never_both_have_one_copy() {
    let (mut held_by, mut is_retired, mut is_saved): (Option<usize>, bool, bool) = (None, false, false);
    let mut opened = [0_u8; 2];
    for _ in 0..5 {
        let window = usize::from(kani::any::<bool>());
        match kani::any() {
            Deed::Open => {
                // Whether the pair that the slot names is the one on the card, and its file is there, may change under a window that shows an old card.
                let (is_the_one_shown, is_there): (bool, bool) = (kani::any(), kani::any());
                if held_by.is_none() && may_be_opened(is_retired, is_the_one_shown, is_there) {
                    assert!(!is_saved && is_the_one_shown && is_there);
                    held_by = Some(window);
                    opened[window] += 1;
                }
            }
            Deed::Save if held_by == Some(window) => (is_retired, is_saved, held_by) = (true, true, None),
            Deed::End if held_by == Some(window) => held_by = None,
            Deed::Save | Deed::End => {}
        }
    }
    kani::cover!(is_saved & (opened[0] == 1) & (opened[1] == 1), "one ended without a save, and the other opened the copy and saved");
    kani::cover!(is_saved & held_by.is_none(), "a copy that is done with");
}
