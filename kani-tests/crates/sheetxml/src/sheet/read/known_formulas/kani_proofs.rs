//! Kani proof of what the table of the formulas notes for each of them ([`charged`]).

use super::*;

/// **What the table says that a formula was charged, the cell that said it first has paid**, beside all else that the cell holds: for every formula that the table takes, with as many nodes as a text of its
/// length can have, and whatever else is charged with its text. It is what was paid for it to the byte: the three prices are whole eighths, and none is rounded.
#[kani::proof]
fn what_is_noted_of_a_formula_was_paid_by_the_cell_that_said_it_first() {
    let (len, nodes): (usize, usize) = (kani::any(), kani::any());
    // Its reason: the table takes no longer formula ([`KnownFormulas::takes`]).
    kani::assume(len <= KNOWN_LONGEST);
    // Its reason: a formula has no more nodes than its text has bytes, and one that is empty has one (`SheetReader::read_formula`).
    kani::assume(nodes <= len + 1);
    // The rest of what is charged with the text: the cell, its place and its value, less than 4 GB.
    let rest = u64::from(kani::any::<u32>());
    let text = price::formula_text_bytes(len);
    let paid = |beside: u64| {
        price::with_margin(beside + text)
            + price::with_margin(nodes as u64 * price::FORMULA_NODE_BYTES)
            + price::with_margin(price::FORMULA_ENTRY_BYTES)
    };
    let noted = charged(len, nodes);
    assert!(noted + rest <= paid(rest));
    assert!(paid(0) == noted);
    assert!(noted > text + nodes as u64 * price::FORMULA_NODE_BYTES + price::FORMULA_ENTRY_BYTES);
    kani::cover!((len == KNOWN_LONGEST) & (nodes == len + 1), "the longest formula, of the most nodes");
    kani::cover!((len == 1) & (nodes == 1), "a formula of one letter");
    kani::cover!(paid(rest) > noted + rest, "a margin on the rest too");
}
