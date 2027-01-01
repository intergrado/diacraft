//! The path of a section read where its rows stand is the path that the resolver gives, over any two sheets, and it looks up no cell of a row.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Master, Owner, Page, Resolver, Row, Section, SectionKey, Shape, ShapeList, ShapeRef, SheetRef, Value};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::{MergedRows, Path, Point};
use crate::pages::open_paths::{is_left_open, number};

/// The types that a path knows, the usual one most often.
const KINDS: [&str; 17] = [
    "LineTo",
    "LineTo",
    "LineTo",
    "LineTo",
    "MoveTo",
    "MoveTo",
    "RelMoveTo",
    "RelLineTo",
    "ArcTo",
    "EllipticalArcTo",
    "RelQuadBezTo",
    "RelCubBezTo",
    "NURBSTo",
    "PolylineTo",
    "SplineKnot",
    "InfiniteLine",
    "Ellipse",
];

/// Numbers, of which some lie apart by about as much as two points of one place may, and at the end two texts that are no number.
const VALUES: [&str; 12] = ["0", "0", "1", "1", "2", "-1", "0.0000005", "1.0000009", "1.0000011", "0.000002", "Themed", "east"];
const NAMES: [&str; 6] = ["X", "Y", "A", "B", "C", "D"];

/// How a cell says its value.
#[derive(Clone, Copy, Debug)]
enum Says {
    Constant,
    Formula,
    FormulaAlone,
    Inherited,
    InheritedAlone,
}

/// A row: by how much its number is greater than the one before (0 for the same one), whether it is deleted, its type, and its cells.
#[derive(Clone, Debug)]
struct MadeRow {
    step: u32,
    del: bool,
    kind: Option<&'static str>,
    cells: Vec<(&'static str, Says, &'static str)>,
}

/// A `Geometry` section.
#[derive(Clone, Debug)]
struct MadeSection {
    del: bool,
    rows: Vec<MadeRow>,
    /// Two rows that change places, and one that loses its number.
    swapped: Option<(usize, usize)>,
    unnumbered: Option<usize>,
}

/// A shape and the shape of its master, each with a path or none, and the cells `Width`, `Height` and `FillPattern` of the shape.
#[derive(Clone, Debug)]
struct Made {
    own: Option<MadeSection>,
    master: Option<MadeSection>,
    cells: [Option<&'static str>; 3],
}

/// What a path holds: of each part its start, its end, the points it goes through and whether it is bent, and whether the path is round.
type Told = (Vec<(Point, Point, Vec<Point>, bool)>, bool);

impl Says {
    fn cell(self, value: &str) -> Cell {
        let value = Value::from_text(value);
        match self {
            Says::Constant => Cell::constant(value),
            Says::Formula => Cell::with_formula("Width*0.5", Some(value)),
            Says::FormulaAlone => Cell::with_formula("Width*0.5", None),
            Says::Inherited => Cell::inherited(Some(value)),
            Says::InheritedAlone => Cell::inherited(None),
        }
    }
}

impl MadeSection {
    fn section(&self) -> Arc<Section> {
        let mut section = Section { del: self.del, ..Section::new("Geometry", Some(0)) };
        let mut ix = 0;
        let mut rows: Vec<Row> = Vec::new();
        for made in &self.rows {
            ix += made.step;
            let mut row = Row { ix: Some(ix), del: made.del, row_type: made.kind.map(Arc::from), ..Row::default() };
            for (name, says, value) in &made.cells {
                row.cells.insert(CellName::new(name), says.cell(value));
            }
            rows.push(row);
        }
        if let Some((a, b)) = self.swapped {
            let count = rows.len().max(1);
            if !rows.is_empty() {
                rows.swap(a % count, b % count);
            }
        }
        if let Some(row) = self.unnumbered.and_then(|at| rows.get_mut(at)) {
            row.ix = None;
            row.name = Some(Arc::from("one"));
        }
        section.rows.extend(rows.into_iter().map(Arc::new));
        Arc::new(section)
    }
}

impl Made {
    fn drawing(&self) -> Document {
        let mut shape = Shape { master: Some(1), ..Shape::new(1) };
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, value) in ["Width", "Height", "FillPattern"].into_iter().zip(self.cells) {
            if let Some(value) = value {
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
            }
        }
        drawing(with(shape, self.own.as_ref()), with(Shape::new(5), self.master.as_ref()))
    }
}

fn with(mut shape: Shape, made: Option<&MadeSection>) -> Shape {
    if let Some(made) = made {
        Arc::make_mut(&mut shape.sheet).sections.push(made.section());
    }
    shape
}

fn drawing(shape: Shape, of_master: Shape) -> Document {
    let mut doc = Document::empty();
    doc.masters.push(Arc::new(Master { id: 1, shapes: ShapeList::from_vec(vec![Arc::new(of_master)]), ..Master::default() }));
    let mut page = Page::new(1, "P");
    page.shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    doc.pages.push(Arc::new(page));
    doc
}

