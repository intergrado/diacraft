//! Random drawing with moves of many shapes at once and many lines glued to lines: after every command each connector DiaCraft routes runs from its begin to its end in legs along the axes.
//! A few short sequences run with the suite; sixty long ones are run by name.

use diacraft_doc::{CellAddr, RowKey, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::connector_path;
use serde_json::{Value, json};

use crate::blank_session;

const MASTERS: [&str; 6] = ["rectangle", "square", "ellipse", "triangle", "diamond", "hexagon"];

/// A fixed-seed xorshift, so a failure repeats.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }

    #[expect(clippy::cast_precision_loss, reason = "a whole number below a few thousand is exact in f64")]
    fn coord(&mut self, from: f64, to: f64) -> f64 {
        from + (to - from) * (self.below(1_000) as f64) / 1_000.0
    }

    fn pick(&mut self, ids: &[u32]) -> u32 {
        if ids.is_empty() { 1 } else { ids[self.below(ids.len())] }
    }

    /// `n` of `ids`, each once.
    fn some(&mut self, ids: &[u32], n: usize) -> Vec<u32> {
        let mut left = ids.to_vec();
        let mut out = Vec::new();
        while out.len() < n && !left.is_empty() {
            out.push(left.swap_remove(self.below(left.len())));
        }
        if out.is_empty() { vec![1] } else { out }
    }
}

/// Where an end of a new connector goes: a free place now and then, else a shape or, often, a line, whole or at a point.
fn target(r: &mut Rng, live: &[u32], lines: &[u32]) -> Value {
    let k = r.below(100);
    if k < 12 {
        return json!({"x": r.coord(0.0, 10.0), "y": r.coord(0.0, 10.0)});
    }
    let id = if !lines.is_empty() && k < 50 { r.pick(lines) } else { r.pick(live) };
    if r.below(5) < 3 { json!({"id": id}) } else { json!({"id": id, "point": r.below(5)}) }
}

fn command(r: &mut Rng, live: &[u32], lines: &[u32]) -> (&'static str, Value) {
    let k = r.below(20);
    if k <= 2 || live.len() < 3 {
        let master = MASTERS[r.below(MASTERS.len())];
        return ("shape.drop", json!({"master": master, "page": 1, "x": r.coord(0.0, 10.0), "y": r.coord(0.0, 8.0)}));
    }
    match k {
        3..=7 => {
            let from = target(r, live, lines);
            ("connector.add", json!({"from": from, "to": target(r, live, lines)}))
        }
        8 => {
            let id = if lines.is_empty() { r.pick(live) } else { r.pick(lines) };
            let end = if r.below(2) == 0 { "begin" } else { "end" };
            ("connector.reconnect", json!({"id": id, "end": end, "target": target(r, live, lines)}))
        }
        9..=13 => {
            let ids = if r.below(10) < 3 {
                live.to_vec()
            } else {
                let n = 1 + r.below(6);
                r.some(live, n)
            };
            ("shape.move", json!({"ids": ids, "dx": r.coord(-3.0, 3.0), "dy": r.coord(-3.0, 3.0)}))
        }
        14 => {
            let n = 2 + r.below(3);
            let how = ["left", "center", "right", "top", "middle", "bottom"][r.below(6)];
            ("shape.align", json!({"ids": r.some(live, n), "how": how}))
        }
        15 => {
            let n = 1 + r.below(3);
            let by = [90.0, 180.0, 30.0, -45.0][r.below(4)];
            ("shape.rotate", json!({"ids": r.some(live, n), "by": by}))
        }
        16 => {
            let n = 1 + r.below(4);
            ("shape.duplicate", json!({"ids": r.some(live, n), "dx": r.coord(-3.0, 3.0), "dy": r.coord(-3.0, 3.0)}))
        }
        17 => ("shape.delete", json!({"ids": [r.pick(live)]})),
        18 => ("edit.undo", json!({})),
        _ => (
            "shape.resize",
            json!({"id": r.pick(live), "x": r.coord(0.0, 10.0), "y": r.coord(0.0, 8.0), "width": r.coord(0.3, 2.0), "height": r.coord(0.3, 2.0)}),
        ),
    }
}

/// The `ID`s of the top-level shapes of page 1, and of those among them that are lines.
fn shapes(s: &Session) -> (Vec<u32>, Vec<u32>) {
    let doc = s.document().unwrap();
    let page = doc.page(1).unwrap();
    let live: Vec<u32> = page.shapes.iter().map(|shape| shape.id).collect();
    let lines = page.shapes.iter().filter(|shape| shape.sheet.cell("BeginX").is_some()).map(|shape| shape.id).collect();
    (live, lines)
}

/// The connectors DiaCraft routes that do not run from their begin to their end in legs along the axes, as words.
fn broken(s: &Session) -> Vec<String> {
    let doc = s.document().unwrap();
    let marker = CellAddr::in_row("User", None, RowKey::name("DiaCraftRoute"), "Value");
    let res = diacraft_doc::Resolver::new(doc);
    let near = |a: f64, b: f64| (a - b).abs() < 1.0e-4;
    let mut out = Vec::new();
    for shape in &doc.page(1).unwrap().shapes {
        let Some(at) = doc.find_shape(diacraft_doc::Owner::Page(1), shape.id) else { continue };
        let sheet = SheetRef::Shape(at);
        if res.resolve(&sheet, &marker).is_none_or(|found| found.value.cell.is_none()) {
            continue;
        }
        let number = |name: &str| res.resolve(&sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0);
        let Some(path) = connector_path(doc, 1, shape.id) else { continue };
        let (Some(first), Some(last)) = (path.points.first(), path.points.last()) else { continue };
        let reaches =
            near(first.0, number("BeginX")) && near(first.1, number("BeginY")) && near(last.0, number("EndX")) && near(last.1, number("EndY"));
        if !reaches || path.points.windows(2).any(|w| !(near(w[0].0, w[1].0) || near(w[0].1, w[1].1))) {
            out.push(format!("connector {} {:?}", shape.id, path.points));
        }
    }
    out
}

/// `steps` random commands of the sequence `seed`, every connector looked at after each.
fn run_sequence(seed: u64, steps: usize) {
    let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ seed.wrapping_mul(0x2545_F491_4F6C_DD1D));
    let mut s = blank_session();
    // The page grows round what is moved off it, which moves every shape again.
    crate::run(&mut s, "page.auto_size", json!({"on": true}));
    let mut moves = 0;
    for step in 0..steps {
        let (live, lines) = shapes(&s);
        let (id, params) = command(&mut r, &live, &lines);
        // A command that names what it may not is refused and changes nothing.
        if s.execute(id, &params).is_ok() && id == "shape.move" {
            moves += 1;
        }
        let found = broken(&s);
        assert!(found.is_empty(), "seed {seed} step {step}: after {id} {params}: {found:?}");
    }
    assert!(moves > steps / 10, "seed {seed}: only {moves} moves ran, so the sequence proved little");
}

#[test]
fn a_few_sequences_with_moves_of_many_shapes_keep_every_line_on_its_ends() {
    for seed in 1..=4 {
        run_sequence(seed, 120);
    }
}

#[test]
#[ignore = "sixty sequences of 250 steps are too slow for the suite: run them by name (planned for 0.3.1)"]
fn sixty_long_sequences_with_moves_of_many_shapes_keep_every_line_on_its_ends() {
    for seed in 1..=60 {
        run_sequence(seed, 250);
    }
}
