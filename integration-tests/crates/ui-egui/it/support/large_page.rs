//! A page of thousands of shapes, made by the engine's own commands in a few steps: BPMN Tasks joined by flows, or plain rectangles.
//!
//! The first row is made shape by shape, and Duplicate doubles the rows until the page is full. The shapes stand in rows from the top of the page down, each row from left to right,
//! and the page holds them in that order: the last shape is the last one made, in the lower right corner.

use std::sync::Arc;

use diacraft_engine::Session;
use diacraft_engine::doc::{Cell, CellAddr, Shape};
use diacraft_ui_egui::edit::scene::{Kind, Scene};
use serde_json::{Value, json};

/// How many shapes a row holds.
pub const COLUMNS: usize = 50;

/// How far one shape is from the next across the page and down it, in inches: a Task is 1 by 0.75 and has room for its flow.
const STEP: (f64, f64) = (1.5, 1.25);

/// The most rows one Duplicate copies: 50 Tasks, their flows and all their members are some 650 shapes a row, and one paste makes at most 50,000.
const ROWS_AT_ONCE: usize = 40;

/// How many shapes a row of a plain page holds.
pub const PLAIN_COLUMNS: usize = 200;

/// A page of `len()` shapes in rows of [`COLUMNS`].
pub struct LargePage {
    pub session: Session,
    pub page: u32,
    /// The shapes, in the page's order; the flows between Tasks are not among them.
    pub shapes: Vec<u32>,
    /// The member of the first Task that holds its name, by its place among the Task's members, and how far the middle of the name is from the Task's pin. `None` on a page of rectangles.
    name: Option<(usize, (f64, f64))>,
}

impl LargePage {
    /// `n` BPMN Tasks, each with a name, and a flow from each to the next of its row. `n` is a multiple of [`COLUMNS`].
    pub fn of_tasks(n: usize) -> LargePage {
        let mut made = LargePage::blank(n);
        let page = made.page;
        let row = made.first_row(|(x, y)| json!({"command": "shape.drop", "params": {"master": "bpmn.task", "page": page, "x": x, "y": y}}));
        let holder = made.name_holder(row[0]);
        let named = |id: u32| json!({"command": "shape.set_text", "params": {"id": id, "page": page, "text": "Check the order"}});
        let names = row.iter().map(|task| named(made.child_ids(*task)[holder])).collect();
        made.batch(names);
        let flow = |pair: &[u32]| json!({"command": "connector.add", "params": {"from": {"id": pair[0]}, "to": {"id": pair[1]}, "page": page}});
        let flows = made.batch(row.windows(2).map(flow).collect());
        let first = made.child_ids(row[0])[holder];
        let block = run(&mut made.session, "text.block", &json!({"id": first, "page": page}));
        let half_way = |axis: usize| (block["corners"][0][axis].as_f64().unwrap() + block["corners"][2][axis].as_f64().unwrap()) / 2.0;
        let (x, y) = made.middle(0);
        made.name = Some((holder, (half_way(0) - x, half_way(1) - y)));
        made.repeat(&row, &flows)
    }

    /// `n` plain rectangles, 1 by 0.75. `n` is a multiple of [`COLUMNS`].
    pub fn of_rectangles(n: usize) -> LargePage {
        let mut made = LargePage::blank(n);
        let page = made.page;
        let row = made.first_row(|(x, y)| {
            let corners = [[x - 0.5, y - 0.375], [x + 0.5, y + 0.375]];
            json!({"command": "shape.draw", "params": {"tool": "rectangle", "points": corners, "page": page}})
        });
        made.repeat(&row, &[])
    }

    pub fn len(&self) -> usize {
        self.shapes.len()
    }

    /// The middle of shape `at` of the page, in inches: its row counted from the top, its column from the left.
    pub fn middle(&self, at: usize) -> (f64, f64) {
        (STEP.0 * ((at % COLUMNS) as f64 + 1.0), STEP.1 * (self.len() / COLUMNS - at / COLUMNS) as f64)
    }

    /// Whether the shapes are Tasks, each with a name in one of its members.
    pub fn has_names(&self) -> bool {
        self.name.is_some()
    }

    /// The middle of the name of Task `at`, in inches.
    pub fn name_at(&self, at: usize) -> (f64, f64) {
        let (x, y) = self.middle(at);
        let (dx, dy) = self.name.expect("a page of Tasks").1;
        (x + dx, y + dy)
    }

    /// The member of Task `at` that holds its name.
    pub fn name_of(&self, at: usize) -> u32 {
        self.child_ids(self.shapes[at])[self.name.expect("a page of Tasks").0]
    }

    /// A page with no shape, large enough for `n`.
    fn blank(n: usize) -> LargePage {
        assert!(n >= COLUMNS && n.is_multiple_of(COLUMNS), "{n} shapes do not fill their rows");
        let mut session = diacraft_testkit::fixtures::landscape_session();
        let page = session.document().unwrap().pages.get(0).unwrap().id;
        let size = (STEP.0 * (COLUMNS as f64 + 1.0), STEP.1 * ((n / COLUMNS) as f64 + 1.0));
        run(&mut session, "page.size", &json!({"page": page, "width": size.0, "height": size.1}));
        LargePage { session, page, shapes: vec![0; n], name: None }
    }

