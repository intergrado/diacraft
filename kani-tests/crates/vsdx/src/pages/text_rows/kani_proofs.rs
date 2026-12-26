//! Kani proofs of which rows of letters, paragraphs and tabs a save takes out of a drawing (in `docs/commands/file.md`):
//! who keeps a row of a master ([`keeper_of`]), the fate of a row on a page ([`fate_of`]), when a mark goes ([`loses_its_mark`]), what the file saved into says of a row
//! ([`stays_as_filed`]), the row that always stays ([`is_past_the_first`]) and the limits ([`takes`]).
//!
//! The rows of a drawing are decided one by one, so a proof has **one row**: of any number, of one section, of a master shape and of two shapes on pages that stand for it. Two are enough: a master's
//! row is kept by any one of them, and each is written from its own words and the master's row alone. The harness puts the answers of the shipped functions together in the order of the walk
//! (the words of every shape, the masters, the pages). That the walk asks them so is held by the tests of the writer.
//!
//! **Not proved here:** the walk itself, whose rows are in sets and whose shapes are in hash maps, and with it three things that are facts of a shape here: that a formula names a row of the section
//! (`Walk::asked_by`; a formula of another shape does not count), that the looks end at the shape, and that the page is one that a save passes over.

use std::cell::Cell;

use super::{Fate, Keeper, fate_of, is_past_the_first, keeper_of, loses_its_mark, stays_as_filed, takes};

/// The row as one shape has it.
#[derive(Clone, Copy, PartialEq)]
struct Has {
    /// The shape holds the row itself.
    own: bool,
    /// The shape says that its master's row is deleted.
    deletes: bool,
}

/// What the file saved into holds of the shape, where it holds the shape: the row, and what its own words say of it.
#[derive(Clone, Copy)]
struct Filed {
    has: Has,
    words: Option<bool>,
}

/// A shape, with what its own words say of the row: `None` for a shape with no words of its own.
#[derive(Clone, Copy)]
struct Drawn {
    has: Has,
    words: Option<bool>,
    filed: Option<Filed>,
    /// A formula of the shape names a row of the section by its number.
    asks: bool,
    /// The save does not come to change the shape: the looks end at it, or its page is as the file holds it.
    passed_over: bool,
}

/// Where a word reads the row.
#[derive(Clone, Copy, PartialEq)]
enum Read {
    InTheShape,
    InTheMaster,
    Nowhere,
}

fn any_has() -> Has {
    Has { own: kani::any(), deletes: kani::any() }
}

fn any_words() -> Option<bool> {
    if kani::any() { Some(kani::any()) } else { None }
}

fn any_drawn(in_a_file: bool) -> Drawn {
    let filed = if in_a_file { Some(Filed { has: any_has(), words: any_words() }) } else { None };
    Drawn { has: any_has(), words: any_words(), filed, asks: kani::any(), passed_over: kani::any() }
}

/// A shape whose section has one row of the number at most, held or deleted. A section with both is one that no program writes: they go together.
fn any_with_one_row(in_a_file: bool) -> Drawn {
    let shape = any_drawn(in_a_file);
    kani::assume(!(shape.has.own && shape.has.deletes));
    shape
}

/// A master shape, which stands for no other: there is no row for it to delete.
fn any_master(in_a_file: bool) -> Drawn {
    let mut master = any_drawn(in_a_file);
    master.has.deletes = false;
    if let Some(filed) = &mut master.filed {
        filed.has.deletes = false;
    }
    master
}

/// Whether the words that `shape` shows name the row: its own, or its master's when it has none.
fn names(shape: &Drawn, master: &Drawn) -> bool {
    shape.words.unwrap_or(master.words == Some(true))
}

/// Where a word of a shape reads the row: the shape's own first, then its master's unless the shape deletes it.
fn read(shape: Has, master: Has) -> Read {
    if shape.own {
        Read::InTheShape
    } else if master.own && !shape.deletes {
        Read::InTheMaster
    } else {
        Read::Nowhere
    }
}

