//! Kani proofs of what the text of a path leads to ([`network_or_device`]) and of when two texts name one share ([`Prefix::same_share`]).
//!
//! The laws are stated from what Windows reads, by Microsoft's page "File path formats on Windows systems"
//! (<https://learn.microsoft.com/en-us/dotnet/standard/io/file-path-formats>, read 2026-12-23): a path that begins with two separators is a UNC path, or a device path when `?` or `.` follows;
//! `/` is read as `\`; the first part after the prefix of a device path names the volume or the drive, and `UNC` there leads to the network. `\??\` is the same place in the names of the system
//! itself. [`Reading::of`] says that by places in the bytes, and calls none of the functions it is compared with.
//!
//! **The paths of three parts are proved in two steps**, for the whole takes the solver too long: read behind one form of the prefix, and every mix of slashes in a prefix hands over the same rest
//! ([`the_rest`]).

use super::{Prefix, network_or_device};

macro_rules! every_text {
    ($($name:ident: $n:literal, $unwind:literal),* $(,)?) => {
        $(
            /// Every text of so many bytes, with no assumption about one of them.
            #[kani::proof]
            #[kani::unwind($unwind)]
            fn $name() {
                let raw: [u8; $n] = kani::any();
                let read = reads_as_windows_does(&raw);
                kani::cover!(read == Some(Place::Local), "a path of this machine");
            }
        )*
    };
}

// The two separators end within 2 bytes, the longest prefix within 4, the drive behind it within 6 and what ends the drive's part within 7: every length up to there, each with a harness.
every_text! {
    a_text_of_one_byte_is_read_as_windows_reads_it: 1, 4,
    a_text_of_two_bytes_is_read_as_windows_reads_it: 2, 5,
    a_text_of_three_bytes_is_read_as_windows_reads_it: 3, 6,
    a_text_of_four_bytes_is_read_as_windows_reads_it: 4, 7,
    a_text_of_five_bytes_is_read_as_windows_reads_it: 5, 8,
    a_text_of_seven_bytes_is_read_as_windows_reads_it: 7, 10,
}

/// Where a text leads, the names by their places in it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    /// This machine's disks.
    Local,
    /// The device space, or a share that is begun and not named.
    Device,
    /// A share: where its server's name begins and ends, and where its own does.
    Share(Names),
    /// A path of an unusual form, with the names at its start: never told as a local path, nor as a share of those names.
    Unusual(Names),
}

/// What Windows reads in a text.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Reading {
    place: Place,
    /// Whether the path may be told as a device path as well as what it is. No plain path may.
    may_be_refused: bool,
}

/// Where the server's name begins and ends, and where the share's does. (Numbers one by one: two arrays would be compared byte by byte.)
type Names = (usize, usize, usize, usize);

impl Place {
    /// The share whose server's name begins at `from`; the device space when the server or the share has no name.
    fn share(raw: &[u8], from: usize) -> Place {
        let server_end = end_of_part(raw, from);
        let share_from = server_end + 1;
        if server_end == from || share_from >= raw.len() {
            return Place::Device;
        }
        let share_end = end_of_part(raw, share_from);
        if share_end == share_from { Place::Device } else { Place::Share((from, server_end, share_from, share_end)) }
    }
}

impl Reading {
    /// What `raw` leads to.
    fn of(raw: &[u8]) -> Reading {
        let is = |at: usize, byte: u8| at < raw.len() && raw[at].to_ascii_uppercase() == byte;
        let read = |place: Place| Reading { place, may_be_refused: false };
        let verbatim = slash(raw, 0) && is(2, b'?') && slash(raw, 3) && (slash(raw, 1) || is(1, b'?'));
        if verbatim {
            if is(4, b'U') && is(5, b'N') && is(6, b'C') && slash(raw, 7) {
                let place = Place::share(raw, 8);
                let (unusual, plain) = form(raw, 3);
                return match place {
                    Place::Share(names) if unusual => read(Place::Unusual(names)),
                    Place::Share(_) => Reading { place, may_be_refused: !plain },
                    _ => read(place),
                };
            }
            // The drive is the whole first part. Alone it is the volume, which may be refused as the device it is.
            let drive = raw.len() > 5 && raw[4].is_ascii_alphabetic() && raw[5] == b':' && (raw.len() == 6 || slash(raw, 6));
            if !drive {
                return read(Place::Device);
            }
            let (unusual, plain) = form(raw, 1);
            return if unusual {
                read(Place::Unusual((0, 0, 0, 0)))
            } else {
                Reading { place: Place::Local, may_be_refused: !plain || raw.len() == 6 }
            };
        }
        if !(slash(raw, 0) && slash(raw, 1)) {
            return read(Place::Local);
        }
        read(if is(2, b'.') && slash(raw, 3) { Place::Device } else { Place::share(raw, 2) })
    }
}

