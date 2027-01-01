use super::*;

/// The places in the row whose copies are written, in order, when each that is written is due no more.
fn round(due: &[bool], front: Option<usize>) -> Vec<usize> {
    let (mut due, mut turn, mut order) = (due.to_vec(), Turn::default(), Vec::new());
    while let Some((at, after)) = next(&due, front, turn) {
        (due[at], turn) = (false, after);
        order.push(at);
    }
    order
}

#[test]
fn the_one_in_front_is_first_and_the_others_follow_in_the_order_of_the_row() {
    assert_eq!(round(&[true; 5], Some(3)), [3, 0, 1, 2, 4]);
    assert_eq!(round(&[false, true, false, true], Some(0)), [1, 3], "the one in front is not due");
    assert_eq!(round(&[true, false, true], Some(2)), [2, 0]);
    assert_eq!(round(&[false, true], None), [1]);
}

#[test]
fn none_due_gives_none() {
    let turn = Turn { front: true, behind: Some(7) };
    for due in [&[][..], &[false], &[false; 20]] {
        assert_eq!(next(due, Some(0), turn), None);
        assert_eq!(next(due, None, Turn::default()), None);
    }
    assert_eq!(next(&[false, true], Some(9), turn).map(|(at, _)| at), Some(1), "a place past the end is no drawing");
}

/// The worst there is: every copy is due again as soon as it is written. Each is written all the same, the one in front most often.
#[test]
fn nobody_starves_when_every_copy_is_always_due() {
    const DRAWINGS: usize = 20;
    for front in 0..DRAWINGS {
        let (mut turn, mut written) = (Turn::default(), [0_usize; DRAWINGS]);
        for _ in 0..2 * (DRAWINGS - 1) {
            let (at, after) = next(&[true; DRAWINGS], Some(front), turn).unwrap();
            turn = after;
            written[at] += 1;
        }
        assert!(written.iter().enumerate().all(|(at, times)| if at == front { *times == DRAWINGS - 1 } else { *times == 1 }), "{written:?}");
    }
}
