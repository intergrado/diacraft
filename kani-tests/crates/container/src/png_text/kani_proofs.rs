//! Kani proofs of the search for a PNG's text: [`look`], which reads one chunk, and [`first`], which goes from chunk to chunk.
//!
//! **One chunk.** Whatever is left of a file, and whatever size the chunk names, [`look`] answers what the places say. The text comes from a `tEXt` chunk of the name asked for,
//! and is that very part of the file. It is empty when the chunk is cut short or its checksum is another one. A `tEXt` chunk of another name, the last chunk and a chunk cut short
//! end the search, so no later text is found. Any other chunk is passed, and what is left begins right behind it.
//!
//! - **Any bytes**: every rest of up to 512 bytes.
//! - **Any size**: every rest of up to 16 GB, zero but for the chunk's size, kind, name and checksum, which are any. No chunk reaches further: it holds 4 GB at most.
//!
//! **Why the search ends for a file of any length.** Each step of [`first`] is one [`look`] at what is left, and knows nothing else of the file. A step that does not end the
//! search leaves twelve bytes less at least: the size, the kind and the checksum of the chunk that it passed. A file of any length runs out of them. What holds for one step
//! holds for each, so the text found is that of the first `tEXt` chunk.
//!
//! **The whole search, on short files.** The third harness proves [`first`] itself, from the signature on, for every file of up to 48 bytes, which holds three whole chunks.
//!
//! The answer hangs on no byte behind the file: those are any bytes too, and the harness's own reading does not look at them.
//!
//! **Not proved here:** the checksum itself. A stand-in tells which bytes it was given, and the checksum in the file is any number.

use std::{mem::ManuallyDrop, ops::ControlFlow};

use super::{first, look};

/// The bytes before a chunk's data, a size and a kind, and the checksum behind it.
const HEAD: usize = 8;
const SUM: usize = 4;

/// The signature of a PNG, as two numbers.
const SIGNED: (u32, u32) = (0x8950_4E47, 0x0D0A_1A0A);
const SIGNATURE: usize = 8;

/// The longest rest of any bytes.
const BYTES: usize = 512;

/// The longest rest of a chunk of any size.
const SIZES: usize = 1 << 34;

/// The longest file of any bytes, and the chunks that end the search in each.
const SHORT: usize = 48;
const TURNS: usize = 4;

/// What a place of a file holds for the search.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Told {
    /// The text of the name.
    Text,
    /// A text of the name, cut short or with another checksum.
    Damaged,
    /// A text of another name.
    Other,
    /// The chunk that ends a picture.
    Last,
    /// No whole chunk.
    Over,
    /// A whole chunk of another kind.
    Passed,
}

/// Stands in for the checksum: a number that tells how many bytes it was given, and the last of them.
fn sum_of(bytes: &[u8]) -> u32 {
    let last = if let [.., last] = bytes { *last } else { 0 };
    (bytes.len() as u32).rotate_left(8) ^ u32::from(last)
}

/// The number of four bytes at a place that the file holds.
fn word(file: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([file[at], file[at + 1], file[at + 2], file[at + 3]])
}

/// Writes four bytes at a place, when the file holds it.
fn put(file: &mut [u8], at: usize, word: u32) {
    if at + 4 <= file.len() {
        let [a, b, c, d] = word.to_be_bytes();
        (file[at], file[at + 1], file[at + 2], file[at + 3]) = (a, b, c, d);
    }
}

/// What the chunk at `at` is, and where its data ends, by the places of the file alone.
fn told(file: &[u8], at: usize, name: [u8; 2]) -> (Told, usize) {
    if file.len() < at + HEAD {
        return (Told::Over, at);
    }
    let (size, kind) = (word(file, at) as usize, word(file, at + 4));
    let end = at + HEAD + size;
    let whole = end + SUM <= file.len();
    if kind == u32::from_be_bytes(*b"tEXt") {
        // The name and the zero after it.
        let from = at + HEAD + 3;
        let named = size >= 3 && file.len() >= from && file[from - 3] == name[0] && file[from - 2] == name[1] && file[from - 1] == 0;
        let sound = whole && word(file, end) == sum_of(&file[at + 4..end]);
        let text = match (named, sound) {
            (false, _) => Told::Other,
            (true, false) => Told::Damaged,
            (true, true) => Told::Text,
        };
        return (text, end);
    }
    if kind == u32::from_be_bytes(*b"IEND") {
        return (Told::Last, end);
    }
    (if whole { Told::Passed } else { Told::Over }, end)
}

