use super::*;
use diacraft_testkit::package::Pkg;

/// What a read of the package of parts of `sizes` bytes has in its pool, less than it would have beside a file and a package of nothing: of a read that inflates a part when it is asked for, where
/// parts of `from` bytes and more are read shape by shape, and of a whole read.
fn counted(sizes: &[usize], from: usize) -> (u64, u64) {
    let parts = sizes.iter().enumerate().fold(Pkg::new(), |pkg, (at, size)| pkg.part(&format!("/p{at}.bin"), "a/b", vec![b'x'; *size]));
    let bytes = parts.build();
    let limits = Limits::default();
    let most = limits.max_memory - GROWTH_BYTES - bytes.len() as u64;
    let whole = Package::read(&bytes, &limits.opc).unwrap();
    let whole = most - Reader::new(&whole, &limits, bytes.len()).sheets.bytes_left();
    let parts = PackageOnDemand::open(bytes, &limits.opc).unwrap();
    crate::work::streaming_from(from, || (most - Reader::on_demand(&parts, &limits).sheets.bytes_left(), whole))
}

#[test]
fn a_read_on_demand_counts_the_parts_it_has_in_hand_at_a_time_and_never_more_than_a_whole_read_counts() {
    let sizes = [300, 5_000, 40, 4_000];
    assert_eq!(counted(&sizes, usize::MAX), (5_000, 9_340), "from their trees one part is in hand at a time");
    assert_eq!(counted(&sizes, 5_000), (9_000, 9_340), "a part read shape by shape is in hand beside a picture it shows");
    assert_eq!(counted(&sizes, 5_001), (5_000, 9_340), "no part is as large as that");
    assert_eq!(counted(&[4_000, 4_000], 0), (8_000, 8_000));
    assert_eq!(counted(&[4_000], 0), (4_000, 4_000));
}
