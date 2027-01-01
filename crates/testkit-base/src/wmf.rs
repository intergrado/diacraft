//! Windows metafiles put together record by record (MS-WMF), for the tests of the readers that keep one as a picture: a red rectangle and a black line
//! across a window of 100 by 50 units. The rectangle runs from (10, 10) to (60, 40), the line from (0, 0) to (100, 50), and y runs down.

/// The records, each a function and its words.
const WINDOW: [(u16, &[u16]); 2] = [(0x020B, &[0, 0]), (0x020C, &[50, 100])];
const DRAWING: [(u16, &[u16]); 7] = [
    // A solid red brush (the colour is its low word first) and it selected.
    (0x02FC, &[0, 0x00FF, 0, 0]),
    (0x012D, &[0]),
    // The rectangle: bottom, right, top, left.
    (0x041B, &[40, 60, 10, 10]),
    // A solid black pen of width 1 and it selected.
    (0x02FA, &[0, 1, 0, 0, 0]),
    (0x012D, &[1]),
    // The line: y, x, then y, x.
    (0x0214, &[0, 0]),
    (0x0213, &[50, 100]),
];

/// A record: its size in words, its function and its words, little-endian.
fn record(function: u16, words: &[u16]) -> Vec<u8> {
    let size = u32::try_from(words.len() + 3).unwrap_or(u32::MAX);
    let mut out = size.to_le_bytes().to_vec();
    out.extend_from_slice(&function.to_le_bytes());
    for word in words {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out
}

/// The standard header of nine words, then `records`, then the end record.
fn with_header(records: &[Vec<u8>]) -> Vec<u8> {
    let end = record(0, &[]);
    let body: usize = records.iter().map(Vec::len).sum::<usize>() + end.len();
    let longest = records.iter().map(Vec::len).max().unwrap_or(end.len());
    let words = |bytes: usize| u32::try_from(bytes / 2).unwrap_or(u32::MAX);
    let mut out = Vec::new();
    for word in [1u16, 9, 0x0300] {
        out.extend_from_slice(&word.to_le_bytes());
    }
    out.extend_from_slice(&words(18 + body).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&words(longest).to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    for record in records {
        out.extend_from_slice(record);
    }
    out.extend_from_slice(&end);
    out
}

/// The metafile, with the records that set its window when `window`. Without them it says no size: its extent is what it draws.
#[must_use]
pub fn rect_and_line(window: bool) -> Vec<u8> {
    let records: Vec<Vec<u8>> = WINDOW.iter().filter(|_| window).chain(DRAWING.iter()).map(|(function, words)| record(*function, words)).collect();
    with_header(&records)
}

/// The metafile with no window behind a placeable header: a box of 100 by 50 units at 1440 units to the inch.
#[must_use]
pub fn placeable() -> Vec<u8> {
    let mut out = vec![0xD7, 0xCD, 0xC6, 0x9A, 0, 0];
    for number in [0u16, 0, 100, 50, 1440, 0, 0, 0] {
        out.extend_from_slice(&number.to_le_bytes());
    }
    out.extend_from_slice(&rect_and_line(false));
    out
}
