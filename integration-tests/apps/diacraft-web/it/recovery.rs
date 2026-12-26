//! The recovery copies in the browser's database: what a page keeps there, which copies go, and what two tabs see of each other's. The browser is the tests' own ([`Origin`], [`Tab`]), so nothing
//! here needs one. What Chrome does with it is what `cargo xtask web-dpr` looks at.

mod origin;
mod tab;
mod window;

use std::slice::from_ref;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;

use diacraft_browser::recovery_store::{HELD_FOR_MS, KEPT_FOR_MS, MOST_COPIES, PageRecovery, is_id};
use diacraft_ui_egui::{RecoveryStore, StoreRefusal};

use origin::{Origin, START};
use tab::Tab;

/// What a page says of a copy that another one holds.
const ELSEWHERE: &str = "This drawing is open in another tab.";

const MIB: f64 = 1_048_576.0;

/// The answer that is there by now.
fn now<T>(answer: &Receiver<T>) -> T {
    answer.try_recv().expect("the store has answered")
}

/// The ids that `store` offers.
fn listed(store: &PageRecovery) -> Vec<String> {
    now(&store.list()).unwrap().into_iter().map(|kept| kept.id).collect()
}

/// Writes a new copy and gives its id.
fn write(store: &PageRecovery, info: &str, bytes: &[u8]) -> String {
    let id = store.new_id();
    now(&store.write(&id, info, bytes.to_vec())).unwrap();
    id
}

/// The id of a copy that an earlier visit left.
fn earlier(number: u32) -> String {
    format!("recovery-{START}-{}", 1_000_000 + number)
}

/// Goes on with `store` after each answer that `tab` holds back, until there is none.
fn settle(tab: &Tab, store: &PageRecovery) {
    while tab.give_one() {
        store.advance();
    }
}

#[test]
fn a_copy_comes_back_whole_in_the_next_visit() {
    let origin = Origin::new();
    let (tab, store) = Tab::of(&origin);
    let id = write(&store, "first", b"one");
    assert!(is_id(&id), "{id}");
    origin.pass(5_000.0);
    now(&store.write(&id, "second", b"three".to_vec())).unwrap();
    assert_eq!(origin.copy(&id), ("second".to_owned(), 5.0, START + 5_000.0, b"three".to_vec()), "it is written over");
    assert_eq!(listed(&store), Vec::<String>::new(), "its own page has it open");
    drop((tab, store));

    let (_tab, store) = Tab::of(&origin);
    let kept = now(&store.list()).unwrap();
    let [kept] = kept.as_slice() else { panic!("{} copies", kept.len()) };
    assert_eq!((kept.id.as_str(), kept.info.as_deref(), kept.bytes_long), (id.as_str(), Some("second"), 5));
    assert_eq!(now(&store.read(&id)), Ok(b"three".to_vec()));
    assert_eq!(listed(&store), Vec::<String>::new(), "it is open now");
    now(&store.discard(&id)).unwrap();
    assert_eq!(origin.keys(), Vec::<String>::new());
    now(&store.discard(&id)).unwrap();
    assert_eq!(now(&store.read(&id)), Err("This recovery copy is no longer there.".to_owned()));
}

#[test]
fn a_look_leaves_nothing_in_the_browser() {
    let origin = Origin::new();
    let (tab, store) = Tab::of(&origin);
    assert_eq!(listed(&store), Vec::<String>::new());
    store.leave(true);
    store.is_back();
    store.beat();
    assert!(origin.is_empty() && tab.locks().is_empty());
}

#[test]
fn a_copy_of_a_living_page_is_left_alone_by_the_others() {
    let origin = Origin::new();
    let (first, writer) = Tab::of(&origin);
    let id = write(&writer, "", b"one");
    let (_second, other) = Tab::of(&origin);
    assert_eq!(listed(&other), Vec::<String>::new());
    assert_eq!(now(&other.read(&id)), Err(ELSEWHERE.to_owned()));
    assert_eq!(now(&other.discard(&id)), Err(ELSEWHERE.to_owned()));
    assert_eq!(origin.keys(), from_ref(&id));
    drop((first, writer));

    // Two pages have it in their lists: the first that opens it has it.
    let (_third, third) = Tab::of(&origin);
    assert_eq!((listed(&other), listed(&third)), (vec![id.clone()], vec![id.clone()]));
    now(&third.read(&id)).unwrap();
    assert_eq!(now(&other.read(&id)), Err(ELSEWHERE.to_owned()));
    // One whose drawing did not open is let go, and every list has it again.
    third.release(&id);
    assert_eq!(listed(&other), [id]);
}