/// The master shape as the file holds it, or one with nothing where the file has none.
fn master_there(master: &Drawn) -> Filed {
    master.filed.unwrap_or(Filed { has: Has { own: false, deletes: false }, words: None })
}

/// Whether the words that the shape showed in the file name the row: its own, or its master's there when it had none.
fn named_there(old: Filed, master: &Drawn) -> bool {
    old.words.unwrap_or(master_there(master).words == Some(true))
}

/// Whether the file holds the shape so that it says which of its rows stay: not one that gets its first words of its own in this save, which is written with the rows that they use.
fn is_asked_of_the_file(shape: &Drawn, old: Filed) -> bool {
    old.words.is_some() || shape.words.is_none()
}

/// Whether the row stays as the file holds it: it `stood` there so, with no words on it.
fn filed_so(shape: &Drawn, master: &Drawn, stood: impl Fn(Has) -> bool) -> bool {
    shape.filed.is_some_and(|old| is_asked_of_the_file(shape, old) && stays_as_filed(stood(old.has), named_there(old, master)))
}

/// Whether the words of a shape that stood for the master in the file named the row there: of one of the two, or of `another`, which is deleted now or stands for another master.
fn lent_there(shapes: &[Drawn; 2], another: bool) -> bool {
    let named = |shape: &Drawn| shape.filed.is_some_and(|old| old.words == Some(true));
    another | named(&shapes[0]) | named(&shapes[1])
}

/// Whether the file has the mark of the shape on a row that its master shape held there and that the words of the master did not name.
fn mark_was_so(shape: &Drawn, master: &Drawn) -> bool {
    let of_master = master_there(master);
    filed_so(shape, master, |old| old.deletes && of_master.has.own && of_master.words != Some(true))
}

/// Whether a save looks at the shape on a page, and no formula keeps its rows.
fn is_judged(shape: &Drawn, master: &Drawn) -> bool {
    !(shape.passed_over | shape.asks | master.asks)
}

/// Whether the master shape keeps all its rows, whoever names them: for a formula, or because the looks end at it.
fn keeps_all(master: &Drawn, shapes: &[Drawn; 2]) -> bool {
    master.passed_over | master.asks | shapes[0].asks | shapes[1].asks
}

/// The row `ix` as a save writes it: of the master, whose row the words of its shapes named in the file as `lent_there` says, then of each of the two shapes that stand for it.
fn saved(ix: u32, master: &Drawn, shapes: &[Drawn; 2], lent_there: bool) -> (Has, [Has; 2]) {
    if !is_past_the_first(ix) {
        return (master.has, [shapes[0].has, shapes[1].has]);
    }
    let lent = (shapes[0].words == Some(true)) | (shapes[1].words == Some(true));
    let keeper = keeper_of(master.words == Some(true), lent);
    let stays = keeper != Keeper::Nobody || keeps_all(master, shapes) || filed_so(master, master, |old| old.own && !lent_there);
    let written = Has { own: master.has.own && stays, deletes: false };
    let on_a_page = |shape: &Drawn| {
        if !is_judged(shape, master) {
            return shape.has;
        }
        let named = names(shape, master);
        let spare = written.own && keeper != Keeper::ItsWords;
        let lost = shape.has.deletes && loses_its_mark(named, spare) && !mark_was_so(shape, master);
        let of_master = master.has.own && keeper == Keeper::ItsWords && !shape.has.deletes;
        let fate = fate_of(named, of_master);
        if fate == Fate::Deleted && !filed_so(shape, master, |old| !old.deletes && master_there(master).has.own) {
            Has { own: false, deletes: true }
        } else if lost || (fate != Fate::Stays && shape.has.own && !filed_so(shape, master, |old| old.own)) {
            // All that the section has of the number goes.
            Has { own: false, deletes: false }
        } else {
            shape.has
        }
    };
    (written, [on_a_page(&shapes[0]), on_a_page(&shapes[1])])
}