/// Whether the byte at `at` is a separator.
fn slash(raw: &[u8], at: usize) -> bool {
    at < raw.len() && (raw[at] == b'\\' || raw[at] == b'/')
}

/// The end of the part that begins at `from`.
fn end_of_part(raw: &[u8], from: usize) -> usize {
    let mut at = from;
    while at < raw.len() && !slash(raw, at) {
        at += 1;
    }
    at
}

/// How the parts behind a prefix of 4 bytes are read, of which the first `named` say the drive or the share: whether the path is of an unusual form, and whether it is a plain one.
fn form(raw: &[u8], named: usize) -> (bool, bool) {
    let (mut unusual, mut plain) = (false, true);
    // The parts counted so far, and where the part that is looked at began.
    let (mut parts, mut from) = (0_usize, 4_usize);
    let mut at = 4;
    while at <= raw.len() {
        if at == raw.len() || slash(raw, at) {
            let dots = at == from + 2 && raw[from] == b'.' && raw[from + 1] == b'.';
            if dots {
                plain = false;
                unusual |= parts <= named;
                parts = parts.saturating_sub(1);
            } else if at > from {
                parts += 1;
            }
            from = at + 1;
        }
        at += 1;
    }
    (unusual, plain)
}

/// [`network_or_device`] of `raw`, when it is a text, is what Windows reads there. → what was read, `None` for bytes that are no text.
fn reads_as_windows_does(raw: &[u8]) -> Option<Place> {
    std::str::from_utf8(raw).ok().map(text_reads_as_windows_does)
}

/// [`network_or_device`] of `text` is what Windows reads there. → what was read.
fn text_reads_as_windows_does(text: &str) -> Place {
    let want = Reading::of(text.as_bytes());
    // The names of a share are parts of the text, so that where they begin and how long they are is all there is to them.
    let base = text.as_ptr();
    let stand_at = |server: &str, share: &str, (a, b, c, d): Names| {
        (server.as_ptr() == base.wrapping_add(a)) & (server.len() == b - a) & (share.as_ptr() == base.wrapping_add(c)) & (share.len() == d - c)
    };
    match network_or_device(text) {
        None => {
            assert!(want.place == Place::Local, "a share or a device is told as a local path");
        }
        Some(Prefix::Device) => {
            assert!(want.may_be_refused || matches!(want.place, Place::Device | Place::Unusual(_)), "a plain path is told as a device path");
        }
        Some(Prefix::Share { server, share }) => match want.place {
            Place::Share(names) => {
                assert!(stand_at(server, share, names), "a share is told by other names than its own");
            }
            Place::Unusual(names) => {
                assert!(!stand_at(server, share, names), "a path of an unusual form is told as on a share");
            }
            Place::Local | Place::Device => {
                assert!(false, "a path of no share is told as on one");
            }
        },
    }
    want.place
}

/// A separator in either form.
fn any_separator() -> u8 {
    if kani::any() { b'\\' } else { b'/' }
}

/// `letter` in either case.
fn any_case(letter: u8) -> u8 {
    if kani::any() { letter.to_ascii_lowercase() } else { letter }
}

/// The 4 bytes of a verbatim prefix, or of the one of the system's own names, in **every** mix of slashes.
fn any_verbatim_prefix() -> [u8; 4] {
    [any_separator(), if kani::any() { b'?' } else { any_separator() }, b'?', any_separator()]
}

