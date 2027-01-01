//! A page worked out in parts holds what one commit of it writes, whatever the parts are, and the evaluator holds one part at a time.

mod random_pages;

use diacraft_doc::{CellAddr, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::{CellAddress, EvalCtx, EvalStats, Evaluator};

/// A shape with a user cell `name` that has this formula and says 9, which is no cell's result.
fn with(shape: ShapeBuilder, name: &str, formula: &str) -> ShapeBuilder {
    shape.row_formula("User", None, RowKey::name(name), "Value", formula, "9")
}

/// What a commit did, but for the counts of its work.
fn without_stats(report: CommitReport) -> CommitReport {
    CommitReport { stats: EvalStats::default(), ..report }
}

fn whole(doc: &mut Document) -> CommitReport {
    let report = commit_in(doc, &Budget::default(), EvalOptions::default(), Scope::Page(1));
    assert!(!report.budget_exhausted, "{report:?}");
    report
}

/// Works page 1 of `doc` out in parts of `most` bytes. → what it did, and the places of the shapes of each part as they were written.
fn in_parts(doc: &mut Document, most: u64) -> (CommitReport, Vec<Range<usize>>) {
    let mut written = Vec::new();
    let report = commit_page_in_parts(doc, 1, &Budget::default(), EvalOptions::default(), most, &mut |_, places| {
        written.push(places);
        true
    });
    assert!(!report.budget_exhausted, "{report:?}");
    (report, written)
}

/// What the first `shapes` shapes of page 1 are estimated at.
fn first(doc: &Document, shapes: usize) -> u64 {
    commit_scratch_estimate(doc, Scope::Shapes { page: 1, from: 0, to: shapes })
}

/// A page of 200 shapes whose cells all say 9. Shapes read the one before them and the one after, others are glued to a shape before and to one after, an instance is narrower than its master and holds
/// none of its cells, two loops go over shapes far from each other, and cells read a loop and random numbers from both sides.
fn page() -> Document {
    let master = MasterBuilder::new().shape(with(ShapeBuilder::new(5).cell("Width", "8"), "Half", "Width*0.5"));
    let point = |shape: u32| format!("PAR(PNT(Sheet.{shape}!Connections.X1,Sheet.{shape}!Connections.Y1))");
    let shape = |id: u32| {
        let made = ShapeBuilder::new(id);
        match id {
            5 => with(made, "Loop", "Sheet.150!User.Loop+1"),
            150 => with(made, "Loop", "Sheet.5!User.Loop+1"),
            20 => with(made, "Round", "Sheet.90!User.Round*2"),
            90 => with(made, "Round", "Sheet.160!User.Round+3"),
            160 => with(made, "Round", "Sheet.20!User.Round-1"),
            3 | 180 => with(made, "Of", "Sheet.5!User.Loop+Sheet.150!User.Loop+Sheet.90!User.Round"),
            12 | 131 => with(made, "Dice", "RAND()"),
            11 => with(made, "Dice", "Sheet.131!User.Dice"),
            130 => with(made, "Dice", "Sheet.12!User.Dice"),
            _ if id % 10 == 7 => made.master(1).cell("Width", "4"),
            _ if id % 10 == 4 && id > 4 && id < 190 => made
                .formula("BeginX", &point(id - 2), "9")
                .formula("BeginY", &point(id - 2), "9")
                .formula("EndX", &point(id + 8), "9")
                .formula("EndY", &point(id + 8), "9")
                .formula("Width", "EndX-BeginX", "9"),
            _ => {
                let placed = made.cell("PinX", &id.to_string()).cell("PinY", "2").cell("Width", "3").cell("Height", "1");
                let placed = placed.formula("LocPinX", "Width*0.5", "9").formula("LocPinY", "Height*0.5", "9");
                let row = |shape: ShapeBuilder, name: &str, of: &str| shape.row_formula("Connections", None, RowKey::Ix(0), name, of, "9");
                let placed = row(row(placed, "X", "Width*1"), "Y", "Height*0.5");
                with(placed, "Next", if id.is_multiple_of(2) { "ThePage!PageWidth+1" } else { "LocPinX+1" })
            }
        }
    };
    let chained = |id: u32| {
        if id % 10 == 9 { with(shape(id), "Chain", &format!("Sheet.{}!Width+Sheet.{}!Width", id - 1, id + 1)) } else { shape(id) }
    };
    let page = (1..=200).map(chained).fold(PageBuilder::new().cell("PageWidth", "11").formula("PageHeight", "PageWidth*2", "9"), PageBuilder::shape);
    DocBuilder::new().master(1, master).page(1, page).build()
}

/// A page of 60 shapes of equal cells that read nothing but their own shape.
fn alike() -> Document {
    let shapes = (0..60).map(|at| with(with(ShapeBuilder::new(at + 1).cell("Width", "2"), "A", "Width+1"), "B", "User.A+1"));
    DocBuilder::new().page(1, shapes.fold(PageBuilder::new(), PageBuilder::shape)).build()
}

#[test]
fn each_shape_is_in_one_part_and_the_parts_are_in_order_and_as_full_as_they_may_be() {
    let lists: [&[u64]; 6] = [&[], &[5], &[3, 3, 3, 3], &[1, 9, 1, 1, 20, 2], &[0, 0, 7, 0], &[u64::MAX, u64::MAX, 1]];
    for estimates in lists {
        for most in [0, 1, 3, 6, 10, u64::MAX] {
            let Cut { parts, largest } = cut(estimates, most);
            let sum = |places: Range<usize>| estimates[places].iter().fold(0_u64, |sum, more| sum.saturating_add(*more));
            let places: Vec<usize> = parts.iter().cloned().flatten().collect();
            assert_eq!(places, (0..estimates.len()).collect::<Vec<_>>(), "{estimates:?} in parts of {most}: {parts:?}");
            for part in &parts {
                assert!(part.len() < 2 || sum(part.clone()) <= most, "{estimates:?}, {most}: {part:?} is more");
                assert!(part.end == estimates.len() || sum(part.start..part.end + 1) > most, "{estimates:?}, {most}: {part:?} has room for one more");
            }
            assert_eq!(Some(largest), parts.into_iter().map(sum).max(), "{estimates:?} in parts of {most}");
        }
    }
}

#[test]
fn a_page_in_parts_holds_what_one_commit_of_it_writes() {
    let before = page();
    let mut once = before.clone();
    let report = whole(&mut once);
    assert!(report.added > 0 && report.stats.cycles > 1, "an instance is given a cell and there are loops: {report:?}");
    for (most, parts) in [(0, 200), (first(&before, 7), 20), (u64::MAX, 1)] {
        let mut doc = before.clone();
        let (done, written) = in_parts(&mut doc, most);
        assert_eq!(doc, once, "in parts of {most} bytes");
        assert_eq!(without_stats(done), without_stats(report), "in parts of {most} bytes");
        assert!(written.len() >= parts, "{} parts of {most} bytes", written.len());
    }
}

/// An instance inherits a cell that reads a later shape, and that shape reads the inherited cell: in one commit of the page the later shape's cell comes first, for the sheet holds it.
#[test]
fn a_loop_through_an_inherited_cell_ends_as_it_does_in_one_commit_of_the_page() {
    let master = MasterBuilder::new().shape(with(ShapeBuilder::new(5), "Ask", "Far!User.Told+1"));
    let far = |id: u32| with(ShapeBuilder::new(id).named("Far", "Far"), "Told", "Sheet.1!User.Ask+1");
    let reader = |id: u32| with(ShapeBuilder::new(id), "Of", "Sheet.1!User.Ask+Sheet.3!User.Told");
    let page = PageBuilder::new().shape(ShapeBuilder::new(1).master(1)).shape(reader(2)).shape(far(3)).shape(reader(4));
    let before = DocBuilder::new().master(1, master).page(1, page.shape(ShapeBuilder::new(5).master(1))).build();
    let mut once = before.clone();
    let report = whole(&mut once);
    assert!(report.stats.cycles > 0 && report.added > 0, "{report:?}");
    let mut doc = before;
    let (done, _) = in_parts(&mut doc, 0);
    assert_eq!(doc, once);
    assert_eq!(without_stats(done), without_stats(report));
}

/// Two `SETF` calls name one cell: the one an instance of an early shape inherits comes after the one a late shape holds, and the last one stays.
#[test]
fn the_setf_calls_of_the_parts_write_in_the_order_of_one_commit_of_the_page() {
    let master = MasterBuilder::new().shape(with(ShapeBuilder::new(5), "Tell", "SETF(GETREF(First!User.Told),5)"));
    let told = with(ShapeBuilder::new(1).named("First", "First"), "Told", "1");
    let page = PageBuilder::new().shape(told).shape(ShapeBuilder::new(2).master(1));
    let page = page.shape(with(ShapeBuilder::new(3), "Tell", "SETF(GETREF(Sheet.1!User.Told),7)"));
    let page = page.shape(with(ShapeBuilder::new(4), "Of", "Sheet.1!User.Told*2"));
    let before = DocBuilder::new().master(1, master).page(1, page).build();
    let mut once = before.clone();
    let report = whole(&mut once);
    assert!(report.setf_written > 0, "{report:?}");
    let mut doc = before;
    let (done, _) = in_parts(&mut doc, 0);
    assert_eq!(doc, once);
    assert_eq!(without_stats(done), without_stats(report));
}

/// A cell kept for the parts after it holds the formulas its `SETF` calls are to write, and is charged for them until it is let go of.
#[test]
fn a_cell_that_is_kept_stays_charged_for_the_calls_it_holds() {
    let asks = format!("SETF(GETREF(Sheet.2!User.Told),\"\"\"{}\"\"\")+RAND()", "x".repeat(5_000));
    let asking = with(with(ShapeBuilder::new(2), "Told", "1"), "Ask", &asks);
    let page = PageBuilder::new().shape(with(ShapeBuilder::new(1), "Of", "Sheet.2!User.Ask")).shape(asking);
    let doc = DocBuilder::new().page(1, page).build();
    let of = CellAddr::in_row("User", None, RowKey::name("Of"), "Value");
    let mut ctx = EvalCtx::default();
    Evaluator::new(&doc, &mut ctx).evaluate_cell(&CellAddress::new(SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0)), of));
    let (kept, all) = (ctx.cells_by_turn(), ctx.bytes_held());
    assert_eq!(kept.iter().map(|(_, cell)| cell.setf.len()).collect::<Vec<_>>(), [1], "the cell that drew a number, with its call");
    ctx.next_part(kept);
    assert!((5_000..all).contains(&ctx.bytes_held()), "{} bytes of {all}", ctx.bytes_held());
    ctx.next_part(Vec::new());
    assert_eq!(ctx.bytes_held(), 0);
}