/// **No format that words show is lost.** Whatever a drawing and the file saved into hold, words that name a row read it after the save where they read it before: the words of the shape, those it
/// shows of its master, and those of the master itself, whose row another shape may be the only one to name. A shape whose words name the row keeps its mark, too: without it they would take the look
/// of the master's row. The first row is as it was in every shape, named or not.
#[kani::proof]
#[kani::unwind(3)]
fn a_row_that_words_name_is_read_after_a_save_where_it_was_before_and_the_first_row_always() {
    let ix: u32 = kani::any();
    let filed: bool = kani::any();
    let master = any_master(filed);
    let shapes = [any_drawn(filed), any_drawn(filed)];
    let lent_there = lent_there(&shapes, kani::any());
    let (of_master, on_pages) = saved(ix, &master, &shapes, lent_there);
    if master.words == Some(true) || ix == 0 {
        assert!(of_master == master.has);
    }
    let mut at = 0;
    while at < 2 {
        if names(&shapes[at], &master) || ix == 0 {
            assert!(read(on_pages[at], of_master) == read(shapes[at].has, master.has));
            assert!(on_pages[at] == shapes[at].has);
        }
        at += 1;
    }
    let only_lent = (master.words != Some(true)) & (shapes[0].words == Some(true)) & (shapes[1].words != Some(true));
    kani::cover!(
        (ix > 0) & only_lent & master.has.own & !shapes[0].has.own & of_master.own,
        "a row of a master that only the words of one shape name"
    );
    kani::cover!(
        (ix > 0) & only_lent & of_master.own & on_pages[0].deletes & is_judged(&shapes[0], &master),
        "a mark on a row that the words of the shape name"
    );
    kani::cover!(
        (ix > 0) & on_pages[1].deletes & !shapes[1].has.deletes & names(&shapes[0], &master),
        "a row that one shape shows, marked in the shape beside it"
    );
    kani::cover!((ix > 0) & master.has.own & !of_master.own, "a row goes from a master");
    kani::cover!((ix > 0) & shapes[0].has.own & !on_pages[0].own & !on_pages[0].deletes, "a row goes from a shape");
    kani::cover!((ix == 0) & master.has.own, "the first row");
}

/// **What is written anew has no row that no words name.** With no file to save into, no shape holds a row past the first that the words it shows do not name, and no master one that neither its words
/// nor those of a shape that stands for it name. Such a shape reads the row of its master in one case alone: the master keeps it for another, and its own words do not name it. Left out are a shape
/// that the looks end at and one with a formula that names a row, its own or its master's. A master keeps its rows for both, and for the formula of a shape that stands for it.
#[kani::proof]
#[kani::unwind(3)]
fn a_row_past_the_first_that_no_words_name_is_in_no_shape_of_a_drawing_written_anew() {
    let ix: u32 = kani::any();
    kani::assume(ix > 0); // the first row stays, named or not: the proof above
    let master = any_master(false);
    let shapes = [any_with_one_row(false), any_with_one_row(false)];
    let (of_master, on_pages) = saved(ix, &master, &shapes, false);
    let its_own_name_it = master.words == Some(true);
    let kept = keeps_all(&master, &shapes);
    let mut at = 0;
    while at < 2 {
        if is_judged(&shapes[at], &master) && !names(&shapes[at], &master) {
            assert!(!on_pages[at].own);
            let for_another = !its_own_name_it && (shapes[1 - at].words == Some(true) || kept);
            assert!(read(on_pages[at], of_master) == Read::Nowhere || for_another);
        }
        at += 1;
    }
    assert!(!of_master.own || its_own_name_it || shapes[0].words == Some(true) || shapes[1].words == Some(true) || kept);
    let nobody = !its_own_name_it & (shapes[0].words != Some(true)) & (shapes[1].words != Some(true)) & !kept;
    kani::cover!(
        nobody & master.has.own & shapes[0].has.own & is_judged(&shapes[0], &master),
        "a row that nobody names, in the master and in a shape"
    );
    let in_the_master = read(on_pages[1], of_master) == Read::InTheMaster;
    kani::cover!(!names(&shapes[1], &master) & in_the_master & is_judged(&shapes[1], &master) & !kept, "a master's row kept for the shape beside");
}

