//! What holds for any bytes read as XPDL: a drawing within the limits or a refusal in words, the same twice.

use diacraft_testkit_base::rng::xorshift_bytes;

use crate::fuzz::law::xpdl::{PIECES, check, exercise, package};

/// Whether every element `piece` opens it closes.
fn is_whole(piece: &str) -> bool {
    let closed = piece.matches("</").count();
    piece.matches('<').count() - closed == closed + piece.matches("/>").count()
}

#[test]
fn packages_put_together_from_their_parts_are_drawn_within_the_limits() {
    let whole: Vec<u8> = (0..u8::try_from(PIECES.len()).unwrap()).filter(|at| is_whole(PIECES[usize::from(*at)])).collect();
    assert!(whole.len() > 35 && whole.len() < PIECES.len());
    let mut read = 0;
    for seed in 0..3_000_u64 {
        let mut data = xorshift_bytes(seed, 3 + usize::try_from(seed % 40).unwrap());
        data.iter_mut().skip(2).for_each(|byte| *byte = whole[usize::from(*byte) % whole.len()]);
        read += usize::from(check(&package(&data)));
    }
    assert!(read == 3_000, "{read} of the packages are read");
}

#[test]
fn any_bytes_are_a_drawing_or_a_refusal() {
    for seed in 0..1_000_u64 {
        let mut data = xorshift_bytes(seed, 4 + usize::try_from(seed % 120).unwrap());
        exercise(&data);
        if seed % 3 != 0 {
            data.iter_mut().skip(2).for_each(|byte| *byte %= 60);
        }
        exercise(&data);
    }
}

#[test]
fn a_package_cut_anywhere_is_refused() {
    let body: Vec<u8> = (0..u8::try_from(PIECES.len()).unwrap()).filter(|at| is_whole(PIECES[usize::from(*at)])).collect();
    let whole = package(&[&[3, 2], body.as_slice()].concat());
    assert!(check(&whole));
    for at in (0..whole.len() - 1).step_by(11) {
        assert!(!check(&whole[..at]), "cut at {at}");
    }
}
