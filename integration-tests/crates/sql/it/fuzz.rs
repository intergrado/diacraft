//! The fuzz target's law (`crates/sql/fuzz/src/lib.rs`), run on the scripts of the vectors and on bytes made from a seed.

#[path = "../../../../crates/sql/fuzz/src/lib.rs"]
pub mod law;

use diacraft_testkit_base::rng::xorshift_bytes;

#[test]
fn the_law_holds_for_bytes_made_from_seeds() {
    for seed in 0..3_000_u64 {
        let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 120).unwrap());
        // Most of the inputs are the words of the language.
        if seed % 3 != 0 {
            data.iter_mut().skip(2).for_each(|byte| *byte %= 128);
        }
        law::exercise(&data);
    }
}

#[test]
fn the_law_holds_for_every_script_of_the_vectors_cut_anywhere() {
    for script in law::scripts::ALL.iter().chain(&law::scripts::MARKS) {
        for at in (0..=script.len()).filter(|at| script.is_char_boundary(*at)) {
            law::check_all(&script.as_bytes()[..at]);
        }
    }
}
