//! The programs whose files keep the words of a custom shape on one line where no style says whether they break: those that wrote an older build id in
//! `meta:generator`, as `OpenOffice.org/3.2$Linux OpenOffice.org_project/320m12$Build-9483`.

use crate::read::Reader;
use crate::read::styling::angle_units;
use crate::report::shown_plain;

/// The most bytes of a generator that are looked through for its build id. An id may stand behind thousands of letters; a longer text is no more than hostile.
const MOST_SCANNED: usize = 16 * 1024;

/// Records what the generator implies for the drawing and returns its display text.
pub(crate) fn generator_said(r: &mut Reader, generator: &str) -> String {
    r.report.fixed_unstated_letters = is_of_diacraft_with_black_letters(generator);
    r.report.of_older_program = is_of_older_program(generator);
    r.report.generator_writes_tenths = angle_units::writes_tenths(generator);
    shown_plain(generator)
}

/// Whether `generator`, the whole text of `meta:generator`, is of a program whose files keep such words on one line: it holds a blank, and behind it a word that ends in `/`, the digits, a `m`
/// with digits after it or none, `$Build-` and the build, and the number before the `m` and the build are in the table of R42. The first such id decides.
fn is_of_older_program(generator: &str) -> bool {
    let bytes = generator.as_bytes();
    let bytes = bytes.get(..MOST_SCANNED).unwrap_or(bytes);
    let Some(blank) = bytes.iter().position(|&byte| byte == b' ') else { return false };
    let slashes = bytes.iter().enumerate().skip(blank).filter(|&(_, &byte)| byte == b'/');
    let mut ids = slashes.filter_map(|(at, _)| id_at(bytes.get(at + 1..)?));
    ids.next().is_some_and(|(number, build)| matches!(number, 301..=330 | 600..=699) || (number == 300 && build <= 9535))
}

/// The number before the `m` and the build of an id that starts `rest`: `None` where `rest` does not start with one.
fn id_at(rest: &[u8]) -> Option<(u64, u64)> {
    let (number, rest) = digits(rest)?;
    let rest = rest.strip_prefix(b"m")?;
    let rest = digits(rest).map_or(rest, |(_, rest)| rest);
    let (build, _) = digits(rest.strip_prefix(b"$Build-")?)?;
    Some((number, build))
}

/// The number that the digits at the start of `bytes` spell, held to the largest that there is, and what follows them; `None` where no digit starts them.
fn digits(bytes: &[u8]) -> Option<(u64, &[u8])> {
    let count = bytes.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let (head, tail) = bytes.split_at_checked(count).filter(|_| count > 0)?;
    let number = head.iter().fold(0u64, |number, byte| number.saturating_mul(10).saturating_add(u64::from(byte - b'0')));
    Some((number, tail))
}

/// Whether the generator names a DiaCraft version whose unstated letters are black.
fn is_of_diacraft_with_black_letters(generator: &str) -> bool {
    diacraft_version(generator).is_some_and(|version| version < (0, 3, 1))
}

/// The three version numbers at the start of a DiaCraft generator.
fn diacraft_version(generator: &str) -> Option<(u64, u64, u64)> {
    // Three u64 values, two dots and the delimiter fit in 63 bytes.
    const VERSION_HEAD: usize = 63;
    let input = generator.as_bytes().strip_prefix(b"DiaCraft/")?;
    let head = input.get(..VERSION_HEAD).unwrap_or(input);
    let (major, rest) = version_number(head)?;
    let (minor, rest) = version_number(rest.strip_prefix(b".")?)?;
    let (patch, rest) = version_number(rest.strip_prefix(b".")?)?;
    let ended = rest.first().map_or(input.len() == head.len(), u8::is_ascii_whitespace);
    ended.then_some((major, minor, patch))
}

/// The leading version number and the bytes after it. An empty or overflowing number is invalid.
fn version_number(bytes: &[u8]) -> Option<(u64, &[u8])> {
    let count = bytes.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let (head, tail) = bytes.split_at_checked(count).filter(|_| count > 0)?;
    let number = head.iter().try_fold(0u64, |number, byte| number.checked_mul(10)?.checked_add(u64::from(byte - b'0')))?;
    Some((number, tail))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/styling/words/older_program/tests.rs"]
mod tests;
