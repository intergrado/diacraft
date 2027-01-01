//! The run of one action cell: what `run_action` does with its formula, each write made when
//! its call is reached. The whole item, with its undo step and the drawing worked out again, is `integration-tests/crates/engine/it/draw/actions/action_set_cells.rs`.

use std::cell::RefCell;

use diacraft_calc::rules::MAX_SETF_WRITES;
use diacraft_calc::{ActionRun, ActionSink, Budget, CellAddress, EvalOptions, Go, Scope, commit_in, run_action};
use diacraft_doc::{Cell, CellAddr, Document, FormulaSlot, Lookup, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

/// The caller of a run with no drawing to keep: it bars the writes to the cells `barred` names, and gives the run up where a write is to `gives_up`.
#[derive(Default)]
pub(super) struct Plain {
    barred: Option<CellAddr>,
    gives_up: Option<CellAddr>,
    followed: RefCell<Vec<CellAddr>>,
}

impl ActionSink for Plain {
    fn bars(&self, target: &CellAddress) -> bool {
        self.barred.as_ref() == Some(&target.addr)
    }

    fn follow(&self, _: &Document, _: &mut Document, written: &CellAddress) -> bool {
        self.followed.borrow_mut().push(written.addr.clone());
        self.gives_up.as_ref() != Some(&written.addr)
    }
}

fn user(name: &str) -> CellAddr {
    CellAddr::in_row("User", None, RowKey::name(name), "Value")
}

fn action_cell(row: &str, cell: &str) -> CellAddr {
    CellAddr::in_row("Actions", None, RowKey::name(row), cell)
}

fn shape_sheet(id: u32) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Page(1), id - 1))
}

/// A shape 2 by 1 with `User.n` 3 and the menu row `Go`, whose `Action` is `formula`.
fn item(id: u32, formula: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).cell("Width", "2").cell("Height", "1").row_cell("User", None, RowKey::name("n"), "Value", "3").row_formula(
        "Actions",
        None,
        RowKey::name("Go"),
        "Action",
        formula,
        "0",
    )
}

fn one(shape: ShapeBuilder) -> Document {
    DocBuilder::new().page(1, PageBuilder::new().shape(shape)).build()
}

fn run_with(doc: &mut Document, id: u32, budget: &Budget, sink: &Plain) -> ActionRun {
    let at = CellAddress::new(shape_sheet(id), action_cell("Go", "Action"));
    run_action(doc, &at, &EvalOptions::default(), budget, sink).expect("the row has a formula")
}

/// Runs the item of shape 1 to its end.
fn run(doc: &mut Document) -> ActionRun {
    let done = run_with(doc, 1, &Budget::default(), &Plain::default());
    assert!(!done.exhausted && !done.given_up);
    done
}

fn held(doc: &Document, sheet: &SheetRef, addr: &CellAddr) -> Option<Cell> {
    match doc.sheet_of(sheet)?.lookup(addr) {
        Lookup::Found(cell) => Some(cell.clone()),
        Lookup::Missing | Lookup::Deleted => None,
    }
}

