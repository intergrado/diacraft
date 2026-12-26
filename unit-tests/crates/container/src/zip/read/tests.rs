use super::*;
use crate::zip::ArchiveWriter;

#[expect(clippy::cast_possible_truncation, reason = "the test writes fewer than 256 entries")]
fn archive(count: usize) -> Vec<u8> {
    let mut writer = ArchiveWriter::new();
    for k in 0..count {
        writer.add(&format!("p{k}.bin"), &vec![k as u8; 1_000 + k], Method::Stored).unwrap();
    }
    writer.finish().unwrap()
}

fn piece_of(parts: &[Vec<u8>]) -> Option<Piece> {
    Some(parts.iter().map(|data| Probed::Read(Ok(data.clone()), Work::default())).collect())
}

/// The jobs a plan makes for entries `0..count`, and the sums of what is read of them.
fn settle(file: &[u8], count: usize, pieces: Vec<Option<Piece>>) -> (Archive<'_>, Vec<Result<Vec<u8>, ContainerError>>) {
    let mut archive = Archive::read(file, &crate::Limits::default()).unwrap();
    let indices: Vec<usize> = (0..count).collect();
    let (jobs, _) = archive.plan_inflate(&indices);
    let jobs = jobs.unwrap();
    // A caller that goes on past `zip_corrupt`, as the readers do.
    let tolerate = |e: &ContainerError| matches!(e, ContainerError::ZipCorrupt { .. });
    let out = archive.settle_pieces(&indices, &jobs, pieces, &tolerate, &mut Work::default());
    (archive, out)
}

#[test]
fn a_thread_that_failed_ends_the_results_with_an_error_no_caller_goes_on_past_and_what_was_read_before_it_is_counted() {
    let file = archive(5);
    let first = piece_of(&[vec![0u8; 1_000], vec![1u8; 1_001]]);
    let (archive, out) = settle(&file, 5, vec![first, None, piece_of(&[vec![2u8; 1_002]])]);
    assert_eq!(out.len(), 3, "the results end at the thread that failed");
    assert!(out[0].is_ok() && out[1].is_ok());
    let error = out[2].as_ref().unwrap_err();
    assert_eq!(error.class(), "out_of_memory", "a thread that failed is not damage in the file, which a reader would skip: {error}");
    assert_eq!(archive.total, 2_001, "the package total counts the entries read before the failure");
    assert!(archive.read[0] && archive.read[1] && !archive.read[2]);
}

#[test]
fn pieces_that_are_not_the_entries_given_end_the_results_alike_and_count_what_was_read() {
    let file = archive(5);
    // Three entries given and a piece that holds four reads: the fourth is no entry given.
    let (archive, out) = settle(&file, 3, vec![piece_of(&[vec![0u8; 1_000], vec![1u8; 1_001], vec![2u8; 1_002], vec![3u8; 1_003]])]);
    assert_eq!(out.len(), 4);
    assert_eq!(out[3].as_ref().unwrap_err().class(), "out_of_memory");
    assert_eq!(archive.total, 3_003);
}

#[test]
fn a_tolerated_error_after_entries_that_were_read_leaves_them_counted_and_the_read_goes_on() {
    let file = archive(5);
    let damaged: Option<Piece> = Some(vec![Probed::Read(Err(corrupt("an entry that is damaged".to_owned())), Work::default())]);
    let mut pieces = vec![piece_of(&[vec![0u8; 1_000], vec![1u8; 1_001]]), damaged];
    pieces.push(piece_of(&[vec![3u8; 1_003]]));
    let (archive, out) = settle(&file, 4, pieces);
    assert_eq!(out.len(), 4, "the read went on past the damaged entry");
    assert_eq!(archive.total, 1_000 + 1_001 + 1_003, "the damaged entry is no part of the total, the others are");
}
