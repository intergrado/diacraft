//! **A package read on demand gives the parts a whole read gives, one at a time** (`PackageOnDemand`): what an open inflates, what a part asked for costs, and that a check of the
//! rest refuses a damaged file with the error of a whole read.

use diacraft_opc::{Limits, Package, PackageOnDemand};
use diacraft_testkit_base::rng::nibble_bytes;

use crate::content_types_xml;
use crate::zipbuild::{Item, build};

const PARTS: usize = 6;

fn content(k: usize) -> Vec<u8> {
    nibble_bytes(1_000 * (k + 1), k as u64 + 1)
}

/// A package of [`PARTS`] parts and an orphaned relationships part, whose parts in `bad` have a checksum that is not their bytes'.
fn items(types: &[u8], bad: &[usize]) -> Vec<Item> {
    let mut items = vec![Item::deflated("parts/folder/", b"")];
    for k in 0..PARTS {
        let item = Item::deflated(&format!("parts/p{k}.bin"), &content(k));
        items.push(if bad.contains(&k) { item.with_bad_crc() } else { item });
    }
    items.push(Item::deflated("[Content_Types].xml", types));
    items.push(Item::deflated("parts/_rels/gone.xml.rels", crate::rels_xml(&[]).as_bytes()));
    items
}

fn types() -> Vec<u8> {
    content_types_xml(&[("xml", "application/xml"), ("bin", "application/octet-stream"), ("bin", "image/png")], &[]).into_bytes()
}

fn on_demand(bytes: &[u8]) -> PackageOnDemand {
    PackageOnDemand::open(bytes.to_vec(), &Limits::default()).unwrap_or_else(|e| panic!("the package opens: {e}"))
}

#[test]
fn an_open_inflates_the_content_types_alone_and_a_part_asked_for_is_that_part() {
    let file = build(&items(&types(), &[]));
    let whole = Package::read(&file, &Limits::default()).unwrap();
    let opened = on_demand(&file);
    assert_eq!(opened.work().inflated, types().len() as u64, "the content types stream, and no part");
    assert_eq!(opened.names().parts().collect::<Vec<_>>(), whole.parts().collect::<Vec<_>>());
    assert_eq!((opened.names().warnings(), opened.names().rows()), (whole.warnings(), whole.rows()));
    assert!(!whole.warnings().is_empty());
    assert_eq!(opened.names().content_type("/parts/p1.bin"), whole.content_type("/parts/p1.bin"));

    let before = opened.work().inflated;
    assert_eq!(opened.part("PARTS/P3.bin").unwrap().as_deref(), whole.part("/parts/p3.bin"));
    assert_eq!(opened.work().inflated - before, content(3).len() as u64, "one part asked for, one part inflated");
    for part in whole.parts() {
        assert_eq!(opened.part(part).unwrap().as_deref(), whole.part(part), "{part}");
        assert_eq!(opened.size_of(part), whole.part(part).map(|bytes| bytes.len() as u64), "{part}");
        assert_eq!(opened.names().part(part), Some(&[][..]), "the names hold no bytes");
    }
    assert_eq!((opened.part("/parts/none.bin").unwrap(), opened.size_of("/parts/none.bin")), (None, None));
}

#[test]
fn a_check_of_the_rest_reads_each_entry_no_one_has_read_once() {
    let file = build(&items(&types(), &[]));
    let whole = Package::read(&file, &Limits::default()).unwrap();
    let all = types().len() as u64 + whole.parts().filter_map(|part| whole.part(part)).map(|bytes| bytes.len() as u64).sum::<u64>();
    let opened = on_demand(&file);
    opened.part("/parts/p2.bin").unwrap();
    opened.check_rest().unwrap();
    assert_eq!(opened.work().inflated, all);
    opened.check_rest().unwrap();
    assert_eq!(opened.work().inflated, all, "and nothing is left to read");
}

#[test]
fn a_damaged_part_is_found_when_it_is_asked_for_and_by_the_check() {
    let file = build(&items(&types(), &[2, 4]));
    let refused = Package::read(&file, &Limits::default()).expect_err("a damaged part refuses the package");
    let opened = on_demand(&file);
    assert_eq!(opened.part("/parts/p0.bin").unwrap(), Some(content(0)));
    let later = opened.part("/parts/p4.bin").expect_err("the part is damaged");
    assert_eq!(later.class(), "zip_corrupt");
    assert_eq!(opened.part("/parts/p5.bin").unwrap(), Some(content(5)), "a damaged part does not stop the next");
    // The first in the directory, though the other was met first: the error of a whole read.
    assert_eq!(opened.check_rest().expect_err("the rest is checked"), refused);
}

#[test]
fn what_a_whole_read_refuses_before_a_part_is_looked_at_an_open_refuses_alike() {
    let types = types();
    let good = items(&types, &[]);
    let two = |name: &str| {
        let mut items = items(&types, &[]);
        items.push(Item::deflated(name, b"again"));
        build(&items)
    };
    let cases: Vec<(&str, Vec<u8>)> = vec![
        ("no archive", b"no archive".to_vec()),
        ("a part twice", two("parts/P1.bin")),
        ("a traversal", two("../p.bin")),
        ("a name under a part", two("parts/p1.bin/x")),
        ("no content types", build(&good[..good.len() - 2])),
        ("content types that are not XML", build(&items(b"<Types", &[]))),
        // A whole read inflates every entry before it looks at the stream.
        ("and a damaged part", build(&items(b"<Types", &[3]))),
    ];
    for (what, file) in cases {
        let whole = Package::read(&file, &Limits::default()).expect_err(what);
        let opened = PackageOnDemand::open(file, &Limits::default()).map(drop).expect_err(what);
        assert_eq!(opened, whole, "{what}");
    }
}