/// The other page takes the lock between the look and the claim.
#[test]
fn a_copy_that_is_opened_meanwhile_is_neither_read_nor_discarded() {
    let origin = Origin::new();
    origin.put(&earlier(1), "", b"one", 3.0, START);
    let (tab, store) = Tab::of(&origin);
    tab.hold_answers();
    let (read, discard) = (store.read(&earlier(1)), store.discard(&earlier(1)));
    for _ in 0..2 {
        assert!(tab.give_one(), "the list, for each of the two");
    }
    // The locks are asked for, and none is held.
    store.advance();
    let (_other, elsewhere) = Tab::of(&origin);
    now(&elsewhere.read(&earlier(1))).unwrap();
    settle(&tab, &store);
    assert_eq!(now(&read), Err(ELSEWHERE.to_owned()));
    assert_eq!(now(&discard), Err(ELSEWHERE.to_owned()));
    assert_eq!(origin.keys(), [earlier(1)]);
}

#[test]
fn the_oldest_copies_go_for_a_new_one() {
    let origin = Origin::new();
    for number in 0..u32::try_from(MOST_COPIES).unwrap() {
        origin.put(&earlier(number), "", b"", 0.0, START - f64::from(number));
    }
    let (tab, store) = Tab::of(&origin);
    let id = write(&store, "", b"new");
    let keys = origin.keys();
    assert_eq!(keys.len(), MOST_COPIES);
    assert!(keys.contains(&id) && !keys.contains(&earlier(31)), "the oldest went: {keys:?}");
    assert_eq!(tab.locks(), from_ref(&id), "what it took to take it away it has let go of");
    now(&store.write(&id, "", b"newer".to_vec())).unwrap();
    assert_eq!(origin.keys().len(), MOST_COPIES, "a copy that is written over needs no other room");

    let origin = Origin::new();
    for (number, mib) in [(1, 60.0), (2, 60.0), (3, 40.0)] {
        origin.put(&earlier(number), "", b"", mib * MIB, START - 10.0 + f64::from(number));
    }
    let (_tab, store) = Tab::of(&origin);
    let id = write(&store, "", b"new");
    assert_eq!(origin.keys(), [id, earlier(2), earlier(3)], "160 MiB in all");
}

/// A copy that another page has open does not go: the next oldest does.
#[test]
fn a_held_copy_does_not_go_for_a_new_one() {
    let origin = Origin::new();
    for number in 0..u32::try_from(MOST_COPIES).unwrap() {
        origin.put(&earlier(number), "", b"", 0.0, START - f64::from(number));
    }
    let (_first, reader) = Tab::of(&origin);
    now(&reader.read(&earlier(31))).unwrap();
    let (tab, store) = Tab::of(&origin);
    write(&store, "", b"new");
    let keys = origin.keys();
    assert!(keys.contains(&earlier(31)) && !keys.contains(&earlier(30)), "{keys:?}");

    // One that is opened between the look and the claim stays too, and the next oldest goes in its place.
    tab.hold_answers();
    let id = store.new_id();
    let written = store.write(&id, "", b"new".to_vec());
    for _ in 0..2 {
        assert!(tab.give_one(), "its own lock and the list");
        store.advance();
    }
    now(&reader.read(&earlier(29))).unwrap();
    settle(&tab, &store);
    now(&written).unwrap();
    let keys = origin.keys();
    assert!(keys.contains(&id) && keys.contains(&earlier(29)) && !keys.contains(&earlier(28)), "{keys:?}");
    assert_eq!(keys.len(), MOST_COPIES);
}

/// The window discards the oldest copy when the browser is full. It is not told so when open drawings alone take the room, as that copy would go for nothing.
#[test]
fn open_drawings_that_take_all_the_room_are_said_and_nothing_goes() {
    let origin = Origin::new();
    for number in 1..=3 {
        origin.put(&earlier(number), "", b"", 53.0 * MIB, START);
    }
    origin.put(&earlier(4), "", b"", 0.0, START);
    let (_first, reader) = Tab::of(&origin);
    for number in 1..=3 {
        now(&reader.read(&earlier(number))).unwrap();
    }
    let (_tab, store) = Tab::of(&origin);
    let refused = now(&store.write(&store.new_id(), "", vec![0; 2 << 20])).unwrap_err();
    assert_eq!(refused, StoreRefusal::Failed("the copies of the drawings that are open take all the room there is for them".to_owned()));
    assert_eq!(origin.keys().len(), 4);
}

#[test]
fn a_full_browser_keeps_the_copy_that_was_there() {
    let origin = Origin::with(true, 1_000);
    let (_tab, store) = Tab::of(&origin);
    let id = write(&store, "", b"one");
    assert_eq!(now(&store.write(&id, "", vec![0; 2_000])), Err(StoreRefusal::Full));
    assert_eq!(origin.copy(&id).3, b"one");
}

