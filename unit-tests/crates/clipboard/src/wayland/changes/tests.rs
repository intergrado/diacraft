//! The count of the changes of the selection against a watch of the tests' own. No test connects to a compositor.
//!
//! A deadline only stops a test that would hang: no test looks at the time a call took.

use std::os::fd::OwnedFd;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use wl_clipboard_rs::paste;

use super::super::Wayland;
use super::super::asking::Asking;
use super::*;
use crate::Backend;

const GUARD: Duration = Duration::from_secs(20);

/// A compositor whose watch is told by the test what to say.
struct Fake {
    watch: Mutex<Option<FakeWatch>>,
}

struct FakeWatch {
    /// `true`: the selection, or a change of it. `false`: the watch ends.
    told: mpsc::Receiver<bool>,
    tell: mpsc::Sender<bool>,
    /// A message each time the watch waits for the next one.
    waits: mpsc::Sender<()>,
    /// A message when the watch is let go.
    gone: mpsc::Sender<()>,
}

/// The test's side.
struct Gates {
    tell: mpsc::Sender<bool>,
    waits: mpsc::Receiver<()>,
    gone: mpsc::Receiver<()>,
}

impl Gates {
    fn waited(&self) {
        self.waits.recv_timeout(GUARD).expect("the watch waits");
    }

    /// The selection changes: back once the watch has taken it in and waits again.
    fn change(&self) {
        self.tell.send(true).expect("the watch is there");
        self.waited();
    }
}

impl Compositor for Fake {
    fn mime_types(&self) -> Result<Vec<String>, paste::Error> {
        Ok(vec!["text/plain;charset=utf-8".to_owned()])
    }

    fn contents(&self, _mime: &str) -> Result<OwnedFd, paste::Error> {
        Err(paste::Error::ClipboardEmpty)
    }

    fn watch(&self) -> Option<Box<dyn Watching>> {
        let taken = self.watch.lock().unwrap_or_else(PoisonError::into_inner).take()?;
        Some(Box::new(taken))
    }
}

impl Watching for FakeWatch {
    fn stopper(&self) -> Stop {
        let tell = self.tell.clone();
        Box::new(move || {
            let _ = tell.send(false);
        })
    }

    fn next(&mut self) -> bool {
        let _ = self.waits.send(());
        self.told.recv().unwrap_or(false)
    }
}

impl Drop for FakeWatch {
    fn drop(&mut self) {
        let _ = self.gone.send(());
    }
}

/// A compositor, whose watch says the selection first when `says` holds.
fn compositor(says: bool) -> (Arc<Fake>, Gates) {
    let (tell, told) = mpsc::channel();
    let (waits, waited) = mpsc::channel();
    let (gone, left) = mpsc::channel();
    if says {
        tell.send(true).unwrap();
    }
    let watch = FakeWatch { told, tell: tell.clone(), waits, gone };
    (Arc::new(Fake { watch: Mutex::new(Some(watch)) }), Gates { tell, waits: waited, gone: left })
}

fn later() -> Instant {
    Instant::now() + Duration::from_secs(60)
}

/// A client of a compositor whose watch has said the selection and waits for the first change.
fn client() -> (Wayland, Gates) {
    let (fake, gates) = compositor(true);
    let client = Wayland::over(Asking::new(fake), later()).expect("the compositor answers");
    gates.waited();
    gates.waited();
    (client, gates)
}

#[test]
fn a_change_of_the_selection_moves_the_count_with_the_same_names() {
    let (mut client, gates) = client();
    let before = client.change_count();
    let names = client.formats(later()).unwrap();
    assert!(before.is_some(), "a watched compositor gives a count");
    assert_eq!(client.change_count(), before, "nothing changed, so nothing moved");
    gates.change();
    assert_eq!(client.formats(later()).unwrap(), names, "the names are the same");
    assert_ne!(client.change_count(), before);
    let after = client.change_count();
    gates.change();
    assert_ne!(client.change_count(), after);
}

#[test]
fn a_compositor_that_cannot_be_watched_gives_no_count() {
    let fake = Fake { watch: Mutex::new(None) };
    let mut client = Wayland::over(Asking::new(Arc::new(fake)), later()).expect("the compositor answers");
    assert_eq!(client.change_count(), None);
}

#[test]
fn a_watch_that_ends_gives_no_count() {
    let (mut client, gates) = client();
    gates.tell.send(false).unwrap();
    gates.gone.recv_timeout(GUARD).expect("the watch is let go");
    // The thread marks the end before it lets the watch go.
    assert_eq!(client.change_count(), None);
}

#[test]
fn a_client_that_is_dropped_stops_its_watch() {
    let (client, gates) = client();
    drop(client);
    gates.gone.recv_timeout(GUARD).expect("the watch is let go");
}

#[test]
fn a_watch_that_never_says_the_selection_does_not_hold_the_opening() {
    let (fake, gates) = compositor(false);
    let mut client = Wayland::over(Asking::new(fake), Instant::now() + Duration::from_secs(3)).expect("the compositor answers");
    assert_eq!(client.change_count(), None);
    gates.waited();
}
