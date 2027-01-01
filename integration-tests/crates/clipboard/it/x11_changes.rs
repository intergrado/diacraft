//! The count of the changes of the X11 clipboard: another program that puts new data there under the same names is told apart from the one that was
//! read before.

use std::time::{Duration, Instant};

use diacraft_clipboard::x11::X11Clipboard;
use diacraft_clipboard::{Backend, Item};

use crate::xserver::{Handle, OTHER, Port, lock};

/// A client of a server that tells of changes, or with `tells` false of one that cannot, and whose clipboard another program owns.
fn over(tells: bool) -> (X11Clipboard<Port>, Handle) {
    let server = Handle::default();
    lock(&server).tells = tells;
    let clip = X11Clipboard::new(Port::new(&server)).unwrap();
    lock(&server).own("CLIPBOARD", OTHER);
    (clip, server)
}

fn soon() -> Instant {
    Instant::now() + Duration::from_secs(10)
}

#[test]
fn the_same_owner_claiming_the_clipboard_again_moves_the_count() {
    let (mut clip, server) = over(true);
    let before = clip.change_count();
    assert!(before.is_some(), "a server that tells of changes gives a count");
    assert_eq!(clip.change_count(), before, "nothing changed, so nothing moved");
    // The same program copies again: the same owner, the same names, other data.
    lock(&server).own("CLIPBOARD", OTHER);
    assert_ne!(clip.change_count(), before);
}

#[test]
fn a_clipboard_that_loses_its_owner_moves_the_count() {
    let (mut clip, server) = over(true);
    let before = clip.change_count();
    lock(&server).own("CLIPBOARD", 0);
    assert!(clip.change_count().is_some());
    assert_ne!(clip.change_count(), before);
}

#[test]
fn a_copy_of_our_own_moves_the_count() {
    let (mut clip, _server) = over(true);
    let before = clip.change_count();
    clip.write(Item::text("a").unwrap(), soon()).unwrap();
    assert!(before.is_some());
    assert_ne!(clip.change_count(), before);
}

#[test]
fn more_changes_than_one_look_takes_are_all_taken() {
    let (mut clip, server) = over(true);
    let before = clip.change_count();
    for _ in 0..500 {
        lock(&server).own("CLIPBOARD", OTHER);
    }
    let after = clip.change_count();
    assert_ne!(after, before);
    assert_eq!(clip.change_count(), after, "no change is left to be counted by a later look");
}

#[test]
fn a_server_that_cannot_tell_of_changes_gives_no_count() {
    let (mut clip, server) = over(false);
    assert_eq!(clip.change_count(), None);
    lock(&server).own("CLIPBOARD", OTHER);
    assert_eq!(clip.change_count(), None);
}

#[test]
fn a_server_that_does_not_answer_gives_no_count() {
    let (mut clip, server) = over(true);
    lock(&server).hung.insert("owner");
    assert_eq!(clip.change_count(), None);
}