/// The shape on the page and the shape of the master.
fn places() -> [SheetRef; 2] {
    [Owner::Page(1), Owner::Master(1)].map(|owner| SheetRef::Shape(ShapeRef { owner, path: vec![0] }))
}

fn key() -> SectionKey {
    SectionKey::new("Geometry", Some(0))
}

fn told(path: Path) -> Told {
    (path.parts.into_iter().map(|part| (part.start, part.end, part.through, part.bent)).collect(), path.round)
}

/// The path of the shape at `at` as the resolver gives it, cell by cell.
fn resolved(resolver: &Resolver<'_>, at: &SheetRef) -> Option<Path> {
    let size = (number(resolver, at, "Width")?, number(resolver, at, "Height")?);
    Path::resolved(resolver, at, &key(), size)
}

/// A row of a path: its number, its type and its cells `X` and `Y`.
fn row_at(ix: u32, kind: &str, x: Option<Cell>, y: Option<Cell>) -> Arc<Row> {
    let mut row = Row { ix: Some(ix), row_type: Some(Arc::from(kind)), ..Row::default() };
    if let Some(x) = x {
        row.cells.insert(CellName::new("X"), x);
    }
    if let Some(y) = y {
        row.cells.insert(CellName::new("Y"), y);
    }
    Arc::new(row)
}

/// A `Geometry` section of `rows`.
fn section_of(rows: Vec<Arc<Row>>) -> Arc<Section> {
    let mut section = Section::new("Geometry", Some(0));
    section.rows.extend(rows);
    Arc::new(section)
}

/// A drawing whose shape has `own`, and whose master's shape has `master` when it is given.
fn path_drawing(own: Arc<Section>, master: Option<Arc<Section>>) -> Document {
    let mut shape = Shape { master: Some(1), ..Shape::new(1) };
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new("Width"), Cell::constant(Value::from_text("3")));
    sheet.cells.insert(CellName::new("Height"), Cell::constant(Value::from_text("2")));
    sheet.sections.push(own);
    let mut of_master = Shape::new(5);
    if let Some(master) = master {
        Arc::make_mut(&mut of_master.sheet).sections.push(master);
    }
    drawing(shape, of_master)
}

/// A cell in one of the five ways that the exhaustive comparison tries: absent, a value, a formula with a value, a formula with no value, and an inherited formula with no value.
fn cell_of(which: usize) -> Option<Cell> {
    match which {
        0 => None,
        1 => Some(Cell::constant(Value::from_text("1"))),
        2 => Some(Cell::with_formula("Width", Some(Value::from_text("1")))),
        3 => Some(Cell::with_formula("Height", None)),
        _ => Some(Cell::inherited(None)),
    }
}

fn made_row() -> impl Strategy<Value = MadeRow> {
    let says = prop_oneof![
        12 => Just(Says::Constant),
        4 => Just(Says::Formula),
        1 => Just(Says::FormulaAlone),
        3 => Just(Says::Inherited),
        3 => Just(Says::InheritedAlone),
    ];
    let value = prop_oneof![30 => prop::sample::select(&VALUES[..10]), 1 => prop::sample::select(&VALUES[10..])];
    let cells = prop::collection::vec((prop::sample::select(&NAMES[..]), says, value), 0..=6);
    let kind = prop_oneof![40 => prop::sample::select(&KINDS[..]).prop_map(Some), 3 => Just(None), 1 => Just(Some("Bend"))];
    (prop_oneof![60 => 1..=2_u32, 1 => Just(0)], prop::bool::weighted(0.08), kind, cells).prop_map(|(step, del, kind, cells)| MadeRow {
        step,
        del,
        kind,
        cells,
    })
}

fn made_section() -> impl Strategy<Value = MadeSection> {
    let swapped = prop::option::weighted(0.05, (0..8_usize, 0..8_usize));
    let unnumbered = prop::option::weighted(0.03, 0..8_usize);
    (prop::bool::weighted(0.04), prop::collection::vec(made_row(), 0..8), swapped, unnumbered)
        .prop_map(|(del, rows, swapped, unnumbered)| MadeSection { del, rows, swapped, unnumbered })
}

fn made() -> impl Strategy<Value = Made> {
    let size = || prop::option::weighted(0.9, prop_oneof![20 => Just("2"), 1 => Just("0"), 1 => Just("east")]);
    let pattern = prop::option::weighted(0.8, prop_oneof![2 => Just("0"), 2 => Just("1"), 1 => Just("east")]);
    (prop::option::weighted(0.8, made_section()), prop::option::weighted(0.6, made_section()), size(), size(), pattern)
        .prop_map(|(own, master, wide, high, pattern)| Made { own, master, cells: [wide, high, pattern] })
}

