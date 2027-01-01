//! Made-up masters: each shape states any part of what a save looks at, and a master is written as a stencil would hold it.

use diacraft_doc::Document;
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, cell, cell_f, shape_with};
use proptest::prelude::*;

use super::picture::{KINDS, Picture};
use super::read_back;
use super::words::{Words, words};

/// The numbers that a cell of the made-up masters can have.
const NUMBERS: [f64; 3] = [0.0, 0.5, 1.0];

/// The cells of a text block, with what a formula of each multiplies.
const BLOCK: [(&str, &str); 7] = [
    ("TxtWidth", "Width"),
    ("TxtHeight", "Height"),
    ("TxtPinX", "Width"),
    ("TxtPinY", "Height"),
    ("TxtLocPinX", "TxtWidth"),
    ("TxtLocPinY", "TxtHeight"),
    ("TxtAngle", "Width"),
];

/// The arrowheads of the two ends of a line, by the number of each.
const HEADS: [&str; 3] = ["0", "4", "13"];

const LAYER: [(&str, [&str; 2]); 7] = [
    ("Color", ["255", "2"]),
    ("Snap", ["0", "1"]),
    ("Glue", ["0", "1"]),
    ("Active", ["0", "1"]),
    ("Status", ["0", "1"]),
    ("Visible", ["0", "1"]),
    ("Print", ["0", "1"]),
];

/// How a shape states a cell: not at all, by one of [`NUMBERS`], or by a formula that gives it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Said {
    No,
    Number(usize),
    Formula(usize),
}

/// A row of a path: its number, how it goes on, and its points on a grid of half inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Row {
    pub(super) ix: u32,
    pub(super) way: Way,
    pub(super) to: (usize, usize),
    pub(super) by: (usize, usize),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Way {
    Move,
    Line,
    /// An arc, with a bow or straight.
    Arc(bool),
    Relative,
    Curve,
    Ellipse,
}

/// A `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Path {
    pub(super) no_fill: Option<bool>,
    pub(super) rows: Vec<Row>,
}

/// A shape of the master.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Node {
    pub(super) block: Vec<Said>,
    /// Whether the cells of the text block stand after the sections of the shape.
    pub(super) late: bool,
    pub(super) filled: Option<bool>,
    pub(super) heads: [Option<usize>; 2],
    pub(super) paths: Vec<Path>,
    pub(super) words: Words,
    pub(super) picture: Option<Picture>,
    /// The shape, the row of the first path and the row of letters that a formula of the shape names.
    pub(super) names: [Option<u32>; 3],
}

/// Whose shapes hold which.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Nest {
    /// Each shape stands by itself.
    Apart,
    /// The first holds the others.
    Group,
    /// Each holds the next.
    Deep,
}

/// A master: the number of its first shape, its shapes, and what the rows of its layers state of [`LAYER`].
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Made {
    pub(super) first: u32,
    pub(super) nest: Nest,
    pub(super) nodes: Vec<Node>,
    pub(super) layers: Vec<[Option<bool>; 7]>,
}

impl Said {
    /// The cell `name`, whose formula multiplies the cell `of`, which has the value `length`.
    pub(super) fn cell(self, name: &str, of: &str, length: f64) -> String {
        match self {
            Said::No => String::new(),
            Said::Number(at) => cell(name, &number(at)),
            Said::Formula(at) => cell_f(name, &(NUMBERS[at] * length).to_string(), &format!("{of}*{}", number(at))),
        }
    }

    /// The value of the cell where a shape that states none has `unsaid`.
    fn value(self, unsaid: f64) -> f64 {
        match self {
            Said::No => unsaid,
            Said::Number(at) | Said::Formula(at) => NUMBERS[at],
        }
    }
}