    /// Makes the first row by `step`, which gives the command that makes a shape round a point. → the `ID`s of its shapes.
    fn first_row(&mut self, step: impl Fn((f64, f64)) -> Value) -> Vec<u32> {
        let steps = (0..COLUMNS).map(|at| step(self.middle(at))).collect();
        self.batch(steps)
    }

    /// The place among the members of `task` of the one its name is typed in: the last that is a plain shape and shows.
    fn name_holder(&self, task: u32) -> usize {
        let scene = Scene::build(self.session.document().unwrap(), self.page, self.session.revision()).unwrap();
        let holder = scene.children_of(task).filter(|m| m.kind == Kind::Shape && !m.hidden).map(|m| m.id).next_back().unwrap();
        self.child_ids(task).into_iter().position(|id| id == holder).unwrap()
    }

    /// Repeats the first row, its shapes and the flows between them, down the page until it is full.
    fn repeat(mut self, row: &[u32], flows: &[u32]) -> LargePage {
        let (n, rows, in_a_row) = (self.len(), self.len() / COLUMNS, row.len() + flows.len());
        let mut made = 1;
        while made < rows {
            let more = made.min(rows - made).min(ROWS_AT_ONCE);
            let ids: Vec<u32> = self.top_ids().into_iter().take(more * in_a_row).collect();
            run(&mut self.session, "shape.duplicate", &json!({"ids": ids, "page": self.page, "dx": 0, "dy": -STEP.1 * made as f64}));
            made += more;
        }
        let doc = self.session.document().unwrap();
        // A Task holds members and a flow holds none.
        let shapes = doc.page(self.page).unwrap().shapes.iter().filter(|shape| flows.is_empty() || !shape.children.is_empty());
        self.shapes = shapes.map(|shape| shape.id).collect();
        assert_eq!(self.len(), n, "the page holds what was asked");
        self
    }

    /// Runs `steps` as one step of undo. → the `ID`s of the shapes they made.
    fn batch(&mut self, steps: Vec<Value>) -> Vec<u32> {
        let before = self.top_ids();
        run(&mut self.session, "command.batch", &json!({"commands": steps, "label": "Row"}));
        self.top_ids().split_off(before.len())
    }

    fn top_ids(&self) -> Vec<u32> {
        self.session.document().unwrap().page(self.page).unwrap().shapes.iter().map(|shape| shape.id).collect()
    }

    /// The shapes directly inside the top-level shape `id`, in its order.
    fn child_ids(&self, id: u32) -> Vec<u32> {
        let doc = self.session.document().unwrap();
        doc.page(self.page).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap().children.iter().map(|child| child.id).collect()
    }
}

/// The middle of shape `at` of a plain page of `n` shapes, in inches: its row counted from the top, its column from the left.
pub fn plain_middle(at: usize, n: usize) -> (f64, f64) {
    let rows = n.div_ceil(PLAIN_COLUMNS);
    (STEP.0 * ((at % PLAIN_COLUMNS) as f64 + 1.0), STEP.1 * (rows - at / PLAIN_COLUMNS) as f64)
}

/// A page of exactly `n` plain rectangles, 1 by 0.75, in rows of [`PLAIN_COLUMNS`]: copies of one drawn rectangle, written into the document, so that a page of tens of thousands is made at once.
/// → the session, and the `ID`s of the shapes in the page's order.
pub fn plain_page(n: usize) -> (Session, Vec<u32>) {
    let mut session = diacraft_testkit::fixtures::landscape_session();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let rows = n.div_ceil(PLAIN_COLUMNS);
    let size = (STEP.0 * (PLAIN_COLUMNS as f64 + 1.0), STEP.1 * (rows as f64 + 1.0));
    run(&mut session, "page.size", &json!({"page": page, "width": size.0, "height": size.1}));
    run(&mut session, "shape.draw", &json!({"tool": "rectangle", "points": [[0.5, 0.625], [1.5, 1.375]], "page": page}));
    let template: Shape = (**session.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap()).clone();
    let shapes: Vec<Arc<Shape>> = (0..n)
        .map(|at| {
            let mut shape = template.clone();
            shape.id = u32::try_from(at).unwrap() + 1;
            let (x, y) = plain_middle(at, n);
            for (name, value) in [("PinX", x), ("PinY", y)] {
                Arc::make_mut(&mut shape.sheet).set_cell(&CellAddr::direct(name), Cell::number(value)).unwrap();
            }
            Arc::new(shape)
        })
        .collect();
    let ids = shapes.iter().map(|shape| shape.id).collect();
    session
        .edit("a plain page", |doc| {
            Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes = shapes.into_iter().collect();
            Ok(())
        })
        .unwrap();
    (session, ids)
}

fn run(session: &mut Session, command: &str, params: &Value) -> Value {
    session.execute(command, params).unwrap_or_else(|e| panic!("{command}: {e}"))
}
