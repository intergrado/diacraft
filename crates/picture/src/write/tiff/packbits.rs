//! PackBits: a row as runs of one byte and stretches of bytes that stand as they are.

/// Appends `row` to `out`: a run of three or more equal bytes as a header and the byte, the rest behind headers that count
/// them. A header counts at most 128 bytes.
pub(super) fn pack(row: &[u8], out: &mut Vec<u8>) {
    let mut rest = row;
    while let Some(&first) = rest.first() {
        let (header, taken, is_run) = headed(first, rest);
        out.push(header);
        // The byte of a run stands once.
        out.extend(rest.iter().take(if is_run { 1 } else { taken }));
        rest = rest.get(taken..).unwrap_or_default();
    }
}

/// What goes down next for `rest`, whose first byte is `first`: the header, how many of the bytes it counts, and whether they are a run.
fn headed(first: u8, rest: &[u8]) -> (u8, usize, bool) {
    let run = rest.iter().take(128).take_while(|&&byte| byte == first).count();
    if run >= 3 {
        // 257 less the run: 254 for three, down to 129 for 128.
        (header(257 - run), run, true)
    } else {
        let literal = literals(rest);
        (header(literal - 1), literal, false)
    }
}

/// How many of the first bytes stand as they are: up to 128, and up to the next run of three.
fn literals(bytes: &[u8]) -> usize {
    let most = bytes.len().min(128);
    let run_at = |at: &usize| matches!(bytes.get(*at..*at + 3), Some([a, b, c]) if a == b && b == c);
    (1..most).find(run_at).unwrap_or(most)
}

/// A header byte; the counts here are below 256.
fn header(count: usize) -> u8 {
    count.to_le_bytes()[0]
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/picture/src/write/tiff/packbits/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/picture/src/write/tiff/packbits/kani_proofs.rs"]
mod kani_proofs;