/// The formula the cell holds of its own, as text.
fn formula(doc: &Document, addr: &CellAddr) -> Option<String> {
    match held(doc, &shape_sheet(1), addr)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// Each write is made when its call is reached, so `Height` takes the new width.
#[test]
fn each_write_is_made_when_its_call_is_reached() {
    let mut doc = one(item(1, "SETF(GETREF(Width),Width*2)+SETF(GETREF(Height),Width)"));
    let done = run(&mut doc);
    assert_eq!((done.written.len(), done.writes, done.dropped, done.refused), (2, 2, 0, 0));
    assert_eq!((formula(&doc, &CellAddr::direct("Width")).as_deref(), formula(&doc, &CellAddr::direct("Height")).as_deref()), (Some("4"), Some("4")));
}

/// A later call, its value and its condition, reads what an earlier call wrote, through a formula that depends on the cell too.
#[test]
fn a_later_call_reads_what_an_earlier_one_wrote() {
    let twice = |action: &str| {
        item(1, action).row_formula("User", None, RowKey::name("Twice"), "Value", "User.n*10", "30").row_cell(
            "User",
            None,
            RowKey::name("m"),
            "Value",
            "0",
        )
    };
    for (action, n, m) in [
        ("SETF(GETREF(User.n),User.n+1)+SETF(GETREF(User.m),User.Twice)", "4", Some("40")),
        ("SETF(GETREF(User.n),User.n+1)+SETF(GETREF(User.n),User.n+1)", "5", None),
        ("IF(User.n=3,SETF(GETREF(User.n),5),0)+SETF(GETREF(User.m),User.n)", "5", Some("5")),
        ("SETF(GETREF(User.n),7)+SETF(GETREF(User.gone),1)+SETF(GETREF(User.m),User.n)", "7", Some("7")),
    ] {
        let mut doc = one(twice(action));
        run(&mut doc);
        assert_eq!((formula(&doc, &user("n")).as_deref(), formula(&doc, &user("m")).as_deref()), (Some(n), m), "{action}");
    }
}

/// Only the branch that is taken asks for a write.
#[test]
fn the_branch_not_taken_asks_for_nothing() {
    let mut doc = one(item(1, "IF(User.n>3,SETF(GETREF(User.n),1),SETF(GETREF(User.n),User.n+1))"));
    let done = run(&mut doc);
    assert_eq!((done.failed, done.written.len()), (0, 1));
    assert_eq!(formula(&doc, &user("n")).as_deref(), Some("4"));
}

/// Two calls for one cell each write, so the cell holds what the later one wrote; it is listed once.
#[test]
fn the_last_call_for_a_cell_wins() {
    let mut doc = one(item(1, "SETF(GETREF(User.n),7)+SETF(GETREF(User.n),8)"));
    let done = run(&mut doc);
    assert_eq!((done.written.len(), done.writes, formula(&doc, &user("n")).as_deref()), (1, 2, Some("8")));
}

/// Quoted text is written as a formula, text in three pairs of quotation marks as text, a number in its unit, and a guard does not stop it.
#[test]
fn what_is_written_is_the_formula_the_second_argument_gives() {
    for (action, cell, want) in [
        ("SETF(GETREF(User.n),\"Height*7/13\")", user("n"), "Height*7/13"),
        ("SETF(GETREF(User.n),\"\"\"Basalt\"\"\")", user("n"), "\"Basalt\""),
        ("SETF(GETREF(Width),3 in)", CellAddr::direct("Width"), "3 in"),
        ("SETF(\"User.n\",\"2.5*3\")", user("n"), "2.5*3"),
    ] {
        let mut doc = one(item(1, action).formula("Width", "GUARD(2 in)", "2"));
        let done = run(&mut doc);
        assert_eq!((done.failed, done.written.len(), done.refused), (0, 1, 0), "{action}");
        assert_eq!(formula(&doc, &cell).unwrap().to_ascii_lowercase(), want.to_ascii_lowercase(), "{action}");
    }
}

/// A call in error changes no cell and is counted, and the calls on either side of it are made.
#[test]
fn a_call_in_error_is_counted_and_the_others_are_made() {
    for bad in [
        "SETF(GETREF(User.gone),1)",
        "SETF(User.n,2)",
        "SETF(GETREF(User.n),\"1+\")",
        "SETF(GETREF(User.n))",
        "SETF(GETREF(User.n),NOSUCHFUNCTION(1))",
    ] {
        let mut doc = one(item(1, &format!("SETF(GETREF(Width),5)+{bad}+SETF(GETREF(Height),6)")));
        let done = run(&mut doc);
        assert_eq!((done.failed, done.written.len()), (1, 2), "{bad}");
        assert!(held(&doc, &shape_sheet(1), &user("gone")).is_none(), "{bad}: no row is made");
        assert_eq!(formula(&doc, &user("n")), None, "{bad}");
    }
}

/// A formula that comes to an error before any call says so, and asks for nothing.
#[test]
fn a_formula_in_error_reaches_no_call() {
    let mut doc = one(item(1, "IF(1/0,SETF(GETREF(User.n),1),SETF(GETREF(User.n),2))"));
    let done = run(&mut doc);
    assert!(done.in_error && done.failed == 0 && done.asked == 0);
}

/// A cell the sheet can hold and does not is written, in a row that is there too; a row or a section that is not there is not made, nor is a cell of another kind of sheet.
#[test]
fn a_cell_that_has_a_place_is_written_and_no_row_or_section_is_made() {
    for (target, there) in [
        ("LockWidth", true),
        ("Actions.Go.Checked", true),
        ("User.n.Prompt", true),
        ("Actions.Gone.Checked", false),
        ("Prop.Gone", false),
        ("Geometry1.NoShow", false),
        ("PageWidth", false),
    ] {
        let mut doc = one(item(1, &format!("SETF(GETREF({target}),1)")));
        let done = run(&mut doc);
        assert_eq!((done.failed, done.written.len()), if there { (0, 1) } else { (1, 0) }, "{target}");
    }
}

/// The row of the master runs on the instance it was chosen on, with the instance's own cells, and writes there.
#[test]
fn an_inherited_row_runs_on_the_instance() {
    let master = MasterBuilder::new().shape(item(5, "SETF(GETREF(User.n),User.n+Width)"));
    let instance = |id: u32, width: &str| ShapeBuilder::new(id).master(1).master_shape(5).cell("Width", width);
    let mut doc = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance(1, "10")).shape(instance(2, "20"))).build();
    let done = run(&mut doc);
    assert_eq!(done.written, [CellAddress::new(shape_sheet(1), user("n"))]);
    commit_in(&mut doc, &Budget::default(), EvalOptions::default(), Scope::Page(1));
    let value = |id: u32| held(&doc, &shape_sheet(id), &user("n")).and_then(|c| c.value).map(|v| v.text().to_owned());
    assert_eq!((value(1).as_deref(), value(2)), (Some("13"), None));
}