#[test]
fn a_page_whose_shapes_read_their_own_cells_takes_the_steps_of_one_commit_and_holds_its_largest_part() {
    let before = alike();
    let mut once = before.clone();
    let page = whole(&mut once).stats;
    let mut doc = before.clone();
    let (report, written) = in_parts(&mut doc, first(&before, 10));
    assert_eq!(doc, once);
    assert_eq!(report.stats.steps, page.steps);
    assert_eq!(report.stats.cells_worked, page.cells_worked);
    assert_eq!(written, (0..6).map(|at| at * 10..at * 10 + 10).collect::<Vec<_>>());
    let alone = |part: Range<usize>| {
        let scope = Scope::Shapes { page: 1, from: part.start, to: part.end };
        commit_in(&mut before.clone(), &Budget::default(), EvalOptions::default(), scope).stats.bytes_peak
    };
    assert_eq!(Some(report.stats.bytes_peak), written.into_iter().map(alone).max());
    let (part, page) = (report.stats.bytes_peak, page.bytes_peak);
    assert!(part * 4 < page, "a sixth of the page held {part} bytes and the page {page}");
}

#[test]
fn a_page_of_one_part_is_one_commit_of_it_with_its_work() {
    let before = page();
    let mut once = before.clone();
    let report = whole(&mut once);
    let mut doc = before.clone();
    let estimate = commit_scratch_estimate(&before, Scope::Page(1));
    let places = 0..200;
    assert_eq!(in_parts(&mut doc, estimate), (report, vec![places]));
    assert_eq!(doc, once);
    assert_eq!(largest_part_estimate(&before, 1, estimate), estimate);
    assert!(largest_part_estimate(&before, 1, estimate - 1) < estimate);
    let one = (0..200).map(|at| commit_scratch_estimate(&before, Scope::Shapes { page: 1, from: at, to: at + 1 })).max();
    assert_eq!(Some(largest_part_estimate(&before, 1, 0)), one, "a part is one shape at the least");
}