/// In place of [`super::after_verbatim_prefix`]: the rest itself in the place of a server, with a share of no name, which no share has.
#[expect(dead_code, reason = "the stub's stand-in for `after_verbatim_prefix`: only `kani::stub` names it")]
fn the_rest(rest: &str) -> Option<Prefix<'_>> {
    Some(Prefix::Share { server: rest, share: "" })
}

/// Whether [`network_or_device`] hands over all of `text` behind the 4 bytes of its prefix, where [`the_rest`] stands in.
fn hands_over_the_rest(text: &str) -> bool {
    match network_or_device(text) {
        Some(Prefix::Share { server, share }) => {
            share.is_empty() & (server.as_ptr() == text.as_ptr().wrapping_add(4)) & (server.len() == text.len() - 4)
        }
        _ => false,
    }
}

/// No text at all is a path of this machine.
#[kani::proof]
#[kani::unwind(2)]
fn an_empty_text_leads_nowhere() {
    assert!(network_or_device("").is_none());
}

/// **Every** text of 6 bytes, the first length that holds a drive behind the longest prefix: the harness that shows that each kind of text is met.
#[kani::proof]
#[kani::unwind(9)]
fn a_text_of_six_bytes_is_read_as_windows_reads_it() {
    let raw: [u8; 6] = kani::any();
    let read = reads_as_windows_does(&raw);
    let two = (raw[0] == b'/') & (raw[1] == b'\\');
    kani::cover!((read == Some(Place::Local)) & two, "a drive behind the verbatim prefix, in mixed slashes");
    kani::cover!((read == Some(Place::Local)) & (raw[0] == b'\\') & (raw[1] == b'?'), "a drive behind the prefix of the system's own names");
    kani::cover!((read == Some(Place::Device)) & two & (raw[2] == b'.'), "the device space");
    kani::cover!((read == Some(Place::Device)) & (raw[1] == b'?'), "no drive behind the prefix of the system's own names");
    kani::cover!((read == Some(Place::Share((2, 3, 4, 6)))) & two, "a share");
    kani::cover!(read.is_none(), "bytes that are no text");
}

/// A drive behind a verbatim prefix, **any** byte in the place of its letter, and then **any** 5 ASCII bytes. (Letters past ASCII are in the shorter texts above, and none of them is a separator
/// or a dot.)
#[kani::proof]
#[kani::unwind(14)]
fn a_short_path_of_a_drive_is_read_as_windows_reads_it() {
    let (p, drive, tail): ([u8; 4], u8, [u8; 5]) = (any_verbatim_prefix(), kani::any(), kani::any());
    kani::assume(drive.is_ascii() && tail.is_ascii());
    let raw = [p[0], p[1], p[2], p[3], drive, b':', tail[0], tail[1], tail[2], tail[3], tail[4]];
    let read = reads_as_windows_does(&raw);
    kani::cover!((read == Some(Place::Local)) & (p[1] == b'/'), "a path of a drive");
    kani::cover!(matches!(read, Some(Place::Unusual(_))), "a path of an unusual form");
    kani::cover!((read == Some(Place::Device)) & drive.is_ascii_alphabetic(), "a first part that is no drive");
}

/// The paths of three parts behind `head`, each part two letters or two dots, in **every** order. Before each part stands one separator in half of the paths and the other in the rest.
const fn three_parts<const N: usize>(head: &[u8]) -> [[u8; N]; 8] {
    let mut all = [[0; N]; 8];
    let mut n = 0;
    while n < 8 {
        let mut at = 0;
        while at < head.len() {
            all[n][at] = head[at];
            at += 1;
        }
        let mut part = 0;
        while part < 3 {
            all[n][at] = if (n + part) & 1 == 0 { b'\\' } else { b'/' };
            all[n][at + 1] = if (n >> part) & 1 == 0 { b'a' } else { b'.' };
            all[n][at + 2] = all[n][at + 1];
            at += 3;
            part += 1;
        }
        n += 1;
    }
    all
}

