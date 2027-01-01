//! What holds of any table of up to 4 by 4 places with joined cells, against a model that paints each grid line in small equal steps.

use proptest::prelude::*;

use super::super::{Axis, Piece, Plan, plan};

/// The looks that the lines of a table here have.
const LOOKS: usize = 3;

/// Half of the widest line, in steps: a stroke reaches so far past its last corner, and a piece as short as this is not kept.
const HALF: i32 = 2;

/// A joined or single cell: the grid lines that its sides lie on, from the first to the last across and down.
#[derive(Clone, Copy, Debug)]
struct Cell {
    columns: (usize, usize),
    rows: (usize, usize),
}

/// A stretch of a grid line, in steps.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Stretch {
    axis: usize,
    line: usize,
    from: i32,
    to: i32,
}

#[derive(Clone, Debug)]
struct Table {
    /// Where the grid lines are, in steps: those down by their x, and those across by their y.
    x: Vec<i32>,
    y: Vec<i32>,
    cells: Vec<Cell>,
    strokes: Vec<Vec<Stretch>>,
}

impl Cell {
    /// Bottom, top, left and right.
    fn sides(self, table: &Table) -> [Stretch; 4] {
        let ((left, right), (bottom, top)) = (self.columns, self.rows);
        let across = |line| Stretch { axis: 0, line, from: table.x[left], to: table.x[right] };
        let down = |line| Stretch { axis: 1, line, from: table.y[bottom], to: table.y[top] };
        [across(bottom), across(top), down(left), down(right)]
    }
}

impl Stretch {
    fn holds(self, other: Stretch) -> bool {
        self.is_on_the_line_of(other) && self.from <= other.from && other.to <= self.to
    }

    /// Whether it draws the step that begins at `step` of the line of `other`.
    fn draws(self, other: Stretch, step: i32) -> bool {
        self.is_on_the_line_of(other) && self.from <= step && step < self.to
    }

    fn is_on_the_line_of(self, other: Stretch) -> bool {
        (self.axis, self.line) == (other.axis, other.line)
    }
}

impl Table {
    /// The steps along the group and those over it, for a piece of the axis `axis`.
    fn sizes(&self, axis: usize) -> (f64, f64) {
        let (width, height) = (f64::from(self.x[self.x.len() - 1]), f64::from(self.y[self.y.len() - 1]));
        if axis == 0 { (width, height) } else { (height, width) }
    }

    fn piece(&self, stretch: Stretch) -> Piece {
        let (along, over) = self.sizes(stretch.axis);
        let (axis, at) = if stretch.axis == 0 { (Axis::Across, self.y[stretch.line]) } else { (Axis::Down, self.x[stretch.line]) };
        Piece { axis, at: f64::from(at) / over, from: f64::from(stretch.from) / along, to: f64::from(stretch.to) / along }
    }

    /// The stretch that `piece` covers: it lies on a grid line and ends on whole steps.
    fn stretch(&self, piece: &Piece) -> Stretch {
        let (axis, lines) = if piece.axis == Axis::Across { (0, &self.y) } else { (1, &self.x) };
        let (along, over) = self.sizes(axis);
        let step = |share: f64, side: f64| {
            let exact = share * side;
            assert!((exact - exact.round()).abs() < 1e-6, "{piece:?} ends between two steps");
            exact.round() as i32
        };
        let at = step(piece.at, over);
        let line = lines.iter().position(|&line| line == at).expect("a piece on a grid line");
        Stretch { axis, line, from: step(piece.from, along), to: step(piece.to, along) }
    }

    /// Whether a stroke of the look draws the step that begins at `step` of the line of `on`.
    fn draws(&self, look: usize, on: Stretch, step: i32) -> bool {
        self.strokes[look].iter().any(|stroke| stroke.draws(on, step))
    }

    fn plan(&self) -> Plan {
        let cells: Vec<[Piece; 4]> = self.cells.iter().map(|cell| cell.sides(self).map(|side| self.piece(side))).collect();
        let strokes: Vec<Vec<Piece>> = self.strokes.iter().map(|look| look.iter().map(|&stroke| self.piece(stroke)).collect()).collect();
        let looks: Vec<&[Piece]> = strokes.iter().map(Vec::as_slice).collect();
        let least = [0, 1].map(|axis| (f64::from(HALF) + 1e-4) / self.sizes(axis).0);
        plan(&cells, &looks, least)
    }
}

