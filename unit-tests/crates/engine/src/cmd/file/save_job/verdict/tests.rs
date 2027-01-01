use super::*;

#[test]
fn a_drawing_of_another_version_is_never_clean_and_one_that_is_gone_is_told_nothing() {
    let versions = [0, 1, 2, usize::MAX];
    for then in versions {
        for now in versions {
            assert_eq!(Verdict::of(then, now, false), Verdict::Gone, "{then} {now}");
            let there = Verdict::of(then, now, true);
            assert_eq!(there == Verdict::Saved, then == now, "{then} {now}");
            assert_eq!(there == Verdict::Behind, then != now, "{then} {now}");
        }
    }
}
