//! The fuzz target's law (`crates/metafile/fuzz/src/lib.rs`), run on the vectors of the page, on each cut short and with a byte changed, and on
//! bytes made from a seed.

#[path = "../../../../../crates/metafile/fuzz/src/lib.rs"]
mod target;

use diacraft_testkit_base::tsv;
use proptest::prelude::*;

const VECTORS: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../integration-tests/crates/metafile/it/svm/vectors.tsv"));

/// The seeds of the target: each vector behind the byte that takes the rest as the file.
fn seeds() -> Vec<Vec<u8>> {
    tsv::rows(VECTORS)
        .into_iter()
        .map(|row| {
            let hex = row.get("bytes");
            let bytes = (0..hex.len()).step_by(2).map(|at| u8::from_str_radix(&hex[at..at + 2], 16).unwrap());
            std::iter::once(0).chain(bytes).collect()
        })
        .collect()
}

#[test]
fn every_seed_holds_the_law_cut_short_and_with_a_byte_changed() {
    for seed in seeds() {
        for end in (0..=seed.len()).step_by(7) {
            target::exercise(&seed[..end]);
        }
        for at in (1..seed.len()).step_by(3) {
            let mut changed = seed.clone();
            changed[at] ^= 0x81;
            target::exercise(&changed);
        }
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    #[test]
    fn composed_files_and_any_bytes_hold_the_law(data in proptest::collection::vec(any::<u8>(), 0..600)) {
        target::exercise(&data);
    }
}

/// The first inputs of the target, for a run by hand.
#[test]
#[ignore = "writes the fuzz seeds when SVM_SEED_DIR names a folder; run by hand"]
fn write_fuzz_seeds() {
    let Some(dir) = std::env::var_os("SVM_SEED_DIR") else { return };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).unwrap();
    for (at, seed) in seeds().into_iter().enumerate() {
        std::fs::write(dir.join(format!("svm-{at}")), seed).unwrap();
    }
}