/// The commands a formula reaches are numbers in the order they were reached; the one in a cell the formula reads, and one that is no whole number, are none.
#[test]
fn the_commands_reached_are_numbers_and_nothing_runs() {
    let shape = item(1, "SETF(GETREF(User.n),1)+DOCMD(1312)+IF(Width>5,DOCMD(1045),DOCMD(1058))+DOCMD(1.5)+DOCMD(-1)+User.Other").row_formula(
        "User",
        None,
        RowKey::name("Other"),
        "Value",
        "DOCMD(1048)",
        "0",
    );
    let done = run(&mut one(shape));
    assert_eq!(done.commands, [1312, 1058]);
    assert_eq!((done.failed, done.written.len()), (0, 1));
}

/// Where the calls reached say to go, in the order reached; a call that names nothing to go to is not listed, and one in a cell that is read is that cell's own.
#[test]
fn the_links_and_pages_reached_are_listed_and_nothing_is_followed() {
    let shape = item(
        1,
        "HYPERLINK(\"https://example.net\",\"part\",\"e\",TRUE,\"f\")+_GOTOPAGE(\"Ridge\")+IF(User.n>9,GOTOPAGE(\"Delta\"),0)+HYPERLINK(\"\")+HYPERLINK(1)+GOTOPAGE(2)+User.Other",
    )
    .row_formula("User", None, RowKey::name("Other"), "Value", "HYPERLINK(\"https://example.org\")", "0");
    let done = run(&mut one(shape));
    let link = Go::Link {
        address: "https://example.net".to_owned(),
        sub_address: "part".to_owned(),
        extra_info: "e".to_owned(),
        new_window: true,
        frame: "f".to_owned(),
    };
    let page = |name: &str| Go::Page { name: name.to_owned() };
    assert_eq!(done.goes, [link, page("Ridge"), page("")]);
}

/// A call in a cell the formula reads is that cell's own: reading its value asks for no write.
#[test]
fn a_call_in_a_cell_that_is_read_asks_for_nothing() {
    let shape = item(1, "SETF(GETREF(Width),User.Other+9)").row_formula("User", None, RowKey::name("Other"), "Value", "SETF(GETREF(User.n),99)", "0");
    let done = run(&mut one(shape));
    assert_eq!(done.written.iter().map(|at| at.addr.clone()).collect::<Vec<_>>(), [CellAddr::direct("Width")]);
}

/// At most the writes of one edit are made, and the calls past them are counted.
#[test]
fn the_writes_past_the_cap_are_dropped_and_counted() {
    let many = MAX_SETF_WRITES + 36;
    let formula: Vec<String> = (0..many).map(|k| format!("SETF(GETREF(User.T{k}),{k}+1)")).collect();
    let mut shape = item(1, &formula.join("+"));
    for k in 0..many {
        shape = shape.row_cell("User", None, RowKey::name(&format!("T{k}")), "Value", "0");
    }
    let done = run(&mut one(shape));
    assert_eq!((done.failed, done.written.len(), done.dropped), (0, MAX_SETF_WRITES, 36));
}

/// A budget that runs out is said and takes back every write, as does a caller that gives the run up; a write the caller bars is left out and counted.
#[test]
fn a_run_is_taken_back_whole_and_a_barred_write_is_left_out() {
    let calls = "SETF(GETREF(User.n),1)+SETF(GETREF(Width),9)+SETF(GETREF(User.n),2)";
    let mut doc = one(item(1, calls));
    let before = doc.clone();
    let short = run_with(&mut doc, 1, &Budget { steps: 3, ..Budget::default() }, &Plain::default());
    assert!(short.exhausted);
    assert_eq!(doc, before);
    let given_up = run_with(&mut doc, 1, &Budget::default(), &Plain { gives_up: Some(CellAddr::direct("Width")), ..Plain::default() });
    assert!(given_up.given_up);
    assert_eq!(doc, before);
    let sink = Plain { barred: Some(user("n")), ..Plain::default() };
    let done = run_with(&mut doc, 1, &Budget::default(), &sink);
    assert_eq!((done.barred, done.asked, done.written.len()), (2, 1, 1));
    assert_eq!(*sink.followed.borrow(), [CellAddr::direct("Width")]);
    assert_eq!(formula(&doc, &user("n")), None);
}

/// A row with no formula, and one whose formula does not parse, have nothing to run.
#[test]
fn a_cell_with_no_formula_has_no_run() {
    for mut doc in [one(ShapeBuilder::new(1).row_cell("Actions", None, RowKey::name("Go"), "Action", "0")), one(item(1, "SETF(GETREF(User.n),"))] {
        let at = CellAddress::new(shape_sheet(1), action_cell("Go", "Action"));
        assert!(run_action(&mut doc, &at, &EvalOptions::default(), &Budget::default(), &Plain::default()).is_none());
    }
}
