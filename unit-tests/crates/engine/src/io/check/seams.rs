//! Seams of the check after a save that the tests reach: a tamper planted in the drawing read back, and the check of an `.odg` in parts.

use std::cell::Cell;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList};
use diacraft_odg::{Limits, PageRoll, ShapesPart};

use super::compare::InParts;
use super::odg::{Asked, BY_THE_ROOM};
use super::{CHECKS_BY, Outcome, Rewritten, TAMPER, tampered, unread};

thread_local! {
    /// The most bytes of a part, for [`with_parts_of`].
    static MOST_BYTES: Cell<u64> = const { Cell::new(1) };
}

/// Runs `run` with `tamper` applied to the drawing every check in this thread reads back, so that a test can plant a loss in any class and see the save name it. It works in the calling
/// thread only.
pub fn with_tamper<R>(tamper: impl FnMut(&mut Document) + 'static, run: impl FnOnce() -> R) -> R {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            TAMPER.with(|slot| *slot.borrow_mut() = None);
        }
    }
    TAMPER.with(|slot| *slot.borrow_mut() = Some(Box::new(tamper)));
    let _reset = Reset;
    run()
}

/// Runs `run` with every `.odg` that a save in this thread wrote checked in parts of `most_bytes`, one shape at the least, whatever room there is. **Each is checked whole as well, and the two must say
/// the same.** It works in the calling thread only.
pub fn with_parts_of<R>(most_bytes: u64, run: impl FnOnce() -> R) -> R {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            CHECKS_BY.set(BY_THE_ROOM);
        }
    }
    MOST_BYTES.set(most_bytes);
    CHECKS_BY.set(in_parts_as_whole);
    let _reset = Reset;
    run()
}

/// What the check of `bytes` in parts says, which must be what the check of the whole file says.
fn in_parts_as_whole(asked: &Asked<'_>, bytes: &[u8], room: u64) -> (Outcome, Rewritten) {
    let limits = Limits { threads: 1, ..Limits::default() };
    let Ok((read, _)) = crate::odgfile::read_odg(bytes, &limits) else { return asked.by_the_room(bytes, room) };
    let (whole, in_parts) = match tampered(&read) {
        Some(changed) => (asked.whole(&changed), cut_up(asked, &changed)),
        None => {
            let in_parts = asked.in_parts(bytes, &limits, MOST_BYTES.get());
            (asked.whole(&read), in_parts.unwrap_or_else(|e| (unread(e.class()), Rewritten::default())))
        }
    };
    assert_eq!(in_parts, whole, "the check in parts says what the check of the whole file does");
    in_parts
}

/// The check of `file`, a drawing that a test changed after the read, a shape at a time.
fn cut_up(asked: &Asked<'_>, file: &Document) -> (Outcome, Rewritten) {
    let (bare, rolls, parts) = parts_of(file);
    let mut walk = InParts::new(asked.compared_with(&bare), &rolls);
    let _ = parts.into_iter().try_for_each(|part| walk.part(part));
    asked.of_parts(walk)
}

/// `file` as a read in parts of one shape gives it: without the shapes of its pages, with the rolls of the pages, and with the parts.
pub(crate) fn parts_of(file: &Document) -> (Document, Vec<PageRoll>, Vec<ShapesPart>) {
    let mut bare = file.clone();
    for at in 0..file.pages.len() {
        if let Some(page) = bare.pages.get_mut(at) {
            Arc::make_mut(page).shapes = ShapeList::new();
        }
    }
    let part = |page: usize, place: usize, shape: &Arc<Shape>| ShapesPart {
        page,
        places: vec![place],
        shapes: ShapeList::from_vec(vec![Arc::clone(shape)]),
    };
    let parts =
        file.pages.iter().enumerate().flat_map(|(page, held)| held.shapes.iter().enumerate().map(move |(place, shape)| part(page, place, shape)));
    (bare, file.pages.iter().map(|page| PageRoll::of_whole(&page.shapes)).collect(), parts.collect())
}

/// What the check after a save of `before` as an `.odg` says when the file holds `bytes`.
pub fn check_file(before: &Document, bytes: &[u8]) -> Outcome {
    let nothing = Default::default();
    super::check_odg(before, bytes, false, &Default::default(), (&Default::default(), &Default::default(), &nothing, &Default::default()), u64::MAX)
}
