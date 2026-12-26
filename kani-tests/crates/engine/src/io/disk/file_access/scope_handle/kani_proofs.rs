//! Kani proofs of the scope that carried work runs in ([`ScopeHandle::run_beneath`] and [`ScopeHandle::run_replay`]), for every scope of the handle, of the thread and of the process.
//!
//! The thread's scope is a thread-local whose value has a destructor, which Kani does not compile (`docs/proofs.md`, "Traps"). So the three functions that touch it, `with_scope`, `current` and
//! `is_automation`, have stand-ins here that keep the scope as a number ([`THREAD`], [`PROCESS`]), and `is_marked_process` has one that reads [`PROCESS`]. What is proved is the choice the two
//! functions make from what those four say; the unit tests hold the four themselves.
//!
//! The law is the one the folders are granted by (`docs/mcp.md`, "Keeping files to the folders you grant"): what a request may reach is never more than it might when it asked, and a card is never
//! answered under fewer limits than the frame that answers it.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use super::super::{Access, AutomationRoots, Root};
use super::{Scope, ScopeHandle};

/// No word on whose work it is: a thread is then what its process is.
const UNTOLD: u8 = 0;
/// The person's work.
const PERSON: u8 = 1;
/// A program's, with no folders to keep it to.
const PROGRAM: u8 = 2;
/// A program's that is kept to folders, and one that is kept to others.
const KEPT: u8 = 3;
const KEPT_ELSEWHERE: u8 = 4;

thread_local! {
    /// The scope of the thread.
    static THREAD: Cell<u8> = const { Cell::new(UNTOLD) };
    /// What the process was marked as, [`UNTOLD`] when it was not.
    static PROCESS: Cell<u8> = const { Cell::new(UNTOLD) };
}

/// Whose work a thread of scope `thread` does, with the limits it is under.
fn of_a_thread(thread: u8) -> u8 {
    match (thread, PROCESS.get()) {
        (UNTOLD, UNTOLD) => PERSON,
        (UNTOLD, process) => process,
        (told, _) => told,
    }
}

/// Whose work this thread does now.
fn in_force() -> u8 {
    of_a_thread(THREAD.get())
}

/// How tight a scope is: the person's has no limits, a program's may not reach the network, and one that is kept to folders reaches nothing else. Two sets of folders are not compared.
fn limits(scope: u8) -> u8 {
    scope.saturating_sub(PERSON).min(2)
}

/// In place of `Root::open`, which asks the file system: a folder with no name.
#[expect(dead_code, reason = "the stub's stand-in for `Root::open`: only `kani::stub` names it")]
fn a_folder(_: &Path, _: Access) -> Result<Root, String> {
    Ok(Root { resolved: PathBuf::new(), given: PathBuf::new(), shown: String::new() })
}

/// The folders of a scope. The two sets are told apart by the kind of access that has a folder.
fn folders(scope: u8) -> Option<Arc<AutomationRoots>> {
    let folder = [Path::new("")];
    match scope {
        KEPT => AutomationRoots::new(&folder, &[]).ok().flatten(),
        KEPT_ELSEWHERE => AutomationRoots::new(&[], &folder).ok().flatten(),
        _ => None,
    }
}

/// The handle that carries `scope`.
fn carrying(scope: u8) -> ScopeHandle {
    ScopeHandle(match scope {
        UNTOLD => None,
        PERSON => Some(Scope::Unconfined),
        _ => Some(Scope::Automation(folders(scope))),
    })
}

/// In place of `with_scope`: the thread has `scope` while `f` runs, and then what it had.
#[expect(dead_code, reason = "the stub's stand-in for `with_scope`: only `kani::stub` names it")]
fn with_scope_told<T>(scope: Option<Scope>, f: impl FnOnce() -> T) -> T {
    let told = match &scope {
        None => UNTOLD,
        Some(Scope::Unconfined) => PERSON,
        Some(Scope::Automation(None)) => PROGRAM,
        Some(Scope::Automation(Some(folders))) if folders.read.is_empty() => KEPT_ELSEWHERE,
        Some(Scope::Automation(Some(_))) => KEPT,
    };
    let before = THREAD.replace(told);
    let done = f();
    THREAD.set(before);
    done
}

/// In place of `current`: the folders this thread is kept to.
#[expect(dead_code, reason = "the stub's stand-in for `current`: only `kani::stub` names it")]
fn current_told() -> Option<Arc<AutomationRoots>> {
    folders(in_force())
}

/// In place of `is_automation`.
#[expect(dead_code, reason = "the stub's stand-in for `is_automation`: only `kani::stub` names it")]
fn is_automation_told() -> bool {
    in_force() != PERSON
}

/// In place of `is_marked_process`.
#[expect(dead_code, reason = "the stub's stand-in for `is_marked_process`: only `kani::stub` names it")]
fn is_marked_process_told() -> bool {
    PROCESS.get() != UNTOLD
}

