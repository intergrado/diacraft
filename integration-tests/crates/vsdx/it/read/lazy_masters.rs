//! A stencil whose masters are read one at a time ([`LazyStencil`]) **says what a whole read says**: the same masters, the same document beside them, the same warnings and counts, the same
//! refusal. [`agree`] holds the two to each other over any package, and the tests call it on every kind of stencil this crate's tests make in code; the rest is what only this reader has: which
//! parts it inflates and when, what it keeps, and what each limit is held to.

pub(crate) mod stencils;

use std::sync::{Arc, Weak};

use diacraft_doc::{Connects, Document, Ext, Master, ShapeList, SharedVec};
use diacraft_opc::Package;
use diacraft_testkit::package::{DIR, MasterSpec, ZipItem, shape, zip};
use diacraft_vsdx::{CACHED_BYTES, CACHED_MASTERS, LazyStencil, Limits, ReadReport, VsdxError, read, work};
use proptest::prelude::*;

use self::stencils::{long_master, noise, picture_master, plain, stencil, stencil_of, with_picture};
use super::reader::fuzz::{Gen, mutate, orphan_seed_package, seed_package};
use crate::{read_err, read_ok, read_with};

fn open(bytes: &[u8], limits: &Limits) -> LazyStencil {
    LazyStencil::open(bytes.to_vec(), limits).unwrap_or_else(|e| panic!("the stencil should open, and gave {} ({e})", e.class()))
}

/// A checked open, and the masters it showed.
fn checked(bytes: &[u8], limits: &Limits) -> Result<(LazyStencil, Vec<Arc<Master>>), VsdxError> {
    let mut seen = Vec::new();
    let stencil = LazyStencil::open_checked(bytes.to_vec(), limits, &mut |skeleton, at, master| {
        assert_eq!(at, seen.len(), "each master once, in the document's order");
        assert_eq!(skeleton.masters.get(at).map(|row| row.id), Some(master.id));
        seen.push(Arc::clone(master));
    })?;
    Ok((stencil, seen))
}

/// What a read said, but for the memory it held, which is what differs.
fn said(report: &ReadReport) -> ReadReport {
    let mut out = report.clone();
    out.stats.memory_bytes = 0;
    out.stats.memory_peak = 0;
    out
}

/// A document without what an open leaves unread: the shapes and connects of its masters, its pages, and what sits beside the model. A slot takes rows of the parts left unread too, so those of
/// the document and the masters are compared by [`a_master_s_row_and_the_document_s_slot_are_those_of_a_whole_read`].
fn unread_left_out(doc: &Document) -> Document {
    let mut out = doc.clone();
    out.pages = SharedVec::new();
    out.parts = SharedVec::new();
    out.vsdx = None;
    out.ext = Ext::default();
    out.comments = diacraft_doc::Comments::new();
    out.validation = Arc::default();
    out.shape_data_sets = Arc::default();
    out.data_sets = Arc::default();
    out.stand_ins = diacraft_doc::standin::StandIns::default();
    let rows = doc.masters.iter().map(|master| {
        let mut row = Master::clone(master);
        row.shapes = ShapeList::new();
        row.connects = Connects::new();
        row.ext = Ext::default();
        // The name is the part's that the row leads to, whether or not it holds a master.
        row.part_name = None;
        Arc::new(row)
    });
    out.masters = SharedVec::from_vec(rows.collect());
    out
}

/// Holds the three ways of reading one at a time to a whole read of `bytes`: an open, each master asked for alone, and an open that checks everything. The parts are read from their trees, and then
/// shape by shape. → whether the file reads.
pub(crate) fn agree(bytes: &[u8], limits: &Limits) -> bool {
    let reads = agree_as_they_are_read(bytes, limits);
    assert_eq!(work::streaming_from(0, || agree_as_they_are_read(bytes, limits)), reads, "shape by shape");
    reads
}

