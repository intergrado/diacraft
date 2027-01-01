use diacraft_container::zip::{Archive, ArchiveWriter, Method, Plain};
use diacraft_container::{Limits, Work};

use super::*;

const PARTS: [(&str, &str); 5] =
    [("content.xml", "<a/>"), ("styles.xml", "<b/>"), ("meta.xml", "<c/>"), ("DiaCraft/document.xml", "<d/>"), ("settings.xml", "<e/>")];

/// The fingerprint of an archive of `parts`, each a name and what it holds.
fn of(parts: &[(&str, &str)]) -> Fingerprint {
    let mut writer = ArchiveWriter::new();
    for (name, text) in parts {
        writer.add(name, text.as_bytes(), Method::Deflated).unwrap();
    }
    let bytes = writer.finish().unwrap();
    let limits = Limits::default();
    let archive = Archive::read_with(&bytes, &limits, &mut Plain::new(&limits), &mut Work::default()).unwrap();
    Fingerprint::of_rows(|name| archive.entries().iter().find(|entry| entry.name == name))
}

/// Each of the four parts that an index and its pages come from tells one file from another, whether it holds something else or is not there. No other part does.
#[test]
fn each_part_that_an_index_comes_from_tells_two_packages_apart() {
    let whole = of(&PARTS);
    assert_eq!(whole, of(&PARTS));
    for (at, (name, _)) in PARTS.iter().enumerate() {
        let mut other = PARTS;
        other[at].1 = "<z/>";
        let without: Vec<(&str, &str)> = PARTS.iter().filter(|(part, _)| part != name).copied().collect();
        let counts = *name != "settings.xml";
        assert_eq!((of(&other) != whole, of(&without) != whole), (counts, counts), "{name}");
    }
}

#[test]
fn a_part_that_the_package_lacks_is_zeros_and_one_it_has_is_its_checksum_and_size() {
    assert_eq!(of(&[]), Fingerprint::default());
    let one = of(&[("meta.xml", "<c/>")]);
    assert_eq!(one.meta.1, 4, "the size as inflated");
    assert_ne!(one.meta.0, 0);
    assert_eq!(Fingerprint { meta: (0, 0), ..one }, Fingerprint::default());
}
