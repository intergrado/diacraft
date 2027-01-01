use super::*;

/// The height of a line of words and the width that a mark's margin takes, as shares of a mark of 9 mm in letters of 8 points.
const LINE: f64 = 0.376;
const MARGIN: f64 = 0.157;

const FORMS: [Form; 5] = [Form::Block, Form::Line, Form::Ruler, Form::Divided, Form::Cylindrical];
const TICKS: [Tick; 4] = [Tick::Line, Tick::Extended, Tick::Inside, Tick::Outside];
const PLACES: [Across; 3] = [Across::Upper, Across::Middle, Across::Lower];

/// Marks `way` apart whose words are `words` wide on one line.
fn marks(count: u32, way: f64, words: f64) -> Vec<Spot> {
    (0..count).map(|i| Spot { along: f64::from(i) * way, words, margin: MARGIN }).collect()
}

/// How high words `words` wide are in a block `wide` wide.
fn tall(words: f64, wide: f64) -> f64 {
    LINE * (words / (wide - 2.0 * MARGIN).max(0.1)).ceil()
}

/// The stretch of the line and the heights that the words of a mark take.
fn taken(spot: &Spot, dress: &Dress) -> [f64; 4] {
    let inner = spot.words.min(dress.wide - 2.0 * spot.margin);
    let high = tall(spot.words, dress.wide);
    let middle = spot.along + dress.side * (dress.off + spot.margin + inner / 2.0);
    // The words stand in the middle of their block.
    let low = dress.at + dress.grows * BLOCK.max(high + 2.0 * MARGIN) / 2.0 - high / 2.0;
    [middle - inner / 2.0, low, middle + inner / 2.0, low + high]
}

/// Every bar: each form, kind and place of the marks and place of the dates, the marks either way up, and as an expanded timeline too.
fn bars() -> Vec<Bar> {
    let mut out = Vec::new();
    for form in FORMS {
        for tick in TICKS {
            for ticks in PLACES {
                for dates in PLACES {
                    for (is_over, keeps_inside, high) in [(false, false, 1.0), (true, false, 1.0), (false, true, 1.0), (false, false, 1.6)] {
                        out.push(Bar { form, tick, ticks, dates, high, is_upside_down: is_over, is_backwards: is_over, keeps_inside });
                    }
                }
            }
        }
    }
    out
}

#[test]
fn no_date_lies_over_a_tick_an_edge_of_the_bar_or_another_date() {
    for bar in bars() {
        for (count, way, words) in [(7, 4.23, 1.7), (13, 1.95, 1.7), (26, 1.0, 1.7), (3, 12.0, 4.4), (7, 4.23, 4.4), (2, 1.0, 4.4), (1, 0.0, 1.7)] {
            let spots = marks(count, way, words);
            let row = lay(&bar, &spots, |i, wide| tall(spots[i].words, wide));
            assert_eq!(row.len(), spots.len());
            assert!(!row[0].is_hidden, "{bar:?}: the first date shows");
            let (low, high) = bar.edges();
            let shown: Vec<[f64; 4]> = spots.iter().zip(&row).filter(|(_, dress)| !dress.is_hidden).map(|(spot, dress)| taken(spot, dress)).collect();
            for [left, bottom, right, top] in &shown {
                for (spot, dress) in spots.iter().zip(&row) {
                    let crosses = |from: f64, to: f64| spot.along > *left && spot.along < *right && from.max(*bottom) < to.min(*top);
                    assert!(!crosses(dress.from, dress.to), "{bar:?}: a tick from {} to {} in {bottom} to {top}", dress.from, dress.to);
                    assert!(!dress.is_twice || !crosses(1.0 - dress.to, 1.0 - dress.from), "{bar:?}: the other tick in {bottom} to {top}");
                }
                for edge in [low, high] {
                    assert!(edge <= *bottom + 1e-9 || edge >= *top - 1e-9, "{bar:?}: an edge at {edge} in {bottom} to {top}");
                }
            }
            for pair in shown.windows(2) {
                assert!(pair[0][2] <= pair[1][0] + 1e-9, "{bar:?}, {count} marks {way} apart: {:?} and {:?}", pair[0], pair[1]);
            }
        }
    }
}