#[test]
fn a_drawing_past_the_most_is_refused_in_words() {
    let origin = Origin::new();
    let (tab, store) = Tab::of(&origin);
    let refused = now(&store.write(&store.new_id(), "", vec![0; (64 << 20) + 1])).unwrap_err();
    assert_eq!(refused, StoreRefusal::Failed("a recovery copy holds a drawing of at most 64 MiB".to_owned()));
    assert!(origin.is_empty() && tab.locks().is_empty());
}

#[test]
fn a_browser_that_keeps_nothing_offers_nothing_and_says_so_at_the_first_write() {
    let origin = Origin::new();
    origin.is_forbidden.store(true, Ordering::SeqCst);
    let (_tab, store) = Tab::of(&origin);
    assert_eq!(listed(&store), Vec::<String>::new());
    assert_eq!(now(&store.write(&store.new_id(), "", b"one".to_vec())), Err(StoreRefusal::Forbidden));
}

#[test]
fn a_copy_older_than_thirty_days_is_taken_away_at_the_next_visit() {
    let origin = Origin::new();
    origin.put(&earlier(1), "", b"one", 3.0, START - KEPT_FOR_MS);
    origin.put(&earlier(2), "", b"two", 3.0, START - KEPT_FOR_MS - 1_000.0);
    origin.put("another program's", "", b"three", 5.0, 0.0);
    let (tab, store) = Tab::of(&origin);
    assert_eq!(listed(&store), [earlier(1)]);
    assert_eq!(origin.keys(), ["another program's".to_owned(), earlier(1)], "what is no copy of ours is left alone");
    assert!(tab.locks().is_empty());
}

/// An old copy that another page has open stays.
#[test]
fn an_old_copy_that_is_open_stays() {
    let origin = Origin::new();
    origin.put(&earlier(1), "", b"one", 3.0, START - KEPT_FOR_MS);
    let (_first, reader) = Tab::of(&origin);
    now(&reader.read(&earlier(1))).unwrap();
    origin.pass(1_000.0);
    let (_second, store) = Tab::of(&origin);
    assert_eq!(listed(&store), Vec::<String>::new());
    assert_eq!(origin.keys(), [earlier(1)]);
}

/// Don't Save, and the page ends before the database has taken the copy away.
#[test]
fn a_retired_copy_is_never_offered_again() {
    let origin = Origin::new();
    let (tab, store) = Tab::of(&origin);
    let (id, other) = (write(&store, "", b"one"), write(&store, "", b"two"));
    store.retire(&id);
    assert_eq!(origin.gone(), from_ref(&id));
    assert_eq!(origin.keys().len(), 2);
    drop((tab, store));

    let (tab, store) = Tab::of(&origin);
    assert_eq!(listed(&store), from_ref(&other));
    assert_eq!((origin.keys(), origin.gone()), (vec![other], Vec::new()), "it is taken away, and its id is forgotten");
    assert!(tab.locks().is_empty());
}

#[test]
fn an_id_is_forgotten_when_its_copy_is_gone() {
    let origin = Origin::new();
    let (_tab, store) = Tab::of(&origin);
    let id = write(&store, "", b"one");
    store.retire(&id);
    now(&store.discard(&id)).unwrap();
    assert!(origin.gone().is_empty() && origin.keys().is_empty());
    // One whose copy never came is forgotten by the next list.
    store.retire(&store.new_id());
    assert_eq!(origin.gone().len(), 1);
    assert_eq!(listed(&store), Vec::<String>::new());
    assert!(origin.gone().is_empty());
}

/// A page that is hidden or left waits for no answer: the copy on its way is handed to the database at once.
#[test]
fn a_page_that_is_left_hands_its_copy_over_at_once() {
    let origin = Origin::new();
    origin.put(&earlier(1), "", b"", 0.0, START);
    let (tab, store) = Tab::of(&origin);
    tab.hold_answers();
    let id = store.new_id();
    let written = store.write(&id, "", b"one".to_vec());
    assert_eq!(tab.changes.load(Ordering::SeqCst), 0, "it looks first");
    store.leave(true);
    assert!(store.leaving());
    assert_eq!(origin.copy(&id).3, b"one");
    let again = store.write(&id, "", b"two".to_vec());
    assert_eq!(origin.copy(&id).3, b"two");
    settle(&tab, &store);
    assert_eq!((now(&written), now(&again)), (Ok(()), Ok(())));
    assert_eq!(tab.changes.load(Ordering::SeqCst), 2, "each is handed over once");
    store.leave(false);
    assert!(!store.leaving());
}

