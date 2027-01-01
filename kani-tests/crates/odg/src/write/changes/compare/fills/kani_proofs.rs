//! Kani proofs of the walk from a shape up the chain of its styles ([`first_of_the_chain`]).
//!
//! **Not proved here:** how a style is found by its number and what its markup holds (hash maps: traps of `docs/proofs.md`). The unit tests hold them.

use super::*;

/// How many styles the file of the proof may hold, with the numbers from 0 (the root).
const STYLES: usize = 4;

/// [`first_of_the_chain`] for **every** file of up to four styles, each with any link (to a style that is there, to one that is not, to itself) and with something to say or nothing: what is found is of the nearest style that
/// says something, whatever those above it say. A chain that goes round, or that leads to a style that is not there, gives nothing. Each style looked at is one step, 64 at the most.
#[kani::proof]
#[kani::unwind(66)] // The walk looks at 64 styles.
fn the_nearest_style_that_says_something_is_found_and_a_ring_ends() {
    let is_there: [bool; STYLES] = kani::any();
    let links: [Option<u8>; STYLES] = kani::any();
    let says: [Option<bool>; STYLES] = kani::any();
    let first: Option<u8> = kani::any();
    let at = |id: u32| usize::try_from(id).ok().filter(|id| *id < STYLES && is_there[*id]);
    let before: u64 = kani::any();
    let mut steps = before;
    let found = first_of_the_chain(first.map(u32::from), at, |id| links[id].map(u32::from), |id| says[id], &mut steps);
    // The places of the chain, by its links alone: it ends at the root or at a style that is not there. One that has more places than there are styles goes round.
    let mut chain = [None; STYLES];
    let mut next = Some(first.unwrap_or(0));
    for place in &mut chain {
        *place = next.map(usize::from).filter(|id| *id < STYLES && is_there[*id]);
        next = place.filter(|id| *id != 0).map(|id| links[id].unwrap_or(0));
    }
    let nearest = chain.iter().position(|id| id.is_some_and(|id| says[id].is_some()));
    assert!(found == nearest.and_then(|at| chain[at]).and_then(|id| says[id]));
    let looked_at = steps - before;
    assert!((looked_at >= 1) | (before == u64::MAX));
    assert!(looked_at <= 64);
    if let Some(at) = nearest {
        assert!(looked_at <= at as u64 + 1);
    }
    kani::cover!(nearest == Some(3), "found at the last of four");
    kani::cover!((nearest == Some(0)) & (first == Some(2)), "found at the first");
    kani::cover!(found.is_none() & (looked_at == 64), "a chain that goes round");
    kani::cover!(found.is_none() & (looked_at == 1) & (first == Some(9)), "a link to no style");
    kani::cover!(found.is_none() & (first == Some(3)) & (chain[3] == Some(0)), "a chain that says nothing up to the root");
}