/// Asserts that `found` is what the search has to give for a file that is `told` at `at`.
fn is_the_text(found: Option<&[u8]>, file: &[u8], (told, end): (Told, usize), at: usize) {
    match told {
        Told::Text => {
            assert!(found.is_some_and(|text| core::ptr::eq(text, &file[at + HEAD + 3..end])), "the text is that part of the file");
        }
        Told::Damaged => {
            assert!(found.is_some_and(<[u8]>::is_empty), "a damaged text is there, and is empty");
        }
        Told::Other | Told::Last | Told::Over | Told::Passed => {
            assert!(found.is_none(), "no text of the name is found");
        }
    }
}

/// Asserts that [`look`] answers what the places of `rest` say, and gives back the latter.
fn looked(rest: &[u8]) -> (Told, usize) {
    let name = kani::any();
    let told = told(rest, 0, name);
    match look(rest, &name) {
        Some(ControlFlow::Continue(after)) => {
            assert!(told.0 == Told::Passed, "only a whole chunk of another kind is passed");
            assert!(core::ptr::eq(after, &rest[told.1 + SUM..]), "what is left begins right behind the chunk");
            assert!(after.len() + 12 <= rest.len(), "what is left is shorter");
        }
        Some(ControlFlow::Break(text)) => is_the_text(Some(text), rest, told, 0),
        None => {
            assert!(told.0 != Told::Passed, "a chunk of another kind does not end the search");
            is_the_text(None, rest, told, 0);
        }
    }
    told
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(crc32fast::hash, sum_of)]
fn a_chunk_of_any_bytes_is_the_text_or_is_passed_or_ends_the_search() {
    let bytes: [u8; BYTES] = kani::any();
    let size: usize = kani::any();
    kani::assume(size <= BYTES);
    let (told, end) = looked(&bytes[..size]);
    kani::cover!((told == Told::Text) & (end > HEAD + 3), "a text with letters");
    kani::cover!((told == Told::Text) & (end == HEAD + 3), "a text without letters");
    kani::cover!((told == Told::Damaged) & (end > size), "a text cut short");
    kani::cover!((told == Told::Damaged) & (end + SUM <= size), "a text with another checksum");
    kani::cover!(told == Told::Other, "a text of another name");
    kani::cover!(told == Told::Last, "the last chunk");
    kani::cover!((told == Told::Over) & (size < 4), "no size");
    kani::cover!((told == Told::Over) & (end > size), "a chunk cut short");
    kani::cover!((told == Told::Passed) & (end == HEAD), "a chunk without data");
    kani::cover!((told == Told::Passed) & (end + SUM == size), "the last bytes of the file");
}

#[kani::proof]
#[kani::unwind(5)]
#[kani::stub(crc32fast::hash, sum_of)]
fn a_chunk_of_any_size_is_the_text_or_is_passed_or_ends_the_search() {
    let size: usize = kani::any();
    kani::assume(size <= SIZES);
    let mut rest = ManuallyDrop::new(vec![0u8; size]);
    let data: u32 = kani::any();
    put(&mut rest, 0, data);
    put(&mut rest, 4, kani::any());
    put(&mut rest, HEAD, kani::any());
    put(&mut rest, HEAD + data as usize, kani::any());
    let (told, end) = looked(&rest);
    kani::cover!((told == Told::Text) & (data > 1 << 31), "a long text");
    kani::cover!((told == Told::Damaged) & (end > size) & (data == u32::MAX), "a text cut short");
    kani::cover!((told == Told::Passed) & (data == u32::MAX), "the longest chunk");
    kani::cover!((told == Told::Over) & (data > 1 << 31), "a long chunk cut short");
}

// The signature is compared byte by byte: eight, and the end of the loop.
#[kani::proof]
#[kani::unwind(9)]
#[kani::stub(crc32fast::hash, sum_of)]
fn the_first_text_of_a_short_file_is_found_and_no_later_one() {
    let bytes: [u8; SHORT] = kani::any();
    let size: usize = kani::any();
    kani::assume(size <= SHORT);
    let file = &bytes[..size];
    let name = kani::any();
    let signed = size >= SIGNATURE && (word(file, 0), word(file, 4)) == SIGNED;
    let (mut at, mut turn, mut says) = (SIGNATURE, 0, (Told::Over, SIGNATURE));
    if signed {
        says = told(file, at, name);
        while says.0 == Told::Passed {
            at = says.1 + SUM;
            turn += 1;
            assert!(turn < TURNS, "no file of this length has more chunks");
            says = told(file, at, name);
        }
    }
    is_the_text(first(file, &name), file, says, at);
    kani::cover!((!signed) & (size == SHORT), "another file");
    kani::cover!((says.0 == Told::Over) & (turn == 3), "three whole chunks and no more");
    kani::cover!((says.0 == Told::Last) & (turn == 2), "the picture ends in its third chunk");
    kani::cover!((says.0 == Told::Other) & (turn == 1), "a text of another name");
    kani::cover!((says.0 == Told::Damaged) & (turn == 1), "a damaged text");
    kani::cover!((says.0 == Told::Text) & (turn == 2), "a text in the third chunk");
}
