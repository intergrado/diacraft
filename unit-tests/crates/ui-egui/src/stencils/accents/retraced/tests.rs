use super::*;

/// Two squares made into one ring by a bridge from (1, 0) to (2, 0), walked out and back.
const BRIDGED: [P; 11] =
    [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (3.0, 1.0), (2.0, 1.0), (2.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];

#[test]
fn a_ring_with_a_bridge_is_outlined_as_the_two_parts_it_joins() {
    let found = pieces(&BRIDGED, true).unwrap();
    assert_eq!(found.len(), 2, "{found:?}");
    // The first is whole over the place where the ring begins.
    assert_eq!(found[0], [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0), (1.0, 0.0)]);
    assert_eq!(found[1], [(2.0, 0.0), (3.0, 0.0), (3.0, 1.0), (2.0, 1.0), (2.0, 0.0)]);
}

#[test]
fn a_rule_walked_out_and_back_is_drawn_once() {
    // Down the side, out along a rule and back, down, and out along the next.
    let ruled = [(0.0, 2.0), (0.0, 1.0), (5.0, 1.0), (0.0, 1.0), (0.0, 0.0), (5.0, 0.0)];
    let found = pieces(&ruled, false).unwrap();
    assert_eq!(found, [vec![(0.0, 2.0), (0.0, 1.0), (5.0, 1.0)], vec![(0.0, 1.0), (0.0, 0.0), (5.0, 0.0)]]);
    // The same path as a fill shows nothing along the first rule.
    assert_eq!(pieces(&ruled, true).unwrap(), [vec![(0.0, 2.0), (0.0, 1.0)], vec![(0.0, 1.0), (0.0, 0.0), (5.0, 0.0)]]);
}

#[test]
fn a_path_that_never_runs_over_itself_is_drawn_as_it_is() {
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
    // One that crosses itself, one with a place repeated, a single place and none.
    let crossed = [(0.0, 0.0), (1.0, 1.0), (1.0, 0.0), (0.0, 1.0), (0.0, 0.0)];
    let repeated = [(0.0, 0.0), (0.0, 0.0), (1.0, 0.0), (1.0, 0.0), (1.0, 1.0)];
    for path in [&square[..], &crossed, &repeated, &[(1.0, 1.0)], &[]] {
        assert_eq!((pieces(path, true), pieces(path, false)), (None, None), "{path:?}");
    }
    // A line there and back is one line, and as a fill nothing at all.
    let there_and_back = [(0.0, 0.0), (1.0, 0.0), (0.0, 0.0)];
    assert_eq!(pieces(&there_and_back, false).unwrap(), [vec![(0.0, 0.0), (1.0, 0.0)]]);
    assert_eq!(pieces(&there_and_back, true).unwrap(), Vec::<Vec<P>>::new());
}

/// Each step of `path` from one place to another, in its order.
fn steps_of(path: &[P]) -> Vec<(P, P)> {
    path.windows(2).map(|step| (step[0], step[1])).filter(|(a, b)| a != b).collect()
}

/// Every path of up to six steps among four places: the pieces are together the steps of the path, but for a stretch that is walked more than once, which a line shows once, and a fill once where it
/// is walked an odd number of times and never else. A piece never jumps from one place to another that the path does not go to from there, and none is a place alone.
#[test]
fn the_pieces_of_every_short_path_are_together_the_whole_of_it() {
    const PLACES: [P; 4] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let (mut whole, mut parted) = (0, 0);
    for count in 0..=7_u32 {
        for number in 0..4_usize.pow(count) {
            let path: Vec<P> = (0..count).map(|at| PLACES[number / 4_usize.pow(at) % 4]).collect();
            let steps = steps_of(&path);
            let is_same = |a: &(P, P), b: &(P, P)| a == b || (a.0, a.1) == (b.1, b.0);
            let walks = |step: &(P, P)| steps.iter().filter(|other| is_same(step, other)).count();
            for filled in [false, true] {
                let Some(found) = pieces(&path, filled) else {
                    assert!(steps.iter().all(|step| walks(step) == 1), "{path:?}");
                    whole += 1;
                    continue;
                };
                assert!(steps.iter().any(|step| walks(step) > 1), "{path:?}");
                let is_first = |at: usize| !steps[..at].iter().any(|before| is_same(before, &steps[at]));
                let is_due = |at: usize| is_first(at) && (!filled || walks(&steps[at]) % 2 == 1);
                let mut due: Vec<(P, P)> = (0..steps.len()).filter(|&at| is_due(at)).map(|at| steps[at]).collect();
                let mut drawn: Vec<(P, P)> = found.iter().flat_map(|piece| steps_of(piece)).collect();
                assert!(found.iter().all(|piece| piece.len() > 1), "{path:?}: {found:?}");
                let order = |a: &(P, P), b: &(P, P)| a.partial_cmp(b).unwrap();
                due.sort_by(order);
                drawn.sort_by(order);
                assert_eq!(drawn, due, "{path:?}, filled {filled}: {found:?}");
                parted += 1;
            }
        }
    }
    assert!(whole > 1_000 && parted > 10_000, "{whole} whole, {parted} parted");
}

/// A filled triangle whose first edge is walked out, back and out again: the edge is one of its outline, which is one ring.
#[test]
fn an_edge_of_a_fill_that_is_walked_three_times_is_in_its_outline() {
    let path = [(0.0, 0.0), (1.0, 0.0), (0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 0.0)];
    assert_eq!(pieces(&path, true).unwrap(), [vec![(1.0, 0.0), (1.0, 1.0), (0.0, 0.0), (1.0, 0.0)]]);
}