/// [`agree`], with the parts read as a read on this thread reads them now.
fn agree_as_they_are_read(bytes: &[u8], limits: &Limits) -> bool {
    let (whole, report) = match read(bytes, limits) {
        Ok(whole) => whole,
        Err(refusal) => {
            let found = checked(bytes, limits).map(drop).expect_err("a checked open refuses what a whole read refuses");
            assert_eq!(found, refusal);
            // An open may find nothing wrong, and a master alone may be whole: neither may fail otherwise than in words.
            if let Ok(opened) = LazyStencil::open(bytes.to_vec(), limits) {
                for at in 0..=opened.master_count() {
                    drop(opened.master(at));
                }
            }
            return false;
        }
    };
    let opened = open(bytes, limits);
    assert!(unread_left_out(opened.skeleton()) == unread_left_out(&whole), "the skeleton is the document without its masters' shapes");
    assert_eq!((opened.masters_inflated(), opened.master_count()), (0, whole.masters.len()));
    assert_eq!(opened.variant(), report.variant);
    for (at, master) in whole.masters.iter().enumerate() {
        let alone = opened.master_read(at).unwrap_or_else(|e| panic!("the master at {at} should read, and gave {} ({e})", e.class()));
        assert_eq!(&alone.master, master, "the master at {at}");
        let rows: Vec<_> = whole.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| Some(&row.source) == master.part_name.as_ref()).collect();
        assert_eq!(alone.rels.iter().collect::<Vec<_>>(), rows, "the rows a document holds of the master at {at}");
    }
    assert!(matches!(opened.master(whole.masters.len()), Err(VsdxError::NoMaster(_))), "a position past the list is refused");

    let (every, seen) = checked(bytes, limits).unwrap_or_else(|e| panic!("a checked open should read, and gave {} ({e})", e.class()));
    assert!(seen.iter().eq(whole.masters.iter()), "the masters a checked open shows");
    assert_eq!(said(every.notes()), said(&report));
    assert_eq!(every.kept_parts(), report.held_parts);
    true
}

/// The bytes of the parts of `bytes` whose name `which` takes, inflated.
fn part_bytes(bytes: &[u8], which: impl Fn(&str) -> bool) -> u64 {
    let package = Package::read(bytes, &Limits::default().opc).unwrap();
    package.parts().filter(|name| which(name)).map(|name| package.part(name).unwrap().len() as u64).sum()
}

/// `bytes` with one byte of the deflated data of the entry `name` changed, so that its checksum does not hold.
fn damaged(bytes: &[u8], name: &str) -> Vec<u8> {
    let mut out = bytes.to_vec();
    // The local header: 30 bytes, the name, then the data (the archives made here have no extra field).
    let at = (0..out.len() - name.len()).find(|&at| out[at..].starts_with(name.as_bytes()) && at >= 30 && out[at - 30..].starts_with(b"PK\x03\x04"));
    let data = at.unwrap_or_else(|| panic!("no entry {name}")) + name.len();
    out[data + 12] ^= 0x55;
    out
}

/// `bytes` packed again with the content of the part `name` made by `f`.
fn repacked(bytes: &[u8], name: &str, f: impl Fn(&[u8]) -> Vec<u8>) -> Vec<u8> {
    let package = Package::read(bytes, &Limits::default().opc).unwrap();
    let mut items = vec![ZipItem::deflated("[Content_Types].xml", package.content_types_bytes())];
    let mut found = false;
    for part in package.parts() {
        let content = package.part(part).unwrap();
        found |= part == name;
        items.push(ZipItem::deflated(part.trim_start_matches('/'), &if part == name { f(content) } else { content.to_vec() }));
    }
    assert!(found, "no part {name}");
    zip(&items)
}

fn master_part(n: usize) -> String {
    format!("{DIR}/masters/master{n}.xml")
}

#[test]
fn every_stencil_reads_the_same_one_master_at_a_time() {
    for (what, bytes) in stencils::all() {
        println!("{what}");
        assert!(agree(&bytes, &Limits::default()), "{what} reads");
    }
}

#[test]
fn a_master_s_row_and_the_document_s_slot_are_those_of_a_whole_read() {
    let bytes = stencils::rows_beside();
    let (whole, _) = read_ok(&bytes);
    let opened = open(&bytes, &Limits::default());
    assert!(whole.ext.get().is_some(), "the row that is no master is held in the document's slot");
    assert_eq!(opened.skeleton().ext, whole.ext);
    for (row, master) in opened.skeleton().masters.iter().zip(whole.masters.iter()) {
        assert!(row.shapes.is_empty() && row.connects.is_empty());
        assert_eq!(
            (&row.name_u, &row.unique_id, &row.icon, &row.sheet, &row.part_name),
            (&master.name_u, &master.unique_id, &master.icon, &master.sheet, &master.part_name)
        );
        if master.shapes.is_empty() {
            assert_eq!(row, master, "a master with no part is its row");
        }
    }
}

