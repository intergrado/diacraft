//! What holds for every file with places: where they are counted from and what the programs are called makes no difference.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::{End, Frame, Place, Point};
use diacraft_bpmn::notes::{class, xpdl_class};
use diacraft_testkit_base::rng::xorshift_bytes;

use super::{along_with, at, before_processes, end, is_at, on_border, start};
use crate::fuzz::law::check_drawing;
use crate::support::{flow, noted, one_process, open, route, task};

const SEEDS: std::ops::Range<u64> = 0..400;

/// What a made file is moved by, and what its programs are called.
#[derive(Clone, Copy)]
struct Made<'a> {
    by: (i32, i32),
    tools: [&'a str; 2],
}

/// Whole numbers that follow from a seed.
struct Dice {
    bytes: std::vec::IntoIter<u8>,
}

impl Dice {
    fn new(seed: u64) -> Dice {
        Dice { bytes: xorshift_bytes(seed, 4_096).into_iter() }
    }

    /// A number from 0, less than `count`.
    fn below(&mut self, count: u8) -> i32 {
        i32::from(self.bytes.next().unwrap() % count)
    }
}

/// A process of up to 12 steps without a pool or a block, some of them without a place, with flows and associations between them. `seed` says all but what `made` does.
fn file(seed: u64, made: Made<'_>) -> String {
    let mut dice = Dice::new(seed);
    let count = 2 + dice.below(11);
    let place = |dice: &mut Dice| {
        let (x, y) = (dice.below(120) * 5 + made.by.0, dice.below(120) * 5 + made.by.1);
        let size = if dice.below(4) > 0 { format!(",{},{}", 20 + dice.below(100), 20 + dice.below(80)) } else { String::new() };
        let tool = [String::new(), format!(r#" ToolId="{}""#, made.tools[0]), format!(r#" ToolId="{}""#, made.tools[1])];
        format!("{x},{y}{size}{}", tool[usize::try_from(dice.below(3)).unwrap()])
    };
    let mut steps = String::new();
    for number in 0..count {
        let id = format!("t{number}");
        let step = match dice.below(6) {
            0 => start(&id),
            1 => end(&id),
            2 => route(&id, ""),
            3 => on_border(&id, "t0"),
            _ => task(&id),
        };
        let places: Vec<String> = (0..dice.below(4)).map(|_| place(&mut dice)).collect();
        steps.push_str(&at(&step, &places.iter().map(String::as_str).collect::<Vec<_>>()));
    }
    let path = |dice: &mut Dice| {
        let mut point = || format!("{},{}", dice.below(120) * 5 + made.by.0, dice.below(120) * 5 + made.by.1);
        let points = [point(), point(), point(), point()];
        points[..usize::try_from(dice.below(5)).unwrap()].join(" ")
    };
    let (mut flows, mut associations) = (String::new(), String::new());
    for number in 0..count {
        let (from, to) = (dice.below(12), dice.below(12));
        flows.push_str(&along_with(&flow(&format!("f{number}"), &format!("t{from}"), &format!("t{to}")), &path(&mut dice), ""));
        let source = if dice.below(2) > 0 { format!(r#"Source="t{from}""#) } else { String::new() };
        associations.push_str(&along_with(&format!(r#"<Association Id="a{number}" {source}/>"#), &path(&mut dice), ""));
    }
    before_processes(&one_process(&steps, &flows), &format!("<Associations>{associations}</Associations>"))
}

fn is_same_place(one: &Place, other: &Place) -> bool {
    match (one, other) {
        (Place::At(one), Place::At(other)) => is_same_frame(one, other),
        (one, other) => one == other,
    }
}

fn is_same_frame(one: &Frame, other: &Frame) -> bool {
    is_at(one.centre, other.centre.0, other.centre.1) && is_at(one.size, other.size.0, other.size.1)
}

fn is_same_path(one: &[Point], other: &[Point]) -> bool {
    one.len() == other.len() && one.iter().zip(other).all(|(one, other)| is_at(*one, other.0, other.1))
}

/// Holds when both draw the same, to a millionth of an inch.
fn assert_same(one: &Drawing, other: &Drawing, what: &str) {
    assert_eq!(one.pages.len(), other.pages.len(), "{what}");
    for (one, other) in one.pages.iter().zip(&other.pages) {
        let sizes = one.size.zip(other.size);
        assert!(sizes.map_or(one.size == other.size, |(one, other)| is_at(one, other.0, other.1)), "{what}: {:?} and {:?}", one.size, other.size);
        assert_eq!((one.nodes.len(), one.links.len()), (other.nodes.len(), other.links.len()), "{what}");
        for (one, other) in one.nodes.iter().zip(&other.nodes) {
            assert!(one.label == other.label && is_same_place(&one.place, &other.place), "{what}: {one:?} and {other:?}");
        }
        for (one, other) in one.links.iter().zip(&other.links) {
            let is_same = one.label == other.label && (one.from, one.to) == (other.from, other.to) && is_same_path(&one.path, &other.path);
            assert!(is_same, "{what}: {one:?} and {other:?}");
        }
    }
}

#[test]
fn moving_every_place_of_a_file_by_as_much_changes_nothing() {
    let mut placed = 0;
    for seed in SEEDS {
        let made = |by| open(&file(seed, Made { by, tools: ["A", "B"] }));
        let still = made((0, 0));
        check_drawing(&still);
        for by in [(1_000, -2_000), (-737, 41)] {
            let moved = made(by);
            assert_eq!(still.notes, moved.notes, "seed {seed} by {by:?}");
            assert_same(&still, &moved, &format!("seed {seed} by {by:?}"));
        }
        placed += u32::from(noted(&still, xpdl_class::UNITS_USED).0 > 0);
    }
    assert!(placed > 300, "{placed} of the files have places");
}

#[test]
fn what_the_programs_are_called_changes_nothing() {
    for seed in SEEDS {
        let made = |tools| open(&file(seed, Made { by: (0, 0), tools }));
        let (one, other) = (made(["A", "B"]), made(["zeta", "alpha"]));
        assert_same(&one, &other, &format!("seed {seed}"));
        assert_eq!(noted(&one, xpdl_class::TOOLS_LEFT_OUT).0, noted(&other, xpdl_class::TOOLS_LEFT_OUT).0);
    }
}

#[test]
fn every_connector_that_is_drawn_has_an_end_that_holds_it() {
    let mut free = 0;
    for seed in SEEDS {
        let drawing = open(&file(seed, Made { by: (0, 0), tools: ["A", "B"] }));
        for link in drawing.pages.iter().flat_map(|page| &page.links) {
            assert!((link.from, link.to) != (End::Free, End::Free), "seed {seed}: {link:?}");
            assert!(link.path.len() != 1, "seed {seed}: {link:?}");
            free += u32::from(link.from == End::Free || link.to == End::Free);
        }
        let told = noted(&drawing, class::REFERENCE_UNRESOLVED).0 + noted(&drawing, xpdl_class::END_BY_PATH).0;
        assert!(told > 0, "seed {seed}: no association of these files names its target");
    }
    assert!(free > 100, "{free} ends are at no shape");
}