/// The cells of a grid of `rows` and `columns`, where a cell takes the span that `spans` says for its place when all of it is free.
fn joined(rows: usize, columns: usize, spans: &[(usize, usize)]) -> Vec<Cell> {
    let mut is_taken = vec![false; rows * columns];
    let mut cells = Vec::new();
    for at in 0..rows * columns {
        if is_taken[at] {
            continue;
        }
        let (row, column) = (at / columns, at % columns);
        let under =
            |(down, across): (usize, usize)| -> Vec<usize> { (0..down).flat_map(|r| (0..across).map(move |c| at + r * columns + c)).collect() };
        let (down, across) = spans[at];
        let fits = row + down <= rows && column + across <= columns && under((down, across)).iter().all(|&place| !is_taken[place]);
        let (down, across) = if fits { (down, across) } else { (1, 1) };
        for place in under((down, across)) {
            is_taken[place] = true;
        }
        cells.push(Cell { columns: (column, column + across), rows: (row, row + down) });
    }
    cells
}

/// The strokes of each look, where `looks` says the look of each stretch between two grid lines: those of one look one after the other are one stroke, but where `splits` says that a new one begins, and
/// each reaches past its ends or not.
fn runs(ends: &[i32], (axis, line): (usize, usize), looks: &[Option<usize>], splits: &[bool], reach: bool, strokes: &mut [Vec<Stretch>]) {
    let reach = if reach { HALF } else { 0 };
    let mut from = 0;
    while from < looks.len() {
        let same = (from + 1..looks.len()).find(|&next| looks[next] != looks[from] || splits[next]).unwrap_or(looks.len());
        if let Some(look) = looks[from] {
            strokes[look].push(Stretch { axis, line, from: ends[from] - reach, to: ends[same] + reach });
        }
        from = same;
    }
}