#[test]
fn what_is_said_of_the_masters_read_alone_is_what_a_whole_read_says_of_them() {
    // Every kind of master and what they lead to, and no pages index, which an open does not speak of.
    let bytes = with_picture(stencil_of(stencils::kinds())).without_pages_part().build();
    let (_, whole) = read_ok(&bytes);
    assert_eq!(whole.warning_count("style_not_found"), 1, "a master names a style that is there and one that is not");
    let opened = open(&bytes, &Limits::default());
    let mut said = opened.notes().warning_counts.clone();
    for at in 0..opened.master_count() {
        for (class, count) in &opened.master_read(at).unwrap().report.warning_counts {
            *said.entry(*class).or_insert(0) += count;
        }
    }
    assert_eq!(said, whole.warning_counts);
}

#[test]
fn an_open_inflates_no_master_and_a_master_asked_for_inflates_its_part_and_its_picture() {
    let bytes = stencil((1..=200).map(|id| picture_master(id, &format!("i{id}.png"))), (1..=200).map(|id| (format!("i{id}.png"), noise(id, 3_000))));
    let opened = open(&bytes, &Limits::default());
    let of_masters = part_bytes(&bytes, |name| (name.contains("/masters/") && !name.contains("/masters.xml")) || name.contains("/media/"));
    let everything = part_bytes(&bytes, |_| true) + Package::read(&bytes, &Limits::default().opc).unwrap().content_types_bytes().len() as u64;
    assert!(
        of_masters > 600_000 && opened.work().inflated <= everything - of_masters,
        "{:?}: no master, no relationships of one, no picture",
        opened.work()
    );
    assert_eq!((opened.masters_inflated(), opened.cached().masters), (0, 0));

    let before = opened.work().inflated;
    let master = opened.master(7).unwrap();
    assert_eq!(master.id, 8);
    let own = part_bytes(&bytes, |name| name.ends_with("/master8.xml") || name.ends_with("/master8.xml.rels") || name.ends_with("/i8.png"));
    assert_eq!(opened.work().inflated - before, own, "the part, its relationships and its one picture");
    assert_eq!(opened.masters_inflated(), 1);
    assert!(Arc::ptr_eq(&opened.master(7).unwrap(), &master));
    assert_eq!((opened.masters_inflated(), opened.work().inflated - before), (1, own), "the kept master is given again");
}

#[test]
fn a_master_read_shape_by_shape_is_inflated_once_and_so_is_its_picture() {
    let bytes = stencil([plain(1), long_master(2, "a.png", 60_000), plain(3)], [("a.png".to_owned(), noise(1, 50_000))]);
    assert!(agree(&bytes, &Limits::default()));
    let own = part_bytes(&bytes, |name| name.ends_with("/master2.xml") || name.ends_with("/master2.xml.rels") || name.ends_with("/a.png"));
    assert!(own > 110_000);
    for (from, streamed) in [(own as usize, 0), (0, 1)] {
        work::streaming_from(from, || {
            let opened = open(&bytes, &Limits::default());
            let before = (opened.work().inflated, work::parts_streamed());
            opened.master(1).unwrap();
            assert_eq!(
                (opened.work().inflated - before.0, work::parts_streamed() - before.1),
                (own, streamed),
                "parts of {from} bytes and more are streamed"
            );
        });
    }
}

