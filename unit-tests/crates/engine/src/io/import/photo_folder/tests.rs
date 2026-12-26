//! The budgets of one reading of a folder, at small limits.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{LIMITS, Limits, Listed, Listing, list, read_within};

/// A folder of its own holding `files`, removed when it goes.
struct Scratch(PathBuf);

impl Scratch {
    fn of(files: &[(&str, &[u8])]) -> Scratch {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-photos-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, bytes) in files {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
        Scratch(dir)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).unwrap();
    }
}

fn png() -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 1, 1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[1, 2, 3, 255]).unwrap();
    bytes
}

fn wanted(names: &[&str]) -> HashSet<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

#[test]
fn reading_stops_at_the_most_files_of_one_call_and_says_which_were_not_read() {
    let picture = png();
    let folder = Scratch::of(&[("a.png", &picture), ("b.png", &picture), ("c.png", &picture)]);
    let limits = Limits { files: 2, bytes: 1 << 30 };
    let photos = read_within(list(&folder.0).unwrap(), &wanted(&["a", "b", "c"]), limits);
    assert_eq!((photos.found.len(), photos.not_read), (2, 1));
    assert_eq!(photos.passed_over.len(), 1);
    assert_eq!(photos.passed_over[0].what, "c.png");
    assert!(photos.passed_over[0].why.contains("2 files"), "{}", photos.passed_over[0].why);
}

#[test]
fn a_file_that_would_pass_the_bytes_of_one_call_is_passed_over_and_the_rest_are_read() {
    let picture = png();
    let mut large = picture.clone();
    large.resize(picture.len() + 4096, 0);
    let folder = Scratch::of(&[("a.png", &picture), ("b.png", &large), ("c.png", &picture)]);
    let limits = Limits { files: 1024, bytes: 2 * picture.len() as u64 };
    let photos = read_within(list(&folder.0).unwrap(), &wanted(&["a", "b", "c"]), limits);
    let mut found: Vec<&str> = photos.found.keys().map(String::as_str).collect();
    found.sort_unstable();
    assert_eq!((found, photos.not_read), (vec!["a", "c"], 1));
    assert_eq!(photos.passed_over[0].what, "b.png");
    assert!(photos.passed_over[0].why.contains("would pass"), "{}", photos.passed_over[0].why);
}

/// The name `aaaaaaaaaa` with the letters of `n`'s low ten bits in capitals.
fn spelled_in_capitals(n: usize) -> String {
    (0..10).map(|bit| if n & (1 << bit) == 0 { 'a' } else { 'A' }).collect()
}

/// A folder and a page may each hold thousands of one name in any letter case. Each file is looked at about once, not once for each spelling.
#[test]
fn many_spellings_of_one_name_look_at_each_file_about_once() {
    let n = 1_000;
    let files = (0..n)
        .map(|i| Listed {
            name: format!("{i}.png"),
            spelled: spelled_in_capitals(i),
            key: "aaaaaaaaaa".to_owned(),
            kind: 0,
            path: PathBuf::from("/no-such-folder/photo.png"),
        })
        .collect();
    let wanted = (0..n).map(spelled_in_capitals).collect();
    crate::tally::io::reset();
    let photos = read_within(Listing { files, passed_over: Vec::new() }, &wanted, LIMITS);
    assert_eq!(photos.passed_over.len(), n, "each file that fails is passed over once");
    let looked = crate::tally::io::photo_files_looked_at();
    assert!(looked <= 3 * n as u64, "{looked} looks for {n} files and {n} spellings");
}

/// An EMF header of 88 bytes, `w` by `h` hundredths of a millimetre, then `padding` zeros, which gzip makes very small.
fn emf(w: u32, h: u32, padding: usize) -> Vec<u8> {
    let mut b = vec![0u8; 88 + padding];
    b[0..4].copy_from_slice(&1u32.to_le_bytes());
    b[32..36].copy_from_slice(&w.to_le_bytes());
    b[36..40].copy_from_slice(&h.to_le_bytes());
    b[40..44].copy_from_slice(b" EMF");
    b
}

/// The organization chart's pictures may be `.emz` and `.wmz` beside `.emf` and `.wmf`: the file is read unpacked, and what it unpacks to is what counts against the bytes of a call, so
/// that a folder of small files that unpack to much is held to the same memory as a folder of large ones.
#[test]
fn a_compressed_metafile_is_read_unpacked_and_its_unpacked_bytes_are_charged() {
    let plain = emf(2_540, 2_540, 1 << 20);
    let packed = diacraft_container::zip::deflate::gzip(&plain).unwrap();
    assert!(packed.len() < 10_000, "{}", packed.len());
    let folder = Scratch::of(&[("a.emz", &packed), ("b.emz", &packed), ("c.EMZ", &packed)]);
    let limits = Limits { files: 1024, bytes: 2 * plain.len() as u64 + 3 * packed.len() as u64 };
    let photos = read_within(list(&folder.0).unwrap(), &wanted(&["a", "b", "c"]), limits);
    assert_eq!((photos.found.len(), photos.not_read), (2, 1), "{:?}", photos.passed_over.iter().map(|p| &p.why).collect::<Vec<_>>());
    assert!(photos.passed_over[0].why.contains("would pass"), "{}", photos.passed_over[0].why);
    let found = photos.found.values().next().unwrap();
    assert_eq!(found.bytes.as_ref(), plain.as_slice(), "held plain");
}