/// A shape of `count` points that go to and fro, with the rows of its own and of its master.
fn long(count: u32) -> Document {
    let point = |step: u32, says: Says| MadeRow {
        step: 1,
        del: false,
        kind: Some(if step == 0 { "MoveTo" } else { "LineTo" }),
        cells: vec![("X", says, if step.is_multiple_of(2) { "0" } else { "1" }), ("Y", says, if step.is_multiple_of(3) { "2" } else { "1" })],
    };
    let section = |says: Says| MadeSection { del: false, rows: (0..count).map(|step| point(step, says)).collect(), swapped: None, unnumbered: None };
    let pattern = [Some("2"), Some("2"), Some("0")];
    Made { own: Some(section(Says::InheritedAlone)), master: Some(section(Says::Constant)), cells: pattern }.drawing()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1024, failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]

    #[test]
    fn a_path_read_where_its_rows_stand_is_the_path_of_the_resolver(made in made()) {
        let doc = made.drawing();
        let resolver = Resolver::new(&doc);
        for at in places() {
            prop_assert_eq!(Path::of(&resolver, &at, &key()).map(told), resolved(&resolver, &at).map(told), "{:?}", at);
        }
    }
}

#[test]
fn a_long_path_costs_no_look_at_a_cell_for_each_of_its_rows() {
    let looks = |count: u32| {
        let doc = long(count);
        let resolver = Resolver::new(&doc);
        let mut open = false;
        let looks = diacraft_doc::test_support::work::cells_looked_up(|| open = is_left_open(&resolver, &places()[0], &key()));
        assert!(open, "a path of {count} points with no fill, whose end is not its beginning");
        looks.len()
    };
    assert_eq!(looks(4), looks(400));
}

#[test]
fn only_rows_in_the_order_of_their_numbers_are_read_where_they_stand() {
    let steps = |steps: &[u32]| {
        let row = |step: u32| MadeRow { step, del: false, kind: Some("LineTo"), cells: Vec::new() };
        MadeSection { del: false, rows: steps.iter().map(|step| row(*step)).collect(), swapped: None, unnumbered: None }
    };
    let is_read = |made: &MadeSection| MergedRows::of(&[&made.section()]).is_some();
    assert!(is_read(&steps(&[1, 1, 3])));
    assert!(!is_read(&steps(&[1, 0, 1])), "two rows of one number");
    assert!(!is_read(&MadeSection { swapped: Some((0, 1)), ..steps(&[1, 1, 1]) }), "a row that stands before a lower one");
    assert!(!is_read(&MadeSection { unnumbered: Some(1), ..steps(&[1, 1, 1]) }), "a row with a name and no number");
    let (rising, falling) = (steps(&[1, 1]).section(), MadeSection { swapped: Some((0, 1)), ..steps(&[1, 1]) }.section());
    assert!(MergedRows::of(&[&rising, &falling]).is_none(), "the rows of the master");
}

#[test]
fn a_point_whose_formula_has_no_value_gives_no_path() {
    let constant = |text: &str| Some(Cell::constant(Value::from_text(text)));
    let height = || Some(Cell::with_formula("Height", None));
    let own = vec![
        row_at(1, "MoveTo", constant("0"), constant("0")),
        row_at(2, "LineTo", constant("1"), height()),
        row_at(3, "LineTo", constant("2"), constant("0")),
    ];
    let without_height = vec![
        row_at(1, "MoveTo", constant("0"), constant("0")),
        row_at(2, "LineTo", constant("1"), None),
        row_at(3, "LineTo", constant("2"), constant("0")),
    ];
    let master = vec![row_at(2, "LineTo", None, height())];
    for (what, own, master) in
        [("in the shape's row", section_of(own), None), ("in the master's row", section_of(without_height), Some(section_of(master)))]
    {
        let doc = path_drawing(own, master);
        let resolver = Resolver::new(&doc);
        let at = places()[0].clone();
        assert_eq!(Path::of(&resolver, &at, &key()).map(told), None, "{what}: by the rows where they stand");
        assert_eq!(resolved(&resolver, &at).map(told), None, "{what}: by the resolver");
    }
}

#[test]
fn the_two_ways_of_reading_a_path_agree_for_every_way_a_cell_says_its_value() {
    let at = places()[0].clone();
    for own_x in 0..5 {
        for own_y in 0..5 {
            let own = section_of(vec![row_at(1, "LineTo", cell_of(own_x), cell_of(own_y))]);
            let doc = path_drawing(own.clone(), None);
            let resolver = Resolver::new(&doc);
            assert_eq!(Path::of(&resolver, &at, &key()).map(told), resolved(&resolver, &at).map(told), "own row ({own_x}, {own_y}), no master's row");
            for master_x in 0..5 {
                for master_y in 0..5 {
                    let master = section_of(vec![row_at(1, "LineTo", cell_of(master_x), cell_of(master_y))]);
                    let doc = path_drawing(own.clone(), Some(master));
                    let resolver = Resolver::new(&doc);
                    assert_eq!(
                        Path::of(&resolver, &at, &key()).map(told),
                        resolved(&resolver, &at).map(told),
                        "own row ({own_x}, {own_y}), master's row ({master_x}, {master_y})"
                    );
                }
            }
        }
    }
}