#[test]
fn a_checked_open_never_holds_two_masters() {
    let bytes = stencil((1..=200).map(|id| picture_master(id, &format!("i{id}.png"))), (1..=200).map(|id| (format!("i{id}.png"), noise(id, 3_000))));
    let mut last: Option<(Weak<Master>, Weak<diacraft_doc::Media>)> = None;
    let mut shown = 0;
    let opened = LazyStencil::open_checked(bytes.clone(), &Limits::default(), &mut |_, at, master| {
        if let Some((master, picture)) = &last {
            assert!(master.upgrade().is_none(), "the master before the one at {at} is gone");
            assert!(picture.upgrade().is_none(), "and so is its picture");
        }
        let picture = master.shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.as_ref().unwrap();
        last = Some((Arc::downgrade(master), Arc::downgrade(picture)));
        shown += 1;
    })
    .unwrap();
    assert_eq!((shown, opened.masters_inflated(), opened.cached().masters), (200, 200, 0));
    let (_, whole) = read_ok(&bytes);
    assert_eq!(opened.notes().stats.media_bytes, 600_000);
    let peak = opened.notes().stats.memory_peak;
    assert!(peak + 500_000 < whole.stats.memory_peak, "one picture of 200 is held at a time: {peak} beside {}", whole.stats.memory_peak);
    // What the parts cost is what a whole read pays, and what the open before it read.
    let everything = part_bytes(&bytes, |_| true) + Package::read(&bytes, &Limits::default().opc).unwrap().content_types_bytes().len() as u64;
    assert_eq!(opened.work().inflated, everything + open(&bytes, &Limits::default()).work().inflated - types_bytes(&bytes));
}

/// The bytes of the content types, which an open inflates once whatever it reads after it.
fn types_bytes(bytes: &[u8]) -> u64 {
    Package::read(bytes, &Limits::default().opc).unwrap().content_types_bytes().len() as u64
}

#[test]
fn a_picture_many_masters_show_is_one_picture_for_as_long_as_somebody_holds_it() {
    let picture = noise(1, 100_000);
    let bytes = stencil((1..=6).map(|id| picture_master(id, "shared.png")), [("shared.png".to_owned(), picture.clone())]);
    let shown = |master: &Arc<Master>| Arc::clone(master.shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.as_ref().unwrap());
    let opened = open(&bytes, &Limits::default());
    let before = opened.work().inflated;
    let first = opened.master_read(0).unwrap();
    let after_one = opened.work().inflated;
    assert!(after_one - before > 100_000);
    let second = opened.master_read(1).unwrap();
    assert!(Arc::ptr_eq(&shown(&first.master), &shown(&second.master)), "one picture");
    assert!(opened.work().inflated - after_one < 10_000, "inflated once");
    assert_eq!((first.report.stats.media_bytes, second.report.stats.media_bytes), (100_000, 100_000), "each is held to the limits by itself");

    // A check that lets go of each master inflates it a second time and no more; one whose caller keeps the first, once.
    let once = part_bytes(&bytes, |_| true) + before;
    let let_go = LazyStencil::open_checked(bytes.clone(), &Limits::default(), &mut |_, _, _| {}).unwrap();
    assert_eq!(let_go.work().inflated, once + 100_000);
    let (kept, seen) = checked(&bytes, &Limits::default()).unwrap();
    assert_eq!(kept.work().inflated, once);
    assert!(seen.iter().all(|master| Arc::ptr_eq(&shown(master), &shown(&seen[0]))));
    assert_eq!((let_go.notes().stats.media_bytes, kept.notes().stats.media_bytes), (100_000, 100_000), "and counted once");
}

#[test]
fn the_cache_keeps_the_masters_last_used_within_its_two_bounds() {
    assert_eq!((CACHED_MASTERS, CACHED_BYTES), (32, 16 * 1024 * 1024));
    let opened = open(&stencil((1..=40).map(plain), []), &Limits::default());
    for at in 0..32 {
        opened.master(at).unwrap();
    }
    // Used again, the first is the newest: the one at 1 goes for the 33rd.
    opened.master(0).unwrap();
    opened.master(32).unwrap();
    assert_eq!((opened.cached().masters, opened.masters_inflated()), (32, 33));
    opened.master(0).unwrap();
    assert_eq!(opened.masters_inflated(), 33, "the one used again stayed");
    opened.master(1).unwrap();
    assert_eq!(opened.masters_inflated(), 34, "the one that went is read again");

    let mib = 1024 * 1024;
    let pictures = (1..=6).map(|id| (format!("i{id}.png"), noise(id, 3 * mib))).chain([("i7.png".to_owned(), noise(7, 17 * mib))]);
    let opened = open(&stencil((1..=7).map(|id| picture_master(id, &format!("i{id}.png"))), pictures), &Limits::default());
    for at in 0..6 {
        opened.master(at).unwrap();
    }
    assert_eq!(opened.cached().masters, 5, "five masters of 3 MiB are within the 16 MiB");
    assert!(opened.cached().bytes >= 15 * mib as u64 && opened.cached().bytes <= CACHED_BYTES, "{:?}", opened.cached());
    let before = opened.cached();
    assert_eq!(opened.master(6).unwrap().id, 7);
    assert_eq!(opened.cached(), before, "a master that alone is past the 16 MiB is given and not kept, and puts nothing out");
}