fn table() -> impl Strategy<Value = Table> {
    // A row or column may be thinner than the widest line.
    let sides = || proptest::collection::vec(prop_oneof![1 => 1..=4i32, 4 => 5..=12i32], 1..=4usize);
    // Lines that lie over others: which axis, line, first and last end, and look they have.
    let over = || proptest::collection::vec((0..2usize, 0..5usize, 0..4usize, 1..=4usize, 0..LOOKS), 0..=3usize);
    // Most lines have the first look, so that cells take it. One in many has none.
    let look = || prop_oneof![12 => Just(Some(0)), 3 => Just(Some(1)), 1 => Just(Some(2)), 1 => Just(None)];
    (sides(), sides())
        .prop_flat_map(move |(widths, heights)| {
            let (columns, rows) = (widths.len(), heights.len());
            let edges = (rows + 1) * columns + (columns + 1) * rows;
            let span = prop_oneof![3 => Just(1usize), 2 => Just(2), 1 => Just(3)];
            let spans = proptest::collection::vec((span.clone(), span), rows * columns);
            let looks = proptest::collection::vec(look(), edges);
            let splits = proptest::collection::vec(prop::bool::weighted(0.1), edges);
            // A look that is drawn all round one cell, over the lines that are there: that cell can then have two looks to take from.
            let round = proptest::option::weighted(0.3, (0..rows * columns, 0..LOOKS));
            (Just((widths, heights)), spans, looks, splits, (over(), round), prop::bool::weighted(0.7), prop::bool::weighted(0.8))
        })
        .prop_map(|((widths, heights), spans, looks, splits, (over, round), reach, only_round_cells)| {
            let lines = |sides: &[i32]| {
                std::iter::once(0)
                    .chain(sides.iter().scan(0, |at, side| {
                        *at += side;
                        Some(*at)
                    }))
                    .collect::<Vec<i32>>()
            };
            let (x, y, columns, rows) = (lines(&widths), lines(&heights), widths.len(), heights.len());
            let cells = joined(rows, columns, &spans);
            let mut table = Table { x, y, cells, strokes: vec![Vec::new(); LOOKS] };
            let mut strokes = vec![Vec::new(); LOOKS];
            let mut first = 0;
            for (axis, count, ends) in [(0, rows + 1, table.x.clone()), (1, columns + 1, table.y.clone())] {
                for line in 0..count {
                    let stretches = first..first + ends.len() - 1;
                    first = stretches.end;
                    // A line inside a joined cell is drawn by few files.
                    let is_shown = |at: usize| {
                        let here = Stretch { axis, line, from: ends[at], to: ends[at + 1] };
                        !only_round_cells || table.cells.iter().any(|cell| cell.sides(&table).iter().any(|side| side.holds(here)))
                    };
                    let looks: Vec<Option<usize>> =
                        looks[stretches.clone()].iter().enumerate().map(|(at, look)| look.filter(|_| is_shown(at))).collect();
                    runs(&ends, (axis, line), &looks, &splits[stretches], reach, &mut strokes);
                }
            }
            let past = if reach { HALF } else { 0 };
            for (axis, line, from, long, look) in over {
                let (ends, count) = if axis == 0 { (&table.x, table.y.len()) } else { (&table.y, table.x.len()) };
                let from = from % (ends.len() - 1);
                let to = (from + long).min(ends.len() - 1);
                strokes[look].push(Stretch { axis, line: line % count, from: ends[from] - past, to: ends[to] + past });
            }
            if let Some((cell, look)) = round {
                let sides = table.cells[cell % table.cells.len()].sides(&table);
                strokes[look].extend(sides.map(|side| Stretch { from: side.from - past, to: side.to + past, ..side }));
            }
            table.strokes = strokes;
            table
        })
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 4096,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn what_is_cut_from_a_line_is_drawn_by_a_cell_of_its_look_and_the_rest_stays(table in table()) {
        let made = table.plan();
        for (cell, taken) in table.cells.iter().zip(&made.taken) {
            let holds = |look: &usize| cell.sides(&table).iter().all(|&side| (side.from..side.to).all(|step| table.draws(*look, side, step)));
            prop_assert_eq!(*taken, (0..LOOKS).find(holds), "{:?} takes the first look that holds all its sides", cell);
        }
        for (look, strokes) in table.strokes.iter().enumerate() {
            let left: Vec<Stretch> = made.left[look].iter().flatten().map(|piece| table.stretch(piece)).collect();
            let sides: Vec<(Stretch, bool)> =
                table.cells.iter().zip(&made.taken).flat_map(|(cell, taken)| cell.sides(&table).map(|side| (side, *taken == Some(look)))).collect();
            let mut is_cut = false;
            for &stroke in strokes {
                // The steps in a row that are drawn no more, by the lines or by a cell.
                let mut lost = 0;
                for step in stroke.from..stroke.to {
                    let beside: Vec<bool> = sides.iter().filter(|(side, _)| side.draws(stroke, step)).map(|&(_, took)| took).collect();
                    let is_the_cells = !beside.is_empty() && beside.iter().all(|&took| took);
                    is_cut |= is_the_cells;
                    let stays = made.left[look].is_none() || left.iter().any(|piece| piece.draws(stroke, step));
                    prop_assert!(!(is_the_cells && stays), "look {} draws the step {} of {:?} with its cells", look, step, stroke);
                    lost = if stays || is_the_cells { 0 } else { lost + 1 };
                    prop_assert!(lost <= HALF, "look {} is gone at the step {} of {:?}, where a cell without it has a side, or none has", look, step, stroke);
                }
            }
            prop_assert_eq!(made.left[look].is_some(), is_cut);
            for piece in &left {
                prop_assert!((piece.from..piece.to).all(|step| table.draws(look, *piece, step)), "{:?} was not there", piece);
                let is_whole = strokes.contains(piece) || !(table.draws(look, *piece, piece.from - 1) || table.draws(look, *piece, piece.to));
                prop_assert!(piece.to - piece.from > HALF || is_whole, "{:?} is a rest too short to be drawn", piece);
            }
        }
    }
}