#[test]
fn a_date_under_the_bar_begins_at_the_lower_end_of_a_tick_that_points_down() {
    let bar = |tick, ticks, dates| Bar {
        form: Form::Block,
        tick,
        ticks,
        dates,
        high: 1.0,
        is_upside_down: false,
        is_backwards: false,
        keeps_inside: false,
    };
    let spots = marks(7, 4.23, 1.7);
    let second = |bar: &Bar| lay(bar, &spots, |_, _| LINE)[1];
    let at = |tick, ticks, dates| (second(&bar(tick, ticks, dates)).at, second(&bar(tick, ticks, dates)).grows);
    assert_eq!(at(Tick::Outside, Across::Lower, Across::Lower), (-REACH, -1.0));
    assert_eq!(at(Tick::Outside, Across::Upper, Across::Lower), (0.0, -1.0), "the tick is over the bar");
    assert_eq!(at(Tick::Outside, Across::Middle, Across::Upper), (1.0 + REACH, 1.0), "a tick at each edge");
    assert_eq!(at(Tick::Line, Across::Middle, Across::Lower), (0.0, -1.0));
    assert_eq!(at(Tick::Extended, Across::Middle, Across::Upper), (1.0 + REACH, 1.0));
}

#[test]
fn the_first_and_the_last_date_stand_further_from_the_bar_than_the_dates_between_them() {
    let spots = marks(7, 4.23, 1.7);
    for (dates, step) in [(Across::Lower, -REACH), (Across::Upper, REACH)] {
        let bar = Bar {
            form: Form::Line,
            tick: Tick::Line,
            ticks: Across::Middle,
            dates,
            high: 1.0,
            is_upside_down: false,
            is_backwards: false,
            keeps_inside: false,
        };
        let row = lay(&bar, &spots, |_, _| LINE);
        let from: Vec<f64> = row.iter().map(|dress| dress.at - row[1].at).collect();
        assert!(from.iter().zip([step, 0.0, 0.0, 0.0, 0.0, 0.0, step]).all(|(at, far)| (at - far).abs() < 1.0e-9), "{dates:?}: {from:?}");
        assert!(row[1].wide < row[0].wide && row[0].wide == row[6].wide, "the two have the wider block: {row:?}");
    }
}

#[test]
fn a_date_in_the_bar_has_its_middle_on_the_mark_where_the_tick_leaves_its_words_free() {
    let bar = |tick, ticks| Bar {
        form: Form::Block,
        tick,
        ticks,
        dates: Across::Middle,
        high: 1.0,
        is_upside_down: false,
        is_backwards: false,
        keeps_inside: false,
    };
    let spots = marks(7, 4.23, 1.7);
    let sides = |bar: &Bar| lay(bar, &spots, |_, _| LINE).iter().map(|dress| dress.side).collect::<Vec<_>>();
    assert_eq!(sides(&bar(Tick::Outside, Across::Lower)), [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0], "the ends of the bar are edges");
    assert_eq!(sides(&bar(Tick::Line, Across::Middle)), [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, -1.0], "a tick through the words");
}

#[test]
fn a_date_in_the_bar_stands_beside_its_tick_and_the_row_goes_under_the_bar_where_one_has_no_room() {
    let bar = Bar {
        form: Form::Block,
        tick: Tick::Line,
        ticks: Across::Middle,
        dates: Across::Middle,
        high: 1.0,
        is_upside_down: false,
        is_backwards: false,
        keeps_inside: false,
    };
    let spots = marks(7, 4.23, 1.7);
    let row = lay(&bar, &spots, |i, wide| tall(spots[i].words, wide));
    let sides: Vec<f64> = row.iter().map(|dress| dress.side).collect();
    assert_eq!(sides, [1.0, 1.0, 1.0, 1.0, 1.0, 1.0, -1.0], "the last date ends at the finish");
    assert!(row.iter().all(|dress| dress.grows == 0.0 && dress.at == 0.5 && !dress.is_hidden));
    let crowded = marks(13, 1.95, 1.7);
    assert!(lay(&bar, &crowded, |i, wide| tall(crowded[i].words, wide)).iter().all(|dress| dress.grows < 0.0), "the last way holds one date");
}

#[test]
fn a_date_that_would_lie_over_the_one_before_it_or_over_the_last_does_not_show() {
    let bar = Bar {
        form: Form::Block,
        tick: Tick::Line,
        ticks: Across::Lower,
        dates: Across::Lower,
        high: 1.0,
        is_upside_down: false,
        is_backwards: false,
        keeps_inside: false,
    };
    let spots = marks(8, 1.0, 1.7);
    let hidden: Vec<bool> = lay(&bar, &spots, |_, _| LINE).iter().map(|dress| dress.is_hidden).collect();
    assert_eq!(hidden, [false, true, false, true, false, true, true, false]);
    let wide = lay(&bar, &marks(3, 12.0, 4.4), |_, _| LINE);
    assert!(wide.iter().all(|dress| dress.wide >= 4.4 + 2.0 * MARGIN), "each is on one line: {wide:?}");
}
