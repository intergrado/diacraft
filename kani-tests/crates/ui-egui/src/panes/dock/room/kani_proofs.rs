//! How large a dock may be (`widths`, `heights`) and which docks fold (`folds`), for every size a window can have.
//!
//! **Whose numbers these are.** `dock_sizes` hands over the width of the program's window, the height that is left between the ribbon and the status bar, and what a dock that faces this
//! one leaves: three numbers of egui, which are finite in a window that is shown. The two functions take any number for them, so each `clamp` in them is proved for all.
use super::*;

/// `widths` for a window of **any** width and **any** room beside a dock that faces this one, NaN and both infinities included: no panic, least <= first <= most, the least is 200 and the most
/// never over 460. A dock that is wider than its least leaves the drawing its 150 points.
#[kani::proof]
fn a_dock_beside_the_drawing_opens_between_its_least_and_its_most() {
    let screen: f32 = kani::any();
    let free: Option<f32> = kani::any();
    let (first, least, most) = widths(screen, free);
    assert!((least == 200.0) & (least <= first) & (first <= most) & (most <= 460.0));
    assert!((first == 280.0) | (first == most));
    if let Some(free) = free.filter(|free| free.is_finite()) {
        assert!((most == least) | (most <= free - LEAST_WIDTH));
    }
    kani::cover!(screen.is_nan(), "a window of no width");
    kani::cover!((first == 280.0) & (most == 460.0), "a wide window");
    kani::cover!((most == least) & (screen > 1000.0), "a wide window that another dock fills");
    kani::cover!((first < 280.0) & (first > least), "a narrow window");
}

/// `heights` for a band of **any** height and **any** room beside a dock that faces this one: no panic, least <= first <= most, and a dock that is higher than its least takes no more than half
/// the band and leaves the drawing its 130 points.
#[kani::proof]
fn a_dock_above_or_below_the_drawing_opens_between_its_least_and_its_most() {
    let band: f32 = kani::any();
    let free: Option<f32> = kani::any();
    let (first, least, most) = heights(band, free);
    assert!((least == 114.0) & (least <= first) & (first <= most) & most.is_finite());
    assert!((first == 224.0) | (first == most));
    assert!((most == least) | (most <= band * 0.5));
    if let Some(free) = free.filter(|free| free.is_finite()) {
        assert!((most == least) | (most <= free - LEAST_HEIGHT));
    }
    kani::cover!(band.is_nan(), "a band of no height");
    kani::cover!(first == 224.0, "room for eight lines");
    kani::cover!((most == least) & (band > 1000.0), "a high band that another dock fills");
}

/// `folds` in **any** room, NaN and both infinities included, for the sizes that `folds_at` hands over: a dock at one side or both or at none, the Shapes window or not, and none, one or two strips
/// that are there already. The docks fold from the first on, one that is not there never does, what is left then fits unless every dock is folded, and the last to fold had to. For other sizes
/// `docks_of_any_size_fold_from_the_first_on` of the unit tests holds the same: with sizes drawn from 1,024 numbers there was no answer in 300 seconds.
#[kani::proof]
#[kani::unwind(5)]
fn docks_fold_from_the_first_on_and_no_more_than_have_to() {
    let room: f32 = kani::any();
    let (dock, shapes, kept) = if kani::any() { (200.0, 120.0, LEAST_WIDTH) } else { (114.0, 120.0, LEAST_HEIGHT) };
    let there: [bool; 3] = [kani::any(), kani::any(), kani::any()];
    let least = [if there[0] { dock } else { 0.0 }, if there[1] { dock } else { 0.0 }, if there[2] { shapes } else { 0.0 }];
    let strips = match kani::any::<u8>() % 3 {
        0 => 0.0,
        1 => STRIP,
        _ => 2.0 * STRIP,
    };
    let kept = kept + strips;
    let folded = folds(room, kept, least);
    let taken = |of: [bool; 3]| {
        let part = |at: usize| if of[at] { STRIP } else { least[at] };
        kept + part(0) + part(1) + part(2)
    };
    assert!((!folded[0] | there[0]) & (!folded[1] | there[1]) & (!folded[2] | there[2]));
    assert!(!folded[1] | folded[0] | !there[0]);
    assert!(!folded[2] | ((folded[0] | !there[0]) & (folded[1] | !there[1])));
    assert!((taken(folded) <= room) | ((folded[0] == there[0]) & (folded[1] == there[1]) & (folded[2] == there[2])));
    let before = [folded[0] & (folded[1] | folded[2]), folded[1] & folded[2], false];
    assert!((!folded[0] & !folded[1] & !folded[2]) | !(taken(before) <= room));
    kani::cover!(!folded[0] & there[0], "room for all");
    kani::cover!(folded[0] & !folded[1] & there[1], "one folds");
    kani::cover!(folded[0] & folded[1] & folded[2], "all fold");
    kani::cover!(!there[0] & folded[1], "a dock that is not there does not fold");
    kani::cover!(room.is_nan() & folded[2], "a room that is no number");
}