/// Each path of `paths` behind every mix of slashes in a verbatim prefix and in the one of the system's own names: twelve forms of 4 bytes.
const fn every_prefix<const N: usize>(paths: [[u8; N]; 8]) -> [[u8; N]; 96] {
    const SLASHES: [u8; 2] = [b'\\', b'/'];
    const SECOND: [u8; 3] = [b'\\', b'/', b'?'];
    let mut all = [[0; N]; 96];
    let mut n = 0;
    while n < 96 {
        let form = n / 8;
        all[n] = paths[n % 8];
        all[n][0] = SLASHES[form & 1];
        all[n][1] = SECOND[form / 4];
        all[n][3] = SLASHES[(form >> 1) & 1];
        n += 1;
    }
    all
}

/// `raw` as texts, read by the compiler: a proof that reads them itself spends its time there.
const fn texts<const N: usize, const M: usize>(raw: &'static [[u8; N]; M]) -> [&'static str; M] {
    let mut all = [""; M];
    let mut n = 0;
    while n < M {
        all[n] = match std::str::from_utf8(&raw[n]) {
            Ok(text) => text,
            Err(_) => panic!("a path that is no text"),
        };
        n += 1;
    }
    all
}

/// Each of `texts` is read as Windows reads it. → whether one was read as `plain` with dots in its second part, and whether one of an unusual form begins with letters.
fn three_parts_are_read_as_windows_does(texts: &[&str; 8], plain: Place) -> (bool, bool) {
    let (mut with_dots, mut unusual) = (false, false);
    let mut n = 0;
    while n < 8 {
        let read = text_reads_as_windows_does(texts[n]);
        with_dots |= read == plain && (n >> 1) & 1 == 1;
        unusual |= matches!(read, Place::Unusual(_)) && n & 1 == 0;
        n += 1;
    }
    (with_dots, unusual)
}

/// **Every** mix of slashes in a prefix hands over all that stands behind it in a text of 15 bytes, **any** ASCII ones: so the paths of the next harness are read alike behind each. (What stands there
/// is not looked at before, so letters past ASCII change nothing.)
#[kani::proof]
#[kani::unwind(17)]
#[kani::stub(super::after_verbatim_prefix, the_rest)]
fn every_prefix_hands_over_the_rest_of_a_path_of_a_drive_with_three_parts() {
    let mut raw: [u8; 15] = kani::any();
    kani::assume(raw.is_ascii());
    let p = any_verbatim_prefix();
    [raw[0], raw[1], raw[2], raw[3]] = p;
    let Ok(text) = std::str::from_utf8(&raw) else { return };
    assert!(hands_over_the_rest(text), "a prefix is not told, or not all behind it is looked at");
    kani::cover!((p[0] == b'/') & (p[1] == b'\\') & (p[3] == b'/'), "a prefix in mixed slashes");
    kani::cover!(p[1] == b'?', "the prefix of the system's own names");
}

/// **Every** mix of slashes in a prefix hands over all that stands behind it in the paths of a share with three parts.
#[kani::proof]
#[kani::unwind(98)]
#[kani::stub(super::after_verbatim_prefix, the_rest)]
fn every_prefix_hands_over_the_rest_of_a_path_of_a_share_with_three_parts() {
    const TEXTS: [&str; 96] = texts(&every_prefix(three_parts::<20>(b"/\\?/UNC\\s/h")));
    let mut n = 0;
    while n < 96 {
        assert!(hands_over_the_rest(TEXTS[n]), "a prefix is not told, or not all behind it is looked at");
        n += 1;
    }
}

/// A path of a drive with three parts, letters and dots in **every** order. (Behind one form of the prefix: every form hands over the same rest, by the harness of that name.)
#[kani::proof]
#[kani::unwind(18)]
fn a_path_of_a_drive_with_three_parts_is_read_as_windows_reads_it() {
    const TEXTS: [&str; 8] = texts(&three_parts::<15>(b"/\\?/C:"));
    let (with_dots, unusual) = three_parts_are_read_as_windows_does(&TEXTS, Place::Local);
    kani::cover!(with_dots, "a path of a drive with dots in it");
    kani::cover!(unusual, "a path of an unusual form that begins with letters");
}