impl Node {
    /// The element of the shape `id` with `inside` in it.
    fn element(&self, id: u32, inside: &str) -> String {
        let place = |name: &str, value: &str| cell(name, value);
        let mut inner = [("PinX", "3"), ("PinY", "3"), ("Width", "1"), ("Height", "1"), ("LocPinX", "0.5"), ("LocPinY", "0.5")]
            .map(|(name, value)| place(name, value))
            .concat();
        inner += &cell("FillForegnd", "#00ff00");
        inner += &self.filled.map(|filled| cell("FillPattern", if filled { "1" } else { "0" })).unwrap_or_default();
        // (The two sizes of the block come first, and the shape is one inch by one.)
        let length = |of: &str| if of.starts_with("Txt") { self.block[usize::from(of == "TxtHeight")].value(1.0) } else { 1.0 };
        let block: String = BLOCK.iter().zip(&self.block).map(|((name, of), said)| said.cell(name, of, length(of))).collect();
        inner += if self.late { "" } else { &block };
        for (name, head) in ["BeginArrow", "EndArrow"].iter().zip(self.heads) {
            inner += &head.map(|head| cell(name, HEADS[head])).unwrap_or_default();
        }
        // (A group shows no picture.)
        let picture = self.picture.as_ref().filter(|_| inside.is_empty());
        inner += &picture.map(Picture::cells).unwrap_or_default();
        let named = ["Sheet.#!Width", "Geometry1.X#", "Char.Size[#]"].iter().zip(self.names).zip(["Shape", "Point", "Size"]);
        let named: String = named
            .filter_map(|((formula, number), row)| {
                let formula = formula.replace('#', &number?.to_string());
                Some(format!("<Row N=\"{row}\">{}</Row>", cell_f("Value", "0.5", &formula)))
            })
            .collect();
        if !named.is_empty() {
            inner += &format!("<Section N=\"User\">{named}</Section>");
        }
        inner += &self.paths.iter().enumerate().map(path).collect::<String>();
        inner += &self.words.rows();
        inner += if self.late { &block } else { "" };
        inner += &self.words.text();
        inner += &picture.map(Picture::element).unwrap_or_default();
        let kind = if !inside.is_empty() {
            inner += &format!("<Shapes>{inside}</Shapes>");
            "Group"
        } else if picture.is_some() {
            "Foreign"
        } else {
            "Shape"
        };
        shape_with(id, &format!(" Type=\"{kind}\""), &inner)
    }
}

impl Made {
    fn shapes(&self) -> String {
        let mut numbered: Vec<(u32, &Node)> = (self.first..).zip(&self.nodes).collect();
        match self.nest {
            Nest::Apart => numbered.iter().map(|(id, node)| node.element(*id, "")).collect(),
            Nest::Group => {
                let members: String = numbered.iter().skip(1).map(|(id, node)| node.element(*id, "")).collect();
                self.nodes[0].element(self.first, &members)
            }
            Nest::Deep => {
                numbered.reverse();
                numbered.iter().fold(String::new(), |inside, (id, node)| node.element(*id, &inside))
            }
        }
    }

    fn sheet(&self) -> String {
        let rows = self.layers.iter().enumerate().map(|(ix, says)| {
            let cells: String =
                LAYER.iter().zip(says).filter_map(|((name, values), said)| said.map(|said| cell(name, values[usize::from(said)]))).collect();
            format!("<Row IX=\"{ix}\">{}{cells}</Row>", cell("Name", &format!("Layer {ix}")))
        });
        let rows: String = rows.collect();
        let size = cell("PageWidth", "8.5") + &cell("PageHeight", "11");
        if rows.is_empty() { size } else { format!("{size}<Section N=\"Layer\">{rows}</Section>") }
    }

    /// A drawing with the one master, and its shapes once more on the page: what a person sees of the master.
    pub(super) fn stencil(&self) -> Document {
        let shapes = self.shapes();
        let mut master = MasterSpec::new(1, "Any").shapes(&shapes);
        master.sheet = Some(self.sheet());
        let mut page = PageSpec::new(1, "Page-1").shapes(&shapes).sheet(&self.sheet());
        let mut parts = Pkg::new();
        for (at, kind) in
            KINDS.iter().enumerate().filter(|(at, _)| self.nodes.iter().any(|node| node.picture.as_ref().is_some_and(|shown| shown.kind == *at)))
        {
            let (id, name) = (format!("rId{}", at + 1), format!("image{}.{}", at + 1, kind.extension));
            master = master.rel(&id, &format!("{OD}image"), &format!("../media/{name}"));
            page = page.rel(&id, &format!("{OD}image"), &format!("../media/{name}"));
            parts = parts.part(&format!("{DIR}/media/{name}"), kind.content_type, (kind.bytes)());
        }
        read_back(&VsdxBuilder::new().master(master).page(page).with(parts).build())
    }
}

fn number(at: usize) -> String {
    NUMBERS[at].to_string()
}