/// **A row is marked as deleted only where the words of the master name it**: the program that opens the file shows no word of a shape that deletes a row which its master holds and the
/// master's own words do not use. So the row that a master keeps for one shape is marked on no other, and **a mark that a shape has already goes** when it is of such a row, and for no other reason. Left out are
/// the shapes that a save does not change, as in the proof above, a mark on a row that the words of the shape name, and one that stood so in the file: on a row that the master held there and that its
/// words did not name there either.
#[kani::proof]
#[kani::unwind(3)]
fn no_shape_deletes_a_row_that_its_master_holds_and_the_words_of_its_master_do_not_name() {
    let ix: u32 = kani::any();
    kani::assume(ix > 0); // the first row is as it was, marked or not: the first proof
    let filed: bool = kani::any();
    let master = any_master(filed);
    let shapes = [any_with_one_row(filed), any_with_one_row(filed)];
    let lent_there = lent_there(&shapes, kani::any());
    let (of_master, on_pages) = saved(ix, &master, &shapes, lent_there);
    let its_own_name_it = master.words == Some(true);
    let mut at = 0;
    while at < 2 {
        let (before, after) = (shapes[at].has.deletes, on_pages[at].deletes);
        if after && is_judged(&shapes[at], &master) {
            assert!(its_own_name_it || !of_master.own || names(&shapes[at], &master) || mark_was_so(&shapes[at], &master));
        }
        if after && !before {
            assert!(of_master.own && its_own_name_it && shapes[at].words == Some(false));
        }
        if before && !after {
            assert!(of_master.own && !its_own_name_it && !names(&shapes[at], &master) && !mark_was_so(&shapes[at], &master));
        }
        at += 1;
    }
    let beside = (shapes[0].words == Some(true)) & (shapes[1].words == Some(false)) & of_master.own & is_judged(&shapes[1], &master);
    let marked = shapes[1].has.deletes;
    kani::cover!(beside & (master.words == Some(false)) & !marked & !on_pages[1].deletes, "a row that the master keeps for the shape beside alone");
    kani::cover!(beside & (master.words == Some(false)) & marked & !on_pages[1].deletes, "and a mark of it, which goes");
    kani::cover!(beside & (master.words == Some(true)) & !marked & on_pages[1].deletes, "one that the master's own words name");
    kani::cover!(beside & (master.words == Some(false)) & marked & on_pages[1].deletes, "a mark that stood so in the file");
    kani::cover!(marked & on_pages[1].deletes & master.has.own & !of_master.own, "a mark of a row that goes from the master");
}

/// **A row that the file held with no words on it is left as it is:** where the file has the row in the shape as the drawing does, and the words that the shape showed there did not name it, the save
/// writes it so, in a master and on a page. But for four things: a row of a master that the words of a shape of it named there may go, a shape that gets its first words of its own is written with the
/// rows they use, a mark goes as the proof above has it, and a row that came to the master, whose words name it, is marked on a shape that does not show it.
#[kani::proof]
fn a_row_that_the_file_held_with_no_words_on_it_stays_as_it_was() {
    let ix: u32 = kani::any();
    let master = any_master(true);
    let shapes = [any_with_one_row(true), any_with_one_row(true)];
    let lent_there = lent_there(&shapes, kani::any());
    let (of_master, on_pages) = saved(ix, &master, &shapes, lent_there);
    let its_own_name_it = master.words == Some(true);
    let idle_there =
        |shape: &Drawn| shape.filed.is_some_and(|old| old.has == shape.has && is_asked_of_the_file(shape, old) && !named_there(old, &master));
    let came = of_master.own & its_own_name_it & !master_there(&master).has.own;
    let as_it_was = |shape: &Drawn, now: Has| {
        let mark_goes = shape.has.deletes && of_master.own && !its_own_name_it && !mark_was_so(shape, &master);
        now == shape.has || (came && now == Has { own: false, deletes: true }) || (mark_goes && now == Has { own: false, deletes: false })
    };
    if idle_there(&master) && !lent_there {
        assert!(of_master == master.has);
    }
    if idle_there(&shapes[0]) {
        assert!(as_it_was(&shapes[0], on_pages[0]));
    }
    if idle_there(&shapes[1]) {
        assert!(as_it_was(&shapes[1], on_pages[1]));
    }
    let unnamed = (shapes[0].words == Some(false)) & (ix > 0) & is_judged(&shapes[0], &master);
    kani::cover!(unnamed & idle_there(&shapes[0]) & shapes[0].has.own & on_pages[0].own, "a row that the file held so");
    kani::cover!(unnamed & idle_there(&shapes[0]) & shapes[0].has.deletes & !on_pages[0].deletes, "a mark that the file held, which goes");
    kani::cover!(unnamed & !idle_there(&shapes[0]) & shapes[0].has.own & !on_pages[0].own, "a row whose words were typed over");
}

