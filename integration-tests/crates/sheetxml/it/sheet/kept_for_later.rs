//! **What a reader keeps for the sheets to come was paid for by the sheets that said it first, and is no less than what stays in memory when they are gone**: the formulas, the orders that cells were
//! read in and the short words.

use diacraft_container::xml::El;
use diacraft_sheetxml::{Cx, Scope, SheetReader, Warnings};
use stats_alloc::Region;

use super::known_formulas::holding;
use crate::{BIG, Main, parse};

/// The most orders and the most words that a reader keeps.
const ROOM: usize = 4_096;

/// Reads `sheet` and lets go of it. Gives what it was charged.
fn read(reader: &mut SheetReader, warnings: &mut Warnings, sheet: &El) -> u64 {
    let before = reader.stats().bytes;
    drop(reader.read_sheet_only(&mut Cx::new(warnings, "a test"), sheet, &Scope::<Main>::empty().enter(sheet)).unwrap());
    reader.stats().bytes - before
}

/// A sheet of cells in an order that no other number has: one long name is its own, and the others are in the catalogue.
fn with_an_order(number: usize) -> El {
    let own = format!("Own{number}{}", "x".repeat(200));
    parse(&format!("<Sheet><Cell N='PinX' V='1'/><Cell N='{own}' V='1'/><Cell N='PinY' V='1'/></Sheet>"))
}

/// A sheet of a cell and a row, each with a word that no other number has.
fn with_words(number: usize) -> El {
    parse(&format!(
        "<Sheet><Cell N='PinX' V='1' U='U{number}'/><Section N='Geometry' IX='0'><Row T='T{number}' IX='1'><Cell N='X' V='1'/></Row></Section></Sheet>"
    ))
}

fn with_a_formula(number: usize) -> El {
    parse(&format!("<Sheet><Cell N='PinX' V='1' F='Width*0.5+{number}'/></Sheet>"))
}

#[test]
fn what_stays_in_memory_when_the_sheets_are_gone_is_said_to_be_kept() {
    for (what, sheet) in [("orders", with_an_order as fn(usize) -> El), ("words", with_words), ("formulas", with_a_formula)] {
        for count in [100, ROOM + 100] {
            let sheets: Vec<El> = (0..count).map(sheet).collect();
            let (mut reader, mut warnings) = (holding(BIG), Warnings::new(0));
            let region = Region::new(crate::GLOBAL);
            let charged: u64 = sheets.iter().map(|sheet| read(&mut reader, &mut warnings, sheet)).sum();
            let memory = region.change();
            let stays = (memory.bytes_allocated - memory.bytes_deallocated) as u64;
            let kept = reader.kept_for_later_bytes();
            assert!(stays > 50 * count.min(ROOM) as u64, "{count} {what}: {stays} bytes stay");
            assert!(stays <= kept, "{count} {what}: {stays} bytes stay and {kept} are said to");
            assert!(kept <= charged, "{count} {what}: {kept} bytes are said to stay of the {charged} charged");
        }
    }
}

/// Each thing is kept once, and what the full tables do not take is the sheet's own.
#[test]
fn a_sheet_that_says_nothing_new_adds_nothing_to_what_is_kept() {
    for (what, sheet) in [("orders", with_an_order as fn(usize) -> El), ("words", with_words), ("formulas", with_a_formula)] {
        let (mut reader, mut warnings) = (holding(BIG), Warnings::new(0));
        let mut kept = 0;
        for number in 0..3 {
            read(&mut reader, &mut warnings, &sheet(number));
            assert!(reader.kept_for_later_bytes() > kept, "{what}: the sheet {number} is new");
            kept = reader.kept_for_later_bytes();
            read(&mut reader, &mut warnings, &sheet(number));
            assert_eq!(reader.kept_for_later_bytes(), kept, "{what}: the sheet {number} again");
        }
        for number in 3..ROOM + 3 {
            read(&mut reader, &mut warnings, &sheet(number));
        }
        let kept = reader.kept_for_later_bytes();
        read(&mut reader, &mut warnings, &sheet(ROOM + 3));
        assert_eq!(reader.kept_for_later_bytes(), kept, "{what}: the tables are full");
    }
}

/// A word that is longer than those of the table is the cell's own.
#[test]
fn a_long_word_is_not_kept() {
    let (mut reader, mut warnings) = (holding(BIG), Warnings::new(0));
    let sheet = |unit: &str| parse(&format!("<Sheet><Cell N='PinX' V='1' U='{unit}'/></Sheet>"));
    read(&mut reader, &mut warnings, &sheet(&"u".repeat(33)));
    let kept = reader.kept_for_later_bytes();
    read(&mut reader, &mut warnings, &sheet(&"v".repeat(33)));
    assert_eq!(reader.kept_for_later_bytes(), kept);
    read(&mut reader, &mut warnings, &sheet(&"u".repeat(32)));
    assert!(reader.kept_for_later_bytes() > kept);
}