#[test]
fn a_checked_open_knows_the_size_of_each_master() {
    let bytes = stencil([plain(1), picture_master(2, "a.png")], [("a.png".to_owned(), noise(1, 100_000))]);
    let (opened, _) = checked(&bytes, &Limits::default()).unwrap();
    assert!(opened.master_bytes(0) > 0 && opened.master_bytes(1) > opened.master_bytes(0) + 90_000);
    assert_eq!((opened.master_bytes(2), open(&bytes, &Limits::default()).master_bytes(0)), (0, 0));
}

#[test]
fn a_damaged_part_in_the_middle_is_found_by_a_checked_open_and_when_its_master_is_asked_for() {
    let whole = stencil((1..=5).map(plain), []);
    let bytes = damaged(&whole, "visio/masters/master3.xml");
    let refusal = read_err(&bytes, &Limits::default());
    assert!(matches!(refusal, VsdxError::Package(_)), "{refusal:?}");
    let mut shown = Vec::new();
    let found = LazyStencil::open_checked(bytes.clone(), &Limits::default(), &mut |_, at, _| shown.push(at)).map(drop).unwrap_err();
    assert_eq!((found, shown), (refusal.clone(), vec![0, 1]));
    let opened = open(&bytes, &Limits::default());
    assert_eq!(opened.master(2).unwrap_err(), refusal);
    for at in [0, 1, 3, 4] {
        assert_eq!(opened.master(at).unwrap().id as usize, at + 1);
    }

    // The first damaged entry of the archive is what a whole read answers with, whatever else is wrong and wherever the reads meet it.
    let two = damaged(&bytes, "visio/masters/masters.xml");
    assert!(!agree(&two, &Limits::default()));
    assert!(LazyStencil::open(two, &Limits::default()).is_err());
    // XML that does not read, in a part that is whole.
    let cut = repacked(&whole, &master_part(3), |xml| xml[..xml.len() / 2].to_vec());
    assert!(!agree(&cut, &Limits::default()));
    let refusal = read_err(&cut, &Limits::default());
    assert_eq!(open(&cut, &Limits::default()).master(2).unwrap_err(), refusal);
    // Damage beside the masters is a checked open's to find: a part no reader knows, and a page.
    for part in ["visio/pages/page1.xml", "visio/other.bin", "visio/media/unshown.png"] {
        let bytes = damaged(&stencils::with_the_rest().build(), part);
        assert!(!agree(&bytes, &Limits::default()), "{part}");
        assert_eq!(open(&bytes, &Limits::default()).master(0).unwrap().id, 1, "{part}");
    }
}

#[test]
fn a_drawing_a_template_and_a_file_with_macros_open_as_what_they_are() {
    for extension in ["vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm"] {
        let bytes = stencils::with_macros(extension);
        assert!(agree(&bytes, &Limits::default()), "{extension}");
        let (opened, _) = checked(&bytes, &Limits::default()).unwrap();
        assert_eq!(opened.variant(), diacraft_vsdx::Variant::from_extension(extension));
        assert_eq!(opened.kept_parts(), read_ok(&bytes).1.held_parts, "{extension}");
    }
}

