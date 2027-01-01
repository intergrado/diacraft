//! Pages in the fax compressions of TIFF, Modified Huffman, Group 3 and Group 4, as gray samples: black 0 and white 255.
//!
//! The rows are read here, over the code tables of the `fax` crate: the `tiff` crate reads Group 4 alone, and the `fax` crate's reader of it can
//! be made to take far longer than a page does.

mod bits;
mod rows;

use ::tiff::tags::Tag;

use self::bits::Bits;
use self::rows::{Fault, changes, runs};
use super::pieces::{Piece, Pieces};
use super::{Reader, number, unread};

/// The compressions, as the file says them: 2, 3 and 4.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    Huffman,
    Group3,
    Group4,
}

/// How the pieces of a page are read and painted.
struct Kind {
    way: Way,
    /// Whether the first bit of a byte is its lowest.
    reversed: bool,
    /// The sample of a black run, and of a white one.
    black: u8,
    white: u8,
}

/// The samples of the page of `width` by `height` pixels.
pub(super) fn gray(decoder: &mut Reader<'_>, bytes: &[u8], way: Way, width: u32, height: u32) -> Result<Vec<u8>, String> {
    let kind = kind_of(decoder, way)?;
    let mut pieces = Pieces::of(decoder, bytes, (width, height))?;
    let mut page = vec![kind.white; width as usize * height as usize];
    for index in 0..pieces.count() {
        let piece = pieces.piece(index, 0)?;
        paint(&kind, &piece, width as usize, &mut page)?;
    }
    Ok(page)
}

/// Refuses what the options of the compression ask for and is not read, and takes the order of the bits and the colors.
fn kind_of(decoder: &mut Reader<'_>, way: Way) -> Result<Kind, String> {
    let options = |decoder: &mut Reader<'_>, tag| decoder.find_tag_unsigned::<u32>(Tag::Unknown(tag)).map_err(unread).map(Option::unwrap_or_default);
    let two = match way {
        Way::Group3 => options(decoder, 292)?,
        Way::Group4 => options(decoder, 293)?,
        Way::Huffman => 0,
    };
    // Bit 0 of the Group 3 options is two-dimensional coding; bit 1 of both is the uncompressed mode.
    if way == Way::Group3 && two & 1 != 0 {
        return Err("a TIFF with fax compression in two-dimensional coding".to_owned());
    }
    if two & 2 != 0 {
        return Err("a TIFF with fax compression in uncompressed mode".to_owned());
    }
    let reversed = match number(decoder, Tag::FillOrder)? {
        None | Some(1) => false,
        Some(2) => true,
        Some(_) => return Err("a TIFF in a bit order that DiaCraft does not read".to_owned()),
    };
    // Black runs are 1 bits, and the interpretation says which of 0 and 1 is white.
    let zero_is_white = number(decoder, Tag::PhotometricInterpretation)? == Some(0);
    let (black, white) = if zero_is_white { (0, 255) } else { (255, 0) };
    Ok(Kind { way, reversed, black, white })
}

/// Reads the rows of `piece` that lie on the page, `across` pixels wide, and paints their black runs into `page`.
fn paint(kind: &Kind, piece: &Piece<'_>, across: usize, page: &mut [u8]) -> Result<(), String> {
    let mut bits = Bits::new(piece.data, kind.reversed);
    let (mut reference, mut line) = (Vec::new(), Vec::new());
    for row in 0..piece.shown.1 {
        read(kind.way, &mut bits, piece.whole.0, &reference, &mut line).map_err(words)?;
        let start = (piece.at.1 + row) as usize * across + piece.at.0 as usize;
        if let Some(out) = page.get_mut(start..start + piece.shown.0 as usize) {
            for runs in line.chunks(2) {
                let from = runs.first().map_or(0, |&v| v as usize).min(out.len());
                let to = runs.get(1).map_or(out.len(), |&v| v as usize).min(out.len());
                if let Some(run) = out.get_mut(from..to) {
                    run.fill(kind.black);
                }
            }
        }
        std::mem::swap(&mut reference, &mut line);
    }
    Ok(())
}

/// One row, with the end of line that Group 3 has before it and the pad that Modified Huffman has after it.
fn read(way: Way, bits: &mut Bits<'_>, width: u32, reference: &[u32], line: &mut Vec<u32>) -> Result<(), Fault> {
    match way {
        Way::Huffman => {
            runs(bits, width, line)?;
            bits.skip_to_byte_boundary();
        }
        Way::Group3 => {
            end_of_lines(bits);
            runs(bits, width, line)?;
        }
        Way::Group4 => changes(bits, width, reference, line)?,
    }
    if bits.overrun() {
        return Err(Fault::Short);
    }
    Ok(())
}

/// Passes over the end-of-line marks ahead: 11 zeros or more, and a one.
fn end_of_lines(bits: &mut Bits<'_>) {
    while !bits.ended() && bits.ahead(11) == 0 {
        while !bits.ended() && bits.ahead(1) == 0 {
            bits.skip(1);
        }
        bits.skip(1);
    }
}

fn words(fault: Fault) -> String {
    match fault {
        Fault::Short => "a TIFF that ends before its last pixel",
        Fault::Bad => "a TIFF with fax compression that does not decode",
        Fault::Uncompressed => "a TIFF with fax compression in uncompressed mode",
    }
    .to_owned()
}
