//! Kani proofs of how the places of a repeated row or cell are counted: a cut element loses no place and gains none, a short row is filled up to a place and no further, and the two ways to find the element of a place, over the file's bytes
//! ([`holding`]) and over a kept element ([`holds`]), find the same one.
//!
//! **Not proved here:** that the elements are written with these counts, and that a read gives each place its words. `odg_table_any_cell` holds that over any small table.

use super::super::tags::holding;
use super::*;

/// The places under proof after those passed before: enough for two places with an element of their own, with places before, between and after them.
const PLACES: usize = 5;

/// The elements of a table or a row under proof: a first, a last and two between.
const ELEMENTS: usize = 4;

/// [`Passed`] over **every** choice of the places that need an element of their own, after any number of places passed before: the elements told so far and the places that wait stand for just the places that came, and each
/// place with an element of its own has it where it stood.
#[kani::proof]
#[kani::unwind(6)]
fn the_elements_of_a_cut_one_stand_for_each_of_its_places_once() {
    let has_own: [bool; PLACES] = kani::any();
    let start: u32 = kani::any();
    kani::assume(start <= u32::MAX - PLACES as u32); // an element stands for no more places than 32 bits count
    let (mut passed, mut told, mut came) = (Passed(start), 0_u64, u64::from(start));
    for own in has_own {
        let before = passed.next(own);
        assert!(before.is_some() == own);
        if let Some(before) = before {
            assert!(told + u64::from(before) == came);
            told = came + 1;
        }
        came += 1;
        assert!(told + u64::from(passed.0) == came);
    }
    let rest = passed.rest();
    assert!(told + u64::from(rest) == came);
    kani::cover!((told > 0) & (rest > 0), "places after the last with an element of its own");
    kani::cover!(told == 0, "no place with an element of its own");
    kani::cover!((told > 0) & (rest == 0), "the last place has an element of its own");
}

/// [`around`] for **every** element and each of its places: the places before it, the place and those after it are all the places of the element.
#[kani::proof]
fn the_places_around_one_are_all_the_others() {
    let (repeated, offset): (u32, u32) = kani::any();
    kani::assume(offset < repeated); // the place is one of the element's
    let (before, after) = around(repeated, offset);
    assert!((before == offset) & (u64::from(before) + 1 + u64::from(after) == u64::from(repeated)));
    kani::cover!((before == 0) & (after == 0), "an element for one place");
    kani::cover!((before > 0) & (after > 0), "a place in the middle");
}

/// [`lacking`] for **every** row and every place: with the cells it lacks the row ends at the place, and a row that holds the place lacks none.
#[kani::proof]
fn a_row_filled_up_to_a_place_ends_there() {
    let (held, at): (u32, u32) = kani::any();
    kani::assume(at < u32::MAX); // a table of so many places is not drawn, so no word of it changes
    let more = lacking(held, at);
    assert!(u64::from(held) + u64::from(more) == u64::from(held).max(u64::from(at) + 1));
    kani::cover!(more == 0, "a row that holds the place");
    kani::cover!((held == 0) & (more > 1), "a row with no cell");
    kani::cover!((held > 0) & (more > 0), "a row that ends before the place");
}

/// [`holding`] and a walk with [`holds`] for **every** four elements of any repeats and every place: both name the element whose places hold it, the walk with how far into the element it is, and none past the last.
#[kani::proof]
#[kani::unwind(6)]
fn both_ways_to_find_a_place_find_the_same_element() {
    let repeats: [u32; ELEMENTS] = kani::any();
    kani::assume((repeats[0] > 0) & (repeats[1] > 0) & (repeats[2] > 0) & (repeats[3] > 0)); // `count` gives 1 or more
    let sum = u64::from(repeats[0]) + u64::from(repeats[1]) + u64::from(repeats[2]) + u64::from(repeats[3]);
    kani::assume(sum <= u64::from(u32::MAX)); // a table of more places is not drawn, so no word of it changes
    let firsts = [0, repeats[0], repeats[0] + repeats[1], repeats[0] + repeats[1] + repeats[2]];
    let places = [(firsts[0], repeats[0], 0_usize), (firsts[1], repeats[1], 1), (firsts[2], repeats[2], 2), (firsts[3], repeats[3], 3)];
    let at: u32 = kani::any();
    let found = holding(&places, at).map(|&(first, _, element)| (element, first));
    let mut left = at;
    let mut walked = None;
    for (element, repeated) in repeats.into_iter().enumerate() {
        if holds(repeated, &mut left) {
            walked = Some((element, at - left));
            break;
        }
    }
    assert!(found == walked);
    if let Some((element, first)) = found {
        assert!((firsts[element] == first) & (first <= at) & (at - first < repeats[element]));
    }
    assert!(found.is_some() == (u64::from(at) < sum));
    kani::cover!(found.is_some_and(|(element, _)| element == 0), "a place of the first element");
    kani::cover!(found.is_some_and(|(element, _)| element == 3), "a place of the last one");
    kani::cover!(found.is_none(), "a place past the table");
}