/// A share behind a verbatim prefix: the 8 bytes up to its names in **every** mix of slashes and cases, then **any** 4 bytes, for the shortest names take 3 and one more lets either be longer, or
/// a path follow.
#[kani::proof]
#[kani::unwind(15)]
fn a_share_behind_a_verbatim_prefix_is_told_by_its_names() {
    let (p, tail): ([u8; 4], [u8; 4]) = (any_verbatim_prefix(), kani::any());
    let raw = [p[0], p[1], p[2], p[3], any_case(b'U'), any_case(b'N'), any_case(b'C'), any_separator(), tail[0], tail[1], tail[2], tail[3]];
    let read = reads_as_windows_does(&raw);
    assert!(read != Some(Place::Local));
    kani::cover!((read == Some(Place::Share((8, 9, 10, 11)))) & (p[1] == b'?'), "a share and a separator after it");
    kani::cover!((read == Some(Place::Share((8, 10, 11, 12)))) & (p[1] == b'/'), "a server of two letters");
    kani::cover!(read == Some(Place::Device), "no share is named");
}

/// A path of a share with three parts, letters and dots in **every** order. (Behind one form of the prefix: every form hands over the same rest, by the harness of that name.)
#[kani::proof]
#[kani::unwind(23)]
fn a_path_of_a_share_with_three_parts_is_read_as_windows_reads_it() {
    const TEXTS: [&str; 8] = texts(&three_parts::<20>(b"/\\?/UNC\\s/h"));
    let (with_dots, unusual) = three_parts_are_read_as_windows_does(&TEXTS, Place::Share((8, 9, 10, 11)));
    kani::cover!(with_dots, "a path of a share with dots in it");
    kani::cover!(unusual, "a path of an unusual form that begins with letters");
}

/// The shortest name and one letter more, each letter any ASCII one: names are compared letter by letter, so that two letters show a difference in the first, in the last and in the length.
fn any_name(raw: &[u8; 2]) -> &str {
    let len = if kani::any() { 1 } else { 2 };
    std::str::from_utf8(&raw[..len]).unwrap_or("")
}

/// Whether two names are one without regard to ASCII case, letter by letter.
fn one_name(a: &str, b: &str) -> bool {
    let folded = |byte: u8| if byte.is_ascii_uppercase() { byte + 32 } else { byte };
    match (a.as_bytes(), b.as_bytes()) {
        ([], []) => true,
        ([a], [b]) => folded(*a) == folded(*b),
        ([a, c], [b, d]) => folded(*a) == folded(*b) && folded(*c) == folded(*d),
        _ => false,
    }
}

/// [`Prefix::same_share`] for **any** two shares with names of one or two ASCII letters: the same exactly when the servers are one and the shares are one, whichever is asked. A granted folder opens
/// its own share and no other.
#[kani::proof]
#[kani::unwind(6)]
fn two_shares_are_the_same_exactly_when_both_names_are() {
    let raw: [[u8; 2]; 4] = kani::any();
    // Names are texts: a letter past ASCII takes two bytes, and is compared as it is.
    kani::assume(raw.iter().all(|name| name[0] < 128 && name[1] < 128));
    let [a, b, c, d] = [any_name(&raw[0]), any_name(&raw[1]), any_name(&raw[2]), any_name(&raw[3])];
    let (one, other) = (Prefix::Share { server: a, share: b }, Prefix::Share { server: c, share: d });
    let same = one.same_share(other);
    assert!(same == (one_name(a, c) && one_name(b, d)));
    assert!(same == other.same_share(one));
    kani::cover!(same & (raw[0][0] != raw[2][0]), "one share in two cases");
    kani::cover!(!same & (raw[0][0] == raw[2][0]) & (a.len() != c.len()), "a server whose name begins with the other's");
}

/// A device path is the same share as nothing, not as itself either: no granted folder opens the device space.
#[kani::proof]
#[kani::unwind(3)]
fn a_device_path_lies_on_no_share() {
    let raw: [[u8; 1]; 2] = kani::any();
    let name = |at: usize| std::str::from_utf8(&raw[at]).unwrap_or("");
    let share = Prefix::Share { server: name(0), share: name(1) };
    assert!(!Prefix::Device.same_share(share) && !share.same_share(Prefix::Device) && !Prefix::Device.same_share(Prefix::Device));
}