#[test]
fn bytes_that_are_no_package_are_refused_in_a_whole_read_s_words() {
    let bytes = stencil([plain(1)], []);
    let cuts = [1, bytes.len() / 2, bytes.len() - 1].map(|at| bytes[..at].to_vec());
    for bytes in [Vec::new(), b"PK\x03\x04 and nothing else".to_vec(), vec![0xFF; 4096]].into_iter().chain(cuts) {
        let refusal = read_err(&bytes, &Limits::default());
        assert_eq!(LazyStencil::open(bytes.clone(), &Limits::default()).map(drop).unwrap_err(), refusal);
        assert!(!agree(&bytes, &Limits::default()));
    }
    // A package with no drawing in it.
    let none = zip(&[ZipItem::deflated("[Content_Types].xml", b"<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"/>")]);
    assert!(!agree(&none, &Limits::default()));
    assert!(LazyStencil::open(none, &Limits::default()).is_err());
}

/// Holds a limit that one of several masters passes, and one that only all of them together pass, to a whole read.
fn check_limit(what: &str, bytes: &[u8], set: impl Fn(&mut Limits, u64), of: impl Fn(&ReadReport) -> u64) {
    let all = of(&read_ok(bytes).1);
    let limited = |max: u64| {
        let mut limits = Limits::default();
        set(&mut limits, max);
        limits
    };
    assert!(agree(bytes, &limited(all)), "{what}: at the limit");
    // One less than all of them take: a whole read refuses, a check refuses with its words, and each master by itself reads.
    let short = limited(all - 1);
    assert!(!agree(bytes, &short), "{what}: one past the limit");
    let opened = open(bytes, &short);
    for at in 0..opened.master_count() {
        opened.master(at).unwrap_or_else(|e| panic!("{what}: the master at {at} is within the limit by itself, and gave {e}"));
    }
    // Less than the largest takes by itself.
    let alone = of(&open(bytes, &Limits::default()).master_read(1).unwrap().report);
    let refused = open(bytes, &limited(alone - 1)).master(1).unwrap_err();
    assert!(matches!(refused, VsdxError::Limit { .. }), "{what}: {refused:?}");
    assert_eq!(refused.class(), read_err(bytes, &limited(alone - 1)).class(), "{what}");
}

#[test]
fn the_counts_of_all_masters_are_summed_by_a_check_and_a_master_alone_is_held_to_the_limits_by_itself() {
    let many = |id: u32, shapes: u32| {
        MasterSpec::new(id, "M").shapes(&(1..=shapes).map(|n| shape(n, r#"<Cell N="X" V="1" F="Y*2+1"/><Cell N="Q" V="2"/>"#)).collect::<String>())
    };
    let bytes = stencil([many(1, 40), many(2, 300), many(3, 40)], []);
    check_limit("shapes", &bytes, |limits, max| limits.max_shapes = max as usize, |report| report.stats.shapes as u64);
    check_limit("cells", &bytes, |limits, max| limits.max_cells = max as usize, |report| report.stats.cells as u64);
    check_limit("items", &bytes, |limits, max| limits.max_items = max as usize, |report| report.stats.items as u64);
    check_limit("xml bytes", &bytes, |limits, max| limits.max_xml_bytes = max, |report| report.stats.xml_bytes);
}

#[test]
fn a_part_or_a_nesting_past_a_limit_is_refused_as_a_whole_read_refuses_it() {
    let deep = |levels: usize| diacraft_testkit::package::nested_shapes(levels, "");
    let bytes = stencil([plain(1), MasterSpec::new(2, "Deep").shapes(&deep(12)), plain(3)], []);
    let limits = Limits { max_shape_depth: 11, ..Limits::default() };
    assert!(!agree(&bytes, &limits));
    assert_eq!(open(&bytes, &limits).master(1).unwrap_err(), read_err(&bytes, &limits));
    assert_eq!(open(&bytes, &limits).master(2).unwrap().id, 3);
    let limits = Limits { max_shapes_per_part: 11, ..Limits::default() };
    assert!(!agree(&bytes, &limits));
    assert_eq!(open(&bytes, &limits).master(1).unwrap_err(), read_err(&bytes, &limits));
    // The size of a part is stated in the archive's directory: such a file does not open at all.
    let largest = part_bytes(&bytes, |name| name.ends_with("/master2.xml"));
    let mut limits = Limits::default();
    limits.opc.max_part_bytes = largest - 1;
    assert!(!agree(&bytes, &limits));
    assert_eq!(LazyStencil::open(bytes.clone(), &limits).map(drop).unwrap_err(), read_err(&bytes, &limits));
    // More masters than the model takes.
    let limits = Limits { max_masters: 2, ..Limits::default() };
    assert!(!agree(&bytes, &limits));
    assert_eq!(LazyStencil::open(bytes.clone(), &limits).map(drop).unwrap_err(), read_err(&bytes, &limits));
}

#[test]
fn pictures_past_their_limit_are_left_out_by_a_check_as_a_whole_read_leaves_them_out() {
    let bytes = stencil((1..=4).map(|id| picture_master(id, &format!("i{id}.png"))), (1..=4).map(|id| (format!("i{id}.png"), noise(id, 5_000))));
    let limits = Limits { max_media_bytes: 12_000, ..Limits::default() };
    let (whole, report) = read_with(&bytes, &limits);
    assert_eq!(report.warning_count("media_over_budget"), 2);
    let (opened, seen) = checked(&bytes, &limits).unwrap();
    assert!(seen.iter().eq(whole.masters.iter()));
    assert_eq!(said(opened.notes()), said(&report));
    // Alone, the third is within the limit.
    assert!(opened.master(2).unwrap().shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.is_some());
}

#[test]
fn a_check_needs_the_memory_of_one_master_where_a_whole_read_needs_that_of_all() {
    let bytes = stencil((1..=40).map(|id| picture_master(id, &format!("i{id}.png"))), (1..=40).map(|id| (format!("i{id}.png"), noise(id, 100_000))));
    let (whole, report) = read_ok(&bytes);
    let room = report.stats.file_bytes + diacraft_vsdx::cost::GROWTH_BYTES;
    // Not a tenth of what the pictures are, beside the file.
    let limits = Limits { max_memory: room + 400_000, ..Limits::default() };
    let refused = read(&bytes, &limits)
        .map(|(doc, _)| doc.masters.iter().filter(|m| m.shapes.get(0).is_some_and(|s| s.foreign.as_ref().unwrap().picture.is_some())).count());
    assert!(!matches!(refused, Ok(40)), "a whole read has no room for them: {refused:?}");
    let mut seen = 0;
    let opened = LazyStencil::open_checked(bytes, &limits, &mut |_, at, master| {
        assert_eq!(Some(master), whole.masters.get(at));
        seen += 1;
    })
    .unwrap();
    assert_eq!((seen, opened.notes().warnings.len()), (40, 0));
    assert_eq!(&opened.master(39).unwrap(), whole.masters.get(39).unwrap());
}

#[test]
fn two_rows_that_name_one_part_are_two_masters_read_once_by_a_check() {
    let bytes = stencils::shared_part();
    assert!(agree(&bytes, &Limits::default()));
    let (opened, seen) = checked(&bytes, &Limits::default()).unwrap();
    assert_eq!((seen.len(), opened.masters_inflated()), (3, 2));
}

#[test]
fn what_diacraft_carries_in_a_master_is_put_in_the_master_read_alone() {
    let bytes = stencils::carried();
    assert!(agree(&bytes, &Limits::default()));
    let (whole, report) = read_ok(&bytes);
    assert_eq!((report.carry.items, report.carry.kept), (3, 3), "{:?}", report.carry);
    let opened = open(&bytes, &Limits::default());
    let shown: Vec<_> = (0..opened.master_count()).map(|at| opened.master_read(at).unwrap()).collect();
    let svg = |at: usize| shown[at].master.shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.clone().unwrap();
    assert_eq!(&*svg(0).content_type, "image/svg+xml");
    // The PNG that stands for a picture is found by the picture itself: each read has its own.
    for (read, master) in shown.iter().zip(whole.masters.iter()).take(2) {
        let picture = |master: &Arc<Master>| master.shapes.get(0).unwrap().foreign.as_ref().unwrap().picture.clone().unwrap();
        let (alone, among_all) = (read.stand_ins.png(&picture(&read.master)), whole.stand_ins.png(&picture(master)));
        assert!(alone.is_some() && alone.map(|png| &png.bytes) == among_all.map(|png| &png.bytes));
    }
    assert!(Arc::ptr_eq(&svg(0), &svg(1)), "the original that two masters show is one");
}

/// The PNG that stands for a picture is held with the master, so it is in what the master is said to be and in what is kept.
#[test]
fn the_pngs_that_stand_for_the_pictures_of_a_master_are_counted_with_it() {
    let bytes = stencils::large_stand_ins(300_000);
    let (opened, _) = checked(&bytes, &Limits::default()).unwrap();
    assert!(opened.master_read(0).unwrap().stand_ins.bytes() >= 300_000);
    assert!(opened.master_bytes(0) >= 300_000 && opened.cached().bytes >= 300_000, "{}, {:?}", opened.master_bytes(0), opened.cached());
    // One that alone is past what is kept is given and not kept.
    let bytes = stencils::large_stand_ins(usize::try_from(CACHED_BYTES).unwrap() + 1);
    let opened = open(&bytes, &Limits::default());
    assert!(opened.master_read(0).unwrap().stand_ins.bytes() > CACHED_BYTES);
    assert_eq!(opened.cached().masters, 0, "{:?}", opened.cached());
}

#[test]
fn an_original_many_masters_show_is_inflated_twice_at_the_most_by_a_check() {
    /// The relationships of DiaCraft's part and of the index that names it, which every read parses more than once.
    const SMALL: u64 = 20_000;
    for png_of_each in [false, true] {
        let bytes = stencils::one_original(12, 200_000, png_of_each);
        assert!(agree(&bytes, &Limits::default()));
        let originals = part_bytes(&bytes, |name| name.starts_with("/diacraft/"));
        assert!((200_000..210_000).contains(&originals), "the file holds the original once: {originals}");
        let before = open(&bytes, &Limits::default()).work().inflated;
        let let_go = LazyStencil::open_checked(bytes.clone(), &Limits::default(), &mut |_, _, _| {}).unwrap();
        let once = part_bytes(&bytes, |_| true) + before + SMALL;
        assert!(let_go.work().inflated <= once + originals, "{} beside {once}, a PNG for each: {png_of_each}", let_go.work().inflated);
    }
    // Where the caller keeps the masters, nothing of them is inflated again.
    let bytes = stencils::one_original(12, 200_000, false);
    let before = open(&bytes, &Limits::default()).work().inflated;
    let (kept, _) = checked(&bytes, &Limits::default()).unwrap();
    assert!(kept.work().inflated <= part_bytes(&bytes, |_| true) + before + SMALL, "{}", kept.work().inflated);
}

#[test]
fn a_stencil_can_be_read_from_several_threads() {
    fn shared<T: Send + Sync>(_: &T) {}
    let bytes = stencil((1..=8).map(|id| picture_master(id, "a.png")), [("a.png".to_owned(), noise(1, 20_000))]);
    let (whole, _) = read_ok(&bytes);
    let opened = open(&bytes, &Limits::default());
    shared(&opened);
    std::thread::scope(|scope| {
        for turn in 0..4 {
            let (opened, whole) = (&opened, &whole);
            scope.spawn(move || {
                for at in 0..8 {
                    let at = (at + turn * 2) % 8;
                    assert_eq!(&opened.master(at).unwrap(), whole.masters.get(at).unwrap());
                }
            });
        }
    });
    assert_eq!(opened.cached().masters, 8);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 300, failure_persistence: None, ..ProptestConfig::default() })]

    /// The XML of one or two parts of a file that has a little of everything, mutated and packed again with right checksums: what one read says, the other says.
    #[test]
    fn a_mutated_file_reads_the_same_one_master_at_a_time(seed in any::<u64>()) {
        let mut g = Gen(seed | 1);
        let package = if g.below(4) == 0 { orphan_seed_package() } else { seed_package() };
        let names = package.part_names();
        let chosen = [names[g.below(names.len())].clone(), names[g.below(names.len())].clone()];
        let both = g.below(3) == 0;
        let bytes = package.map_parts(|name, part| {
            if name == chosen[0] || (both && name == chosen[1]) {
                let mut inner = Gen(g.next() | 1);
                mutate(&mut inner, part);
            }
        }).build();
        agree(&bytes, &Limits::default());
    }

    /// The same of a stencil of many kinds of masters.
    #[test]
    fn a_mutated_stencil_reads_the_same_one_master_at_a_time(seed in any::<u64>()) {
        let mut g = Gen(seed | 1);
        let package = with_picture(stencil_of(stencils::kinds())).pkg();
        let names = package.part_names();
        let chosen = names[g.below(names.len())].clone();
        let bytes = package.map_parts(|name, part| {
            if name == chosen {
                let mut inner = Gen(g.next() | 1);
                mutate(&mut inner, part);
            }
        }).build();
        agree(&bytes, &Limits::default());
    }
}