/// Any of the scopes from `least` on.
fn any_scope(least: u8) -> u8 {
    let scope: u8 = kani::any();
    // The numbers above are all the scopes there are.
    kani::assume(scope >= least && scope <= KEPT_ELSEWHERE);
    scope
}

/// Puts the thread and the process in any scopes, and → a scope to carry. A process is marked as a program's or not at all.
fn any_state() -> u8 {
    let process = any_scope(UNTOLD);
    kani::assume(process != PERSON);
    PROCESS.set(process);
    THREAD.set(any_scope(UNTOLD));
    any_scope(UNTOLD)
}

/// [`ScopeHandle::run_beneath`] of work that a request asked for: never under fewer limits than the thread is, and folders in force stay the ones in force; never under fewer limits than the request
/// was, with its folders wherever the thread has none. Where both have folders the thread's stand, so a set that differs is not joined with them.
#[kani::proof]
#[kani::unwind(4)]
#[kani::stub(crate::io::disk::file_access::with_scope, with_scope_told)]
#[kani::stub(crate::io::disk::file_access::current, current_told)]
#[kani::stub(crate::io::disk::file_access::is_automation, is_automation_told)]
#[kani::stub(crate::io::disk::file_access::Root::open, a_folder)]
fn a_card_of_a_request_is_never_answered_under_fewer_limits_than_the_request_or_the_frame() {
    let carried = any_state();
    kani::assume(carried >= PROGRAM); // The other half is the next harness.
    let frame = in_force();
    let ran = carrying(carried).run_beneath(in_force);
    assert!(limits(ran) >= limits(frame) && limits(ran) >= limits(carried));
    assert!(ran == if frame >= KEPT { frame } else { carried });
    kani::cover!((carried == KEPT) & (frame == PERSON), "a request's card that the person answers");
    kani::cover!((carried == KEPT) & (frame == PROGRAM) & (ran == KEPT), "folders are tighter than none");
    kani::cover!((carried == KEPT) & (frame == KEPT_ELSEWHERE), "two sets of folders");
}

/// [`ScopeHandle::run_beneath`] of the person's work, or of work that is told nothing: the frame that answers is what counts, but that a handle told nothing has the limits of its process.
#[kani::proof]
#[kani::unwind(4)]
#[kani::stub(crate::io::disk::file_access::with_scope, with_scope_told)]
#[kani::stub(crate::io::disk::file_access::current, current_told)]
#[kani::stub(crate::io::disk::file_access::is_automation, is_automation_told)]
#[kani::stub(crate::io::disk::file_access::Root::open, a_folder)]
fn a_card_of_the_person_is_answered_under_the_limits_of_the_frame_that_answers_it() {
    let carried = any_state();
    kani::assume(carried < PROGRAM); // The other half is the harness before.
    let frame = in_force();
    let ran = carrying(carried).run_beneath(in_force);
    assert!(limits(ran) >= limits(frame));
    assert!(ran == if frame == PERSON { of_a_thread(carried) } else { frame });
    kani::cover!((carried == PERSON) & (frame == KEPT), "the person's card that a request answers");
    kani::cover!((carried == UNTOLD) & (frame == PERSON) & (ran == KEPT), "told nothing, in a process that is kept to folders");
}

/// [`ScopeHandle::run_replay`]: work that a request started is repeated in exactly the scope it carries, whatever the thread and the process are. A handle that was told nothing has the scope of
/// its process when that is marked: it does not say whose work it was, so it gets no more than the process has. Any other work is repeated as the person's.
#[kani::proof]
#[kani::unwind(4)]
#[kani::stub(crate::io::disk::file_access::with_scope, with_scope_told)]
#[kani::stub(crate::io::disk::file_access::is_marked_process, is_marked_process_told)]
#[kani::stub(crate::io::disk::file_access::Root::open, a_folder)]
fn repeated_work_has_the_scope_of_its_request_or_marked_process_and_else_the_persons() {
    let carried = any_state();
    let thread = in_force();
    let ran = carrying(carried).run_replay(in_force);
    let expected = match carried {
        UNTOLD => of_a_thread(UNTOLD),
        PERSON => PERSON,
        _ => carried,
    };
    assert!(ran == expected);
    assert!(in_force() == thread);
    kani::cover!((carried == UNTOLD) & (ran == KEPT), "told nothing, in a process that is kept to folders");
    kani::cover!((ran == KEPT) & (thread == PERSON), "a request's work repeated for the person");
    kani::cover!((ran == KEPT) & (thread == KEPT_ELSEWHERE), "a request's work repeated under other folders");
    kani::cover!((ran == PERSON) & (thread == KEPT), "the person's work repeated inside a request");
}