/// A copy that is let go while it is on its way does not come after all.
#[test]
fn a_discard_takes_away_what_the_write_before_it_brings() {
    for given in 0..5 {
        let origin = Origin::new();
        origin.put(&earlier(1), "", b"", 0.0, START);
        let (tab, store) = Tab::of(&origin);
        tab.hold_answers();
        let id = store.new_id();
        let written = store.write(&id, "", b"one".to_vec());
        for _ in 0..given {
            tab.give_one();
            store.advance();
        }
        let discarded = store.discard(&id);
        settle(&tab, &store);
        assert_eq!((now(&written), now(&discarded)), (Ok(()), Ok(())), "{given}");
        assert_eq!(origin.keys(), [earlier(1)], "{given}");
        assert!(tab.locks().is_empty() && tab.shown.lock().unwrap().is_none(), "{given}");
    }
}

/// In a browser without locks the time beside a copy says whether a page holds it.
#[test]
fn without_locks_the_time_beside_a_copy_holds_it() {
    let origin = Origin::with(false, usize::MAX);
    let (_first, writer) = Tab::of(&origin);
    let id = write(&writer, "words", b"one");
    let (_second, other) = Tab::of(&origin);
    origin.pass(HELD_FOR_MS - 1.0);
    assert_eq!(listed(&other), Vec::<String>::new());
    assert_eq!(now(&other.read(&id)), Err(ELSEWHERE.to_owned()));
    writer.beat();
    assert_eq!(origin.copy(&id), ("words".to_owned(), 3.0, START + HELD_FOR_MS - 1.0, b"one".to_vec()), "the time alone is new");
    origin.pass(HELD_FOR_MS - 1.0);
    assert_eq!(listed(&other), Vec::<String>::new());
    origin.pass(1.0);
    assert_eq!(listed(&other), from_ref(&id), "three minutes after the last beat its page has ended");

    // The page that opens it holds it by the time, and one that lets go of it puts the time back.
    let before = origin.copy(&id).2;
    let (_third, third) = Tab::of(&origin);
    now(&other.read(&id)).unwrap();
    assert_eq!(listed(&third), Vec::<String>::new());
    other.release(&id);
    assert_eq!(origin.copy(&id).2, before);
    assert_eq!(listed(&third), [id]);
}

/// A beat puts back no copy that is gone.
#[test]
fn a_beat_makes_no_copy() {
    let origin = Origin::with(false, usize::MAX);
    let (_tab, store) = Tab::of(&origin);
    let id = write(&store, "", b"one");
    origin.pass(HELD_FOR_MS);
    let (_other, other) = Tab::of(&origin);
    now(&other.discard(&id)).unwrap();
    store.beat();
    assert_eq!(origin.keys(), Vec::<String>::new());
}

/// A page that the browser had put aside, and shows again, keeps its copies, takes again those that nobody holds, and leaves those that another page has opened meanwhile.
#[test]
fn a_page_that_is_shown_again_takes_its_copies_again() {
    let origin = Origin::new();
    let (tab, store) = Tab::of(&origin);
    let (mine, theirs) = (write(&store, "", b"mine"), write(&store, "", b"theirs"));
    let both = tab.locks();
    store.is_back();
    assert_eq!(tab.locks(), both, "nothing was lost");
    tab.lose_locks();
    let (_other, other) = Tab::of(&origin);
    now(&other.read(&theirs)).unwrap();
    store.is_back();
    assert_eq!(tab.locks(), from_ref(&mine));
    now(&store.write(&mine, "", b"mine 2".to_vec())).unwrap();
    now(&store.write(&theirs, "", b"mine 3".to_vec())).unwrap();
    assert_eq!(origin.copy(&theirs).3, b"theirs", "the other page's copy is as it was");
    let keys = origin.keys();
    assert_eq!(keys.len(), 3);
    let new = keys.iter().find(|key| **key != mine && **key != theirs).unwrap();
    assert_eq!(origin.copy(new).3, b"mine 3");
    // The window knows it by the first id all the while.
    store.retire(&theirs);
    assert_eq!(origin.gone(), from_ref(new));
    now(&store.discard(&theirs)).unwrap();
    assert_eq!(origin.keys().len(), 2);
    assert!(origin.keys().contains(&theirs));
}

/// The time of the newest copy is for the card of a stopped program.
#[test]
fn the_page_says_when_its_newest_copy_was_written() {
    let origin = Origin::new();
    let (tab, store) = Tab::of(&origin);
    let shown = |tab: &Arc<Tab>| *tab.shown.lock().unwrap();
    let first = write(&store, "", b"one");
    assert_eq!(shown(&tab), Some(START));
    origin.pass(60_000.0);
    let second = write(&store, "", b"two");
    assert_eq!(shown(&tab), Some(START + 60_000.0));
    now(&store.discard(&second)).unwrap();
    assert_eq!(shown(&tab), Some(START));
    now(&store.discard(&first)).unwrap();
    assert_eq!(shown(&tab), None);
}
