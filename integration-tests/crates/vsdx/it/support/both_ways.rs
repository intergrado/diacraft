//! A page or master part read from its tree and shape by shape: the two reads come to the same.

use diacraft_doc::Document;
use diacraft_vsdx::{Limits, ReadReport, VsdxError, read_partial, work};

/// A read that a test made is made again shape by shape when the package is no larger than this, inflated.
const CHECKED_MOST: u64 = 256 * 1024;

/// What a read comes to.
pub(crate) type Outcome = (Result<Document, VsdxError>, ReadReport);

/// `report` without the figures of what the read had in hand: a page that is read shape by shape holds a smaller tree.
pub(crate) fn without_the_trees(mut report: ReadReport) -> ReadReport {
    report.stats.max_tree_bytes = 0;
    report.stats.memory_peak = 0;
    report
}

/// `bytes` read with every page and master part taken from its tree.
pub(crate) fn from_trees(bytes: &[u8], limits: &Limits) -> Outcome {
    let before = work::parts_streamed();
    let read = work::streaming_from(usize::MAX, || read_partial(bytes, limits));
    assert_eq!(work::parts_streamed(), before, "every part is read from its tree");
    read
}

/// `bytes` read with every page and master part taken shape by shape, and how many such parts there were.
pub(crate) fn shape_by_shape(bytes: &[u8], limits: &Limits) -> (Outcome, u64) {
    let before = work::parts_streamed();
    let read = work::streaming_from(0, || read_partial(bytes, limits));
    (read, work::parts_streamed() - before)
}

/// `bytes` read both ways, which must read: the same document and the same report.
pub(crate) fn read_both_ways(what: &str, bytes: &[u8], limits: &Limits) -> (Document, ReadReport) {
    let (tree, tree_report) = from_trees(bytes, limits);
    let ((stream, stream_report), parts) = shape_by_shape(bytes, limits);
    let tree = tree.unwrap_or_else(|e| panic!("{what}: {} ({e})", e.class()));
    let stream = stream.unwrap_or_else(|e| panic!("{what}, shape by shape: {} ({e})", e.class()));
    assert!(parts > 0, "{what}: no part was read shape by shape");
    assert!(stream == tree, "{what}: another document shape by shape");
    assert_eq!(without_the_trees(stream_report.clone()), without_the_trees(tree_report), "{what}");
    (stream, stream_report)
}

/// `bytes` read both ways, which must be refused: the same error, at the same part.
pub(crate) fn refused_both_ways(what: &str, bytes: &[u8], limits: &Limits) -> VsdxError {
    let (tree, tree_report) = from_trees(bytes, limits);
    let ((stream, stream_report), parts) = shape_by_shape(bytes, limits);
    assert!(parts > 0, "{what}: no part was read shape by shape");
    let (Err(tree), Err(stream)) = (tree, stream) else { panic!("{what}: a file that must be refused was read") };
    assert_eq!(stream, tree, "{what}: another refusal shape by shape");
    assert_eq!(stream_report.refused_at, tree_report.refused_at, "{what}: refused at another place");
    stream
}

/// Reads `bytes`, which the test's own read refused, again shape by shape: refused too, for the same fault or for another that stands before it in a page (a tree of a page is made before anything of
/// it is read, and finds a fault of its XML first).
pub(crate) fn check_refused(bytes: &[u8], limits: &Limits) {
    let ((stream, _), _) = shape_by_shape(bytes, limits);
    let Err(refusal) = stream else { panic!("the file is refused from its trees and read shape by shape") };
    assert!(!refusal.to_string().chars().any(char::is_control), "{refusal:?}");
}

/// Reads `bytes` again shape by shape, beside a read of the test's own that came to `doc` and `report`: nothing for a large package, and for a budget that the test made tight, where the two may end
/// otherwise. The read is made on a thread of its own, so that no count of the test's moves.
pub(crate) fn check(bytes: &[u8], limits: &Limits, doc: &Document, report: &ReadReport) {
    if report.stats.uncompressed_bytes > CHECKED_MOST || limits.max_memory != Limits::default().max_memory {
        return;
    }
    let ((stream, stream_report), _) =
        std::thread::scope(|scope| scope.spawn(|| shape_by_shape(bytes, limits)).join()).expect("the read shape by shape ends");
    let stream = stream.unwrap_or_else(|e| panic!("the file reads from its trees and not shape by shape: {} ({e})", e.class()));
    assert!(stream == *doc, "another document shape by shape");
    assert_eq!(without_the_trees(stream_report), without_the_trees(report.clone()), "another report shape by shape");
}
