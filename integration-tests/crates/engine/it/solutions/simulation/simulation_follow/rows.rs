//! Whatever row of commands is run, every entry of the simulation names something that is in the drawing.

use diacraft_bpsim::Key;
use proptest::prelude::*;

use super::*;

/// One command of a row. A number picks a shape of the drawing, whichever there is then.
#[derive(Clone, Debug)]
enum Step {
    Duplicate(usize),
    Group(usize, usize),
    Ungroup(usize),
    Delete(usize),
    Move(usize),
    /// The shape gets values, as a person gives it some.
    Value(usize),
    Undo,
    Redo,
}

fn step() -> impl Strategy<Value = Step> {
    let shape = 0..1_000_usize;
    prop_oneof![
        3 => shape.clone().prop_map(Step::Duplicate),
        3 => (shape.clone(), shape.clone()).prop_map(|(a, b)| Step::Group(a, b)),
        2 => shape.clone().prop_map(Step::Ungroup),
        2 => shape.clone().prop_map(Step::Delete),
        2 => shape.clone().prop_map(Step::Move),
        3 => shape.prop_map(Step::Value),
        2 => Just(Step::Undo),
        1 => Just(Step::Redo),
    ]
}

/// The shapes of the drawing, those in groups too, each by its page and its number.
fn shapes(doc: &Document) -> Vec<(u32, u32)> {
    let of = |page: u32| doc.page(page).unwrap().shapes.walk().map(|(shape, _)| shape.id).collect::<Vec<_>>();
    doc.pages.iter().flat_map(|page| of(page.id).into_iter().map(|id| (page.id, id))).collect()
}

/// Runs `step`. A command that a drawing refuses is no step of it.
fn take(s: &mut Session, step: &Step) {
    let all = shapes(doc(s));
    let pick = |n: &usize| if all.is_empty() { (1, 0) } else { all[n % all.len()] };
    let on = |id: &str, n: &usize| (id.to_owned(), json!({"page": pick(n).0, "ids": [pick(n).1]}));
    let (id, params) = match step {
        Step::Duplicate(n) => on("shape.duplicate", n),
        Step::Group(a, b) => ("shape.group".to_owned(), json!({"page": pick(a).0, "ids": [pick(a).1, pick(b).1]})),
        Step::Ungroup(n) => on("shape.ungroup", n),
        Step::Delete(n) => on("shape.delete", n),
        Step::Move(n) => {
            let (page, shape) = pick(n);
            ("shape.transfer_page".to_owned(), json!({"page": page, "ids": [shape], "to": 3 - page}))
        }
        Step::Value(n) if !all.is_empty() => {
            let (page, shape) = pick(n);
            let held = text(doc(s));
            let inside = held.strip_prefix("<dc:simulation>").unwrap().strip_suffix("</dc:simulation>").unwrap();
            let end = "</bpsim:Scenario></bpsim:BPSimData>";
            // A scenario that has lost every entry is an element with nothing in it.
            let empty = scenario("");
            let entries = inside.strip_suffix(end).or_else(|| empty.strip_suffix(end)).unwrap();
            return simulate(s, &format!("{entries}{}{end}", values(page, shape)));
        }
        Step::Value(_) => return,
        Step::Undo => ("edit.undo".to_owned(), json!({})),
        Step::Redo => ("edit.redo".to_owned(), json!({})),
    };
    let _ = s.execute(&id, &params);
}

/// The names of the entries that name nothing in the drawing.
fn strays(doc: &Document) -> Vec<String> {
    let there = shapes(doc);
    let is_there = |name: &String| match Key::read(name) {
        Some(Key::Shape { page, id } | Key::Role { page, id, resource: 1 }) => there.contains(&(page, id)),
        _ => false,
    };
    named(doc).into_iter().filter(|name| !is_there(name)).collect()
}

/// Pages 1 and 2 with three rectangles and one, each of which has values.
fn start() -> Session {
    let mut s = blank_session();
    add_resources(&mut s);
    assert_eq!(number(&run(&mut s, "page.add", json!({}))["id"]), 2);
    for (page, x) in [(1, 2), (1, 5), (1, 8), (2, 4)] {
        run(&mut s, "shape.drop", json!({"master": "rectangle", "page": page, "x": x, "y": 4}));
    }
    let entries: String = shapes(doc(&s)).into_iter().map(|(page, id)| values(page, id)).collect();
    simulate(&mut s, &scenario(&entries));
    s
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 64, ..ProptestConfig::default() })]

    #[test]
    fn no_row_of_commands_leaves_an_entry_that_names_nothing(steps in proptest::collection::vec(step(), 1..16)) {
        let mut s = start();
        let first = s.history().unwrap().undo_len();
        for step in &steps {
            // The steps that made the drawing stay, so that it always has its simulation.
            if matches!(step, Step::Undo) && s.history().unwrap().undo_len() <= first {
                continue;
            }
            take(&mut s, step);
            let left = strays(doc(&s));
            prop_assert!(left.is_empty(), "{:?} of {:?} leaves {:?}", step, steps, left);
        }
    }
}