#[test]
fn the_parts_share_the_steps_of_one_budget() {
    let before = alike();
    let steps = whole(&mut before.clone()).stats.steps;
    let mut doc = before.clone();
    let most = first(&before, 10);
    let run =
        |doc: &mut Document, steps: u64| commit_page_in_parts(doc, 1, &Budget::with_steps(steps), EvalOptions::default(), most, &mut |_, _| true);
    assert!(!run(&mut doc.clone(), steps).budget_exhausted);
    let short = run(&mut doc, steps - 1);
    assert!(short.budget_exhausted && !short.memory_exhausted, "{short:?}");
    let written = |at: usize| doc.page(1).unwrap().shapes.get(at) != before.page(1).unwrap().shapes.get(at);
    assert!((0..50).all(written), "the parts before the last hold their values");
}

/// The caller has no more memory after the second part: that ends the commit as a budget of memory that ran out does.
#[test]
fn a_caller_with_no_more_memory_ends_the_commit_where_it_is() {
    let before = alike();
    let mut doc = before.clone();
    let mut parts = 0;
    let most = first(&before, 10);
    let report = commit_page_in_parts(&mut doc, 1, &Budget::default(), EvalOptions::default(), most, &mut |_, _| {
        parts += 1;
        parts < 2
    });
    assert!(report.budget_exhausted && report.memory_exhausted, "{report:?}");
    assert_eq!(parts, 2);
    let written = (0..60).filter(|at| doc.page(1).unwrap().shapes.get(*at) != before.page(1).unwrap().shapes.get(*at)).count();
    assert_eq!(written, 20);
    let whole = commit_page_in_parts(&mut before.clone(), 1, &Budget::default(), EvalOptions::default(), u64::MAX, &mut |_, _| false);
    assert!(whole.budget_exhausted && whole.memory_exhausted, "{whole:?}");
}

