//! **What a save weighs a drawing at is at least what the drawing holds**, for each kind of thing that a drawing can repeat: the weight takes the place of what the read charged where it is less, so one
//! that says too little lets a save begin that the process cannot finish. The report that a read gives beside the drawing is weighed by itself, and so is the frame that the first of the two reads in
//! parts gives, with its report.

use diacraft_odg::test_support::weights::{held_by_a_frame, held_by_a_report, held_bytes};
use diacraft_odg::{Limits, read_frame, read_partial};
use stats_alloc::Region;

use super::need;

/// The words before a count of the child: of the drawing, of the report, and of the frame.
const COUNTED: [&str; 3] = ["WEIGHED", "REPORT", "FRAME"];

/// Reads `bytes` and prints what the drawing alone keeps and its weight, and the same of the report.
pub(super) fn print(label: &str, bytes: &[u8]) {
    let region = Region::new(crate::GLOBAL);
    let (doc, report) = read_partial(bytes, &Limits::default());
    let both = region.change();
    let weight = held_by_a_report(&report);
    drop(report);
    let drawing = region.change();
    let kept = |change: &stats_alloc::Stats| {
        (change.bytes_allocated.saturating_sub(change.bytes_deallocated), change.allocations.saturating_sub(change.deallocations))
    };
    let (both, drawing) = (kept(&both), kept(&drawing));
    println!("{} {label} {} {} {}", COUNTED[0], drawing.0, drawing.1, doc.as_ref().map_or(0, held_bytes));
    println!("{} {label} {} {} {}", COUNTED[1], both.0 - drawing.0, both.1 - drawing.1, weight);
    let region = Region::new(crate::GLOBAL);
    let frame = read_frame(bytes, &Limits::default());
    let held = kept(&region.change());
    println!("{} {label} {} {} {}", COUNTED[2], held.0, held.1, frame.as_ref().map_or(0, |(frame, report)| held_by_a_frame(frame, report)));
}

/// What a child printed of `what` of `label`: the bytes that it needs by the law of [`need`], and its weight.
fn printed(kind: &str, what: &str, label: &str, text: &str) -> (u64, u64) {
    let key = format!("{what} {label} ");
    let line = text.find(&key).and_then(|at| text.get(at + key.len()..)?.lines().next()).unwrap_or_else(|| panic!("{kind}: no weight in {text}"));
    let numbers: Vec<u64> = line.split_whitespace().map(|number| number.parse().expect("a number")).collect();
    let [kept, blocks, weight] = numbers[..] else { panic!("{kind}: {line}") };
    (need(kept, blocks), weight)
}

/// Holds the weight of the drawing with no units and of the one with `n` units of `kind` to what each needs, and the weight of the report too. (What the units alone weigh is printed: where they take the
/// place of something in the drawing with none, that is less than they need.)
pub(super) fn check(kind: &str, n: usize, text: &str) {
    let mut less = Vec::new();
    for what in COUNTED {
        let (base, full) = (printed(kind, what, "base", text), printed(kind, what, "full", text));
        let units = (full.0.saturating_sub(base.0), full.1.saturating_sub(base.1));
        let times = |(need, weight): (u64, u64)| weight as f64 / need.max(1) as f64;
        let said =
            format!("{what} {kind:<17} {n:>6} units need {} bytes, weigh {:.3} times that, and all of it {:.3}", units.0, times(units), times(full));
        eprintln!("{said}");
        if base.1 < base.0 || full.1 < full.0 {
            less.push(format!("{said}; with none {base:?}, with all {full:?}"));
        }
    }
    assert!(less.is_empty(), "{less:#?}");
}