fn row(row: &Row) -> String {
    let ((x, y), (a, b)) = (row.to, row.by);
    let point = format!("{}{}", cell("X", &number(x)), cell("Y", &number(y)));
    let (kind, cells) = match row.way {
        Way::Move => ("MoveTo", point),
        Way::Line => ("LineTo", format!("{}{}", cell_f("X", &number(x), &format!("Width*{}", number(x))), cell("Y", &number(y)))),
        Way::Arc(bowed) => ("ArcTo", point + &cell("A", if bowed { "0.2" } else { "0" })),
        Way::Relative => ("RelLineTo", point),
        Way::Curve => ("RelCubBezTo", point + &cell("A", &number(a)) + &cell("B", &number(b)) + &cell("C", &number(b)) + &cell("D", &number(a))),
        Way::Ellipse => ("Ellipse", point + &cell("A", "1") + &cell("B", "0.5") + &cell("C", "0.5") + &cell("D", "1")),
    };
    format!("<Row T=\"{kind}\" IX=\"{}\">{cells}</Row>", row.ix)
}

fn path((ix, path): (usize, &Path)) -> String {
    let no_fill = path.no_fill.map(|no_fill| cell("NoFill", if no_fill { "1" } else { "0" })).unwrap_or_default();
    format!("<Section N=\"Geometry\" IX=\"{ix}\">{no_fill}{}</Section>", path.rows.iter().map(row).collect::<String>())
}

pub(super) fn said() -> impl Strategy<Value = Said> {
    prop_oneof![5 => Just(Said::No), 1 => (0..NUMBERS.len()).prop_map(Said::Number), 1 => (0..NUMBERS.len()).prop_map(Said::Formula)]
}

fn rows() -> impl Strategy<Value = Vec<Row>> {
    let point = || (0..NUMBERS.len(), 0..NUMBERS.len());
    let way = prop_oneof![
        6 => Just(Way::Line),
        1 => any::<bool>().prop_map(Way::Arc),
        1 => Just(Way::Relative),
        1 => Just(Way::Curve),
        1 => Just(Way::Ellipse),
        1 => Just(Way::Move),
    ];
    let numbers = prop_oneof![
        2 => (1..6usize).prop_map(|len| (1..=u32::try_from(len).unwrap()).collect::<Vec<_>>()).boxed(),
        2 => prop::sample::subsequence((0..9u32).collect::<Vec<_>>(), 1..6).boxed(),
        1 => prop::sample::subsequence((0..9u32).collect::<Vec<_>>(), 1..6).prop_shuffle().boxed(),
    ];
    let unnumbered = (way, point(), point()).prop_map(|(way, to, by)| Row { ix: 0, way, to, by });
    (numbers, prop::collection::vec(unnumbered, 5)).prop_map(|(numbers, rows)| {
        let first = numbers.iter().copied().min();
        let numbered = |(ix, row): (u32, Row)| Row { ix, way: if Some(ix) == first { Way::Move } else { row.way }, ..row };
        numbers.into_iter().zip(rows).map(numbered).collect()
    })
}

pub(super) fn node() -> impl Strategy<Value = Node> {
    let path = (prop::option::weighted(0.3, any::<bool>()), rows()).prop_map(|(no_fill, rows)| Path { no_fill, rows });
    (
        (
            prop_oneof![2 => Just(vec![Said::No; BLOCK.len()]).boxed(), 1 => prop::collection::vec(said(), BLOCK.len()).boxed()],
            prop::bool::weighted(0.2),
        ),
        prop::option::of(any::<bool>()),
        [prop::option::weighted(0.2, 0..HEADS.len()), prop::option::weighted(0.2, 0..HEADS.len())],
        prop::collection::vec(path, 0..=2),
        words(),
        prop::option::weighted(0.25, super::picture::picture()),
        [prop::option::weighted(0.15, 0..8u32), prop::option::weighted(0.15, 0..8u32), prop::option::weighted(0.1, 1..5u32)],
    )
        .prop_map(|((block, late), filled, heads, paths, words, picture, names)| Node {
            block,
            late,
            filled,
            heads,
            paths,
            words,
            picture,
            names,
        })
}

pub(super) fn layers() -> impl Strategy<Value = Vec<[Option<bool>; 7]>> {
    let row = prop::array::uniform7(prop::option::of(any::<bool>()));
    prop_oneof![3 => Just(Vec::new()).boxed(), 1 => prop::collection::vec(row, 1..=2).boxed()]
}

pub(super) fn made() -> impl Strategy<Value = Made> {
    let first = prop_oneof![Just(1u32), Just(2), Just(4), Just(7)];
    let nest = prop_oneof![Just(Nest::Apart), Just(Nest::Group), Just(Nest::Deep)];
    let nodes = prop_oneof![2 => prop::collection::vec(node(), 1).boxed(), 1 => prop::collection::vec(node(), 2..=3).boxed()];
    (first, nest, nodes, layers()).prop_map(|(first, nest, nodes, layers)| Made { first, nest, nodes, layers })
}