/// A budget of memory that holds a part and not the page is enough: the parts are held to a share of it, whatever the caller asks.
#[test]
fn a_page_past_the_memory_of_the_budget_is_worked_out_in_parts() {
    let before = alike();
    let page = whole(&mut before.clone()).stats.bytes_peak;
    let budget = Budget { bytes: page / 2, ..Budget::default() };
    let mut once = before.clone();
    assert!(commit_in(&mut once, &budget, EvalOptions::default(), Scope::Page(1)).memory_exhausted);
    whole(&mut once);
    let mut doc = before;
    let report = commit_page_in_parts(&mut doc, 1, &budget, EvalOptions::default(), u64::MAX, &mut |_, _| true);
    assert!(!report.budget_exhausted, "{report:?}");
    assert_eq!(doc, once);
}

#[test]
fn a_page_that_is_not_there_or_holds_no_shape_is_one_part() {
    let before = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "4").formula("PageHeight", "PageWidth*2", "9")).build();
    let mut doc = before.clone();
    let (report, written) = in_parts(&mut doc, 0);
    assert_eq!((report.written, written.len()), (1, 1));
    let mut parts = 0;
    let report = commit_page_in_parts(&mut doc, 7, &Budget::default(), EvalOptions::default(), 0, &mut |_, _| {
        parts += 1;
        true
    });
    assert_eq!((report, parts), (CommitReport::default(), 1));
    assert_eq!(largest_part_estimate(&doc, 7, 0), 0);
}
