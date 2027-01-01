//! What the reader of DiaCraft's data keeps for the shapes to come stays when the shape that said it first is let go of: the order that its cells were read in and its short words.

use crate::ext::names;
use crate::ext::payload;
use crate::limits::Limits;
use crate::read::{ITEM_BYTES, Reader};

/// The most orders and the most words that the reader keeps.
const ROOM: usize = 4_096;

/// Reads the data of a shape with `cells` and lets go of it. Gives the items that it was charged and those of them that stay.
fn read(r: &mut Reader, cells: &str) -> (u64, u64) {
    let (start, items) = (r.child_start(), r.report.work.items);
    drop(payload::decode(r, &[(names::CELLS.to_owned(), format!("<Sheet>{cells}</Sheet>"))]).unwrap());
    let charged = r.report.work.items - items;
    (charged, charged - r.let_go_since(start))
}

/// The items that stay of `shapes`, which say `cells` with a number of their own, once each was said twice; the second says nothing new.
fn stay(shapes: usize, cells: impl Fn(usize) -> String) -> Vec<u64> {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let kept = |r: &Reader| r.ext.sheets.kept_for_later_bytes();
    (0..shapes)
        .map(|number| {
            let before = kept(&r);
            let (_, stays) = read(&mut r, &cells(number));
            assert!(stays * ITEM_BYTES as u64 >= kept(&r) - before, "{stays} items stay of the shape {number}, and more bytes are kept");
            let kept_once = kept(&r);
            let (_, again) = read(&mut r, &cells(number));
            assert_eq!((again, kept(&r)), (0, kept_once), "the shape {number} is said again");
            stays
        })
        .collect()
}

#[test]
fn the_order_of_the_cells_of_the_first_shape_stays_with_the_reader() {
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    let cell = "<Cell N='TxtWidth' V='1'/>";
    let ((first, stays), (second, nothing)) = (read(&mut r, cell), read(&mut r, cell));
    assert!(first > second, "the first pays for the order: {first} and {second}");
    assert!(stays >= first - second, "{stays} of the {first} items stay, and the second is charged {second}");
    assert_eq!(nothing, 0);
}

#[test]
fn an_order_of_its_own_stays_of_every_shape_until_the_table_is_full() {
    let stays = stay(ROOM + 3, |number| format!("<Cell N='PinX' V='1'/><Cell N='Own{number}' V='1'/>"));
    assert!(stays[..ROOM].iter().all(|&items| items > 0));
    assert_eq!(stays[ROOM..], [0; 3], "an order past the table is the shape's own");
}

#[test]
fn a_short_word_stays_of_every_shape_until_the_table_is_full() {
    let stays = stay(ROOM + 3, |number| format!("<Cell N='PinX' V='1' U='W{number}'/>"));
    assert!(stays[..ROOM].iter().all(|&items| items > 0));
    assert_eq!(stays[ROOM..], [0; 3], "a word past the table is the shape's own");
    let long = stay(2, |number| format!("<Cell N='PinX' V='1' U='{number}{}'/>", "w".repeat(32)));
    assert_eq!(long[1], 0, "a long word is the cell's");
}