/// **A save into a file leaves no more unused rows than the file has:** a row past the first that the words a shape shows do not name is written in it only where the file holds it there, with no
/// words on it: those of its master where the shape had none of its own, and those of its shapes for a row of a master. Left out are the shapes that a save does not change.
#[kani::proof]
#[kani::unwind(3)]
fn a_row_that_no_words_name_is_written_into_a_file_only_where_it_stood_so_there() {
    let ix: u32 = kani::any();
    kani::assume(ix > 0); // the first row stays, named or not: the first proof
    let master = any_master(true);
    let shapes = [any_with_one_row(true), any_with_one_row(true)];
    let lent_there = lent_there(&shapes, kani::any());
    let (of_master, on_pages) = saved(ix, &master, &shapes, lent_there);
    let stood = |shape: &Drawn| shape.filed.is_some_and(|old| old.has.own && !named_there(old, &master));
    let mut at = 0;
    while at < 2 {
        if is_judged(&shapes[at], &master) && on_pages[at].own && !names(&shapes[at], &master) {
            assert!(stood(&shapes[at]));
        }
        at += 1;
    }
    let lent = (shapes[0].words == Some(true)) | (shapes[1].words == Some(true));
    if of_master.own && master.words != Some(true) && !lent && !keeps_all(&master, &shapes) {
        assert!(master_there(&master).has.own && master_there(&master).words != Some(true) && !lent_there);
    }
    let shows_its_masters = shapes[0].words.is_none() & shapes[0].filed.is_some_and(|old| old.has.own && old.words.is_none());
    let unmarked = shapes[0].filed.is_some_and(|old| !old.has.own & !old.has.deletes) & master_there(&master).has.own;
    let one_format = (master.words == Some(true)) & (shapes[0].words == Some(false)) & is_judged(&shapes[0], &master);
    kani::cover!(
        one_format & unmarked & shapes[0].has.own & (on_pages[0] == Has { own: false, deletes: false }),
        "a new row that no words use, in a shape that the file has without a mark"
    );
    let typed_over = (master.words == Some(false)) & (master_there(&master).words == Some(true));
    kani::cover!(shows_its_masters & typed_over & shapes[0].has.own & !on_pages[0].own, "a row that only the words of the master used");
    let idle = (master.words != Some(true)) & (master_there(&master).words != Some(true)) & master_there(&master).has.own;
    kani::cover!(idle & lent_there & !lent & master.has.own & !of_master.own, "a row of a master that only the words of its shapes used");
    kani::cover!(idle & !lent_there & !lent & of_master.own & !keeps_all(&master, &shapes), "and one that no words used, which stays");
}

/// **The limits:** what a shape asks for is taken whole or not at all, and all that shapes are given is never more than the limit, for any limit and any three requests, one after another (a third
/// meets what a refusal between two others leaves).
#[kani::proof]
#[kani::unwind(4)]
fn a_request_is_met_whole_or_not_at_all_and_never_past_the_limit() {
    let most: usize = kani::any();
    let wanted: [usize; 3] = kani::any();
    let left = Cell::new(most);
    let mut given: u128 = 0;
    let mut refused = false;
    for asked in wanted {
        let before = left.get();
        if takes(&left, asked) {
            given += asked as u128;
        } else {
            assert!(asked > before && left.get() == before);
            refused = true;
        }
        assert!(given + left.get() as u128 == most as u128);
    }
    kani::cover!(refused & (given == most as u128) & (most > 0), "a request refused, and the limit used to its end");
}
