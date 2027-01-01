//! What an edit of one shape costs on a page of thousands of BPMN Tasks, each a group of a dozen shapes that take their formulas from one master, and on one of thousands of labelled connectors.

use std::sync::Arc;
use std::time::{Duration, Instant};

use diacraft_calc::{Budget, EvalOptions, MAX_KEPT_BYTES, ReaderIndex, Scope, changes_between_with, commit_changed_with, commit_in, work};
use diacraft_doc::{CellAddr, CellEdit, Document, FormulaSlot, Owner, RowKey, Shape, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_testkit::fixtures::{BpmnPage, LabelledPage};
use diacraft_testkit_base::rng::SplitMix;

/// The most formulas that an edit of one Task may ask whether they read beyond their sheet: those of the Task and of the two flows glued to it, and not those of the page.
const MOST_ASKED: u64 = 400;

/// Writes `PinX` of the Task at `place` and gives what a commit that puts `index` right takes, with the changes found by it.
fn commit(index: &mut ReaderIndex, doc: &mut Document, page: u32, place: u32, x: f64) -> (Duration, Duration, u64) {
    let before = doc.clone();
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(page), place));
    doc.write_cell(&sheet, &CellAddr::direct("PinX"), CellEdit::Value(Value::from_text(&x.to_string())), WriteOrigin::Drawing).expect("a write");
    let started = Instant::now();
    let changes = changes_between_with(index, &before, doc, page);
    let compared = started.elapsed();
    work::reset();
    let started = Instant::now();
    let report = commit_changed_with(index, doc, &Budget::default(), EvalOptions::default(), page, &changes);
    let took = started.elapsed();
    assert!(!report.budget_exhausted && !report.memory_exhausted, "{report:?}");
    (compared, took, report.stats.steps)
}

/// The place on the page of the `at`-th Task.
fn place_of(large: &BpmnPage, at: usize) -> u32 {
    let page = large.document().page(large.page).expect("the page");
    page.shapes.iter().position(|shape| shape.id == large.tasks[at]).and_then(|place| u32::try_from(place).ok()).expect("a place")
}

/// The shapes of `shape` with itself, the formulas they hold, those of them that name another sheet, and the cells that take the formula of the master.
fn formulas_of(shape: &Shape) -> [usize; 4] {
    let mut counts = [1, 0, 0, 0];
    let cells = shape.sheet.sections.iter().flat_map(|section| section.cells.iter().chain(section.rows.iter().flat_map(|row| row.cells.iter())));
    for (_, cell) in shape.sheet.cells.iter().chain(cells) {
        match &cell.formula {
            FormulaSlot::Local(formula) => {
                counts[1] += 1;
                counts[2] += usize::from(formula.source.contains('!'));
            }
            FormulaSlot::Inherit => counts[3] += 1,
            _ => {}
        }
    }
    for member in shape.children.iter() {
        for (sum, of) in counts.iter_mut().zip(formulas_of(member)) {
            *sum += of;
        }
    }
    counts
}

/// The figures of the commit alone: the index made, and kept where it is under the cap.
fn index_figures(large: &BpmnPage) {
    let mut doc = large.document().clone();
    let mut index = ReaderIndex::new();
    let place = place_of(large, large.middle());
    let region = stats_alloc::Region::new(crate::GLOBAL);
    for at in 0..3_u8 {
        let (compared, took, steps) = commit(&mut index, &mut doc, large.page, place, 3.0 + f64::from(at));
        eprintln!(
            "  commit {at}: compared in {compared:.1?}, commit {took:.1?}, {steps} steps, {} formulas asked, index charged {} bytes",
            work::formulas_asked(),
            index.held_bytes()
        );
    }
    let change = region.change();
    eprintln!("  allocator: {} bytes more than before", change.bytes_allocated.saturating_sub(change.bytes_deallocated));
}

/// Prints what each edit of a Task in the middle of the page takes, made `times` times.
fn edit_figures(large: &mut BpmnPage, times: usize) {
    let at = large.middle();
    type Edit = (&'static str, fn(&mut BpmnPage, usize, usize));
    let edits: [Edit; 9] = [
        ("move by the arrow key", |page, at, _| page.press_right(at)),
        ("the page made ready for a snap", |page, at, _| page.make_ready(at)),
        ("move by the arrow key, the page ready", |page, at, _| page.press_right(at)),
        ("move by a distance", |page, at, _| page.move_by(at, (0.0, 0.125))),
        ("text", |page, at, n| page.write_text(at, &format!("Text {n}"))),
        ("fill", |page, at, n| page.fill(at, ["#336699", "#CC3366", "#66CC33"][n])),
        ("undo of the fill", |page, _, _| page.undo()),
        ("redo of the fill", |page, _, _| page.redo()),
        ("move after it", |page, at, _| page.move_by(at, (0.0, -0.125))),
    ];
    for (name, edit) in edits {
        let mut line = format!("  {name}:");
        for n in 0..times.min(3) {
            if name.ends_with("the page ready") {
                large.make_ready(at);
            }
            work::reset();
            diacraft_doc::work::reset();
            let started = Instant::now();
            edit(large, at, n);
            line += &format!(
                " {:.1?} ({} commits, {} steps, {} asked, {} cells, {} list reads)",
                started.elapsed(),
                work::commits(),
                work::steps(),
                work::formulas_asked(),
                work::cells_walked(),
                diacraft_doc::work::list_reads()
            );
        }
        eprintln!("{line}");
    }
}

/// The time of each edit, of the commit alone, and what the index is charged. `LARGE_PAGES` gives the numbers of Tasks (`600,1700,5000` without it), `LARGE_PAGE_TIMES` how often each edit is
/// made (3 without it), and `LARGE_PAGE_EDITS` a number of moves to make after them, for a profiler.
#[test]
#[ignore = "a measurement for a person to read: run it alone in a release build, with --ignored --nocapture"]
fn what_an_edit_of_one_task_takes_on_a_page_of_thousands() {
    let sizes = std::env::var("LARGE_PAGES").unwrap_or_else(|_| "600,1700,5000".to_owned());
    let number = |name: &str| std::env::var(name).ok().and_then(|text| text.parse::<usize>().ok());
    let (moves, times) = (number("LARGE_PAGE_EDITS").unwrap_or(0), number("LARGE_PAGE_TIMES").unwrap_or(3));
    for count in sizes.split(',').map(|text| text.trim().parse::<usize>().expect("a number of Tasks")) {
        let started = Instant::now();
        let region = stats_alloc::Region::new(crate::GLOBAL);
        let mut large = BpmnPage::of(count);
        let held = region.change();
        eprintln!(
            "{count} Tasks and {} flows: made in {:.1?}, {} bytes held",
            large.document().page(large.page).map_or(0, |page| page.connects.len() / 2),
            started.elapsed(),
            held.bytes_allocated.saturating_sub(held.bytes_deallocated)
        );
        let page = large.document().page(large.page).expect("the page");
        let of = |shape: Option<&Shape>| shape.map(formulas_of);
        eprintln!(
            "  shapes, formulas, those that name a sheet, cells that take the master's: a Task {:?}, its master {:?}, a flow {:?}",
            of(page.shapes.iter().find(|shape| !shape.children.is_empty()).map(|shape| &**shape)),
            of(large.document().masters.get(0).and_then(|master| master.shapes.get(0)).map(|shape| &**shape)),
            of(page.shapes.iter().find(|shape| shape.children.is_empty()).map(|shape| &**shape))
        );
        edit_figures(&mut large, times);
        eprintln!("  the session's index is charged {} bytes", large.session.calc_index_held());
        index_figures(&large);
        let at = large.middle();
        let started = Instant::now();
        for n in 0..moves {
            large.move_by(at, (0.0, if n % 2 == 0 { 0.125 } else { -0.125 }));
        }
        if moves > 0 {
            eprintln!("  {moves} moves in {:.1?}", started.elapsed());
            large.make_ready(at);
            let mut pressed = Duration::ZERO;
            for _ in 0..moves {
                let started = Instant::now();
                large.press_right(at);
                pressed += started.elapsed();
                large.make_ready(at);
            }
            eprintln!("  {moves} presses of an arrow key, the page ready for each, in {pressed:.1?}");
        }
        drop(large);
    }
}

/// After a first edit, which finds what reads what on the page, each edit of a Task asks the formulas of what it replaced, on a page of 1,700 Tasks as on one of 40: the index of the page is kept.
#[test]
fn an_edit_of_one_task_of_1_700_asks_no_formula_of_the_other_tasks() {
    let mut asked: Vec<Vec<(&str, u64, u64)>> = Vec::new();
    for count in [40, 1_700] {
        let mut large = BpmnPage::of(count);
        large.move_by(3, (0.0, 0.125));
        let held = large.session.calc_index_held();
        assert!(held > 0 && held <= MAX_KEPT_BYTES / 8, "the index of {count} Tasks is charged {held} bytes");
        type Edit = (&'static str, fn(&mut BpmnPage, usize));
        let edits: [Edit; 6] = [
            ("a move", |page, at| page.move_by(at, (0.0, 0.25))),
            ("a text", |page, at| page.write_text(at, "Another text")),
            ("a fill", |page, at| page.fill(at, "#336699")),
            ("an undo", |page, _| page.undo()),
            ("a redo", |page, _| page.redo()),
            ("a move after them", |page, at| page.move_by(at, (0.0, -0.25))),
        ];
        let mut of_page = Vec::new();
        for (name, edit) in edits {
            let at = large.middle();
            work::reset();
            edit(&mut large, at);
            of_page.push((name, work::formulas_asked(), work::steps()));
        }
        asked.push(of_page);
    }
    eprintln!("(edit, formulas asked, steps) on a page of 40 and of 1,700 Tasks: {asked:?}");
    for ((name, small, _), (_, large, _)) in asked[0].iter().zip(&asked[1]) {
        assert!(*large <= MOST_ASKED, "{name} asked {large} formulas of a page of 1,700 Tasks, and {small} of one of 40");
        assert!(*large <= small + small / 4, "{name} asked {large} formulas of a page of 1,700 Tasks, and {small} of one of 40");
    }
}

/// On a page of 5,000 Tasks, whose readings are past the most that an index may hold when each Task has its own, the second edit asks no formula of the page and works out what it does on a page of 50.
#[test]
fn the_second_edit_of_a_page_of_5_000_tasks_costs_what_it_costs_on_a_page_of_50() {
    let work_of = |count: usize| {
        let large = BpmnPage::of(count);
        let mut doc = large.document().clone();
        let mut index = ReaderIndex::new();
        let place = place_of(&large, large.middle());
        commit(&mut index, &mut doc, large.page, place, 3.0);
        let held = index.held_bytes();
        let (_, _, steps) = commit(&mut index, &mut doc, large.page, place, 4.0);
        let shapes: usize = doc.page(large.page).expect("the page").shapes.iter().map(|shape| formulas_of(shape)[0]).sum();
        (work::formulas_asked(), steps, held, shapes as u64)
    };
    let (small, large) = (work_of(50), work_of(5_000));
    eprintln!("(formulas asked, steps, bytes charged, shapes) of the second edit on a page of 50 and of 5,000 Tasks: {small:?} {large:?}");
    assert_eq!(large.0, small.0, "the formulas asked by the second edit");
    assert!(large.2 > 0 && large.2 <= MAX_KEPT_BYTES / 8, "the index of 5,000 Tasks is charged {} bytes", large.2);
    // The names and `ID`s of the page are listed for a commit, a step for each shape; nothing else goes by what the page holds.
    let most = small.1 + large.3;
    assert!(large.1 <= most, "the second edit took {} steps on a page of {} shapes, and {} on a page of 50 Tasks", large.1, large.3, small.1);
}

/// On a page of 5,000 boxes joined by as many labelled connectors that the command made, whose labels each have a block as large as their words, the index is kept with room for eight such pages, and
/// the second edit of a box asks no more formulas than on a page of 50.
#[test]
fn a_page_of_5_000_labelled_connectors_keeps_its_index() {
    let work_of = |count: usize| {
        let large = LabelledPage::of(count);
        let (mut doc, mut index) = (large.doc.clone(), ReaderIndex::new());
        commit(&mut index, &mut doc, large.page, large.middle(), 3.0);
        let held = index.held_bytes();
        let (_, _, steps) = commit(&mut index, &mut doc, large.page, large.middle(), 4.0);
        (work::formulas_asked(), steps, held)
    };
    let (small, large) = (work_of(50), work_of(5_000));
    eprintln!("(formulas asked, steps, bytes charged) of the second edit on a page of 50 and of 5,000 labelled connectors: {small:?} {large:?}");
    assert_eq!(large.0, small.0, "the formulas asked by the second edit");
    assert!(large.2 > 0 && large.2 <= MAX_KEPT_BYTES / 8, "the index of 5,000 labelled connectors is charged {} bytes", large.2);
    let most = small.1 + 2 * 5_000;
    assert!(large.1 <= most, "the second edit took {} steps on a page of 10,000 shapes, and {} on one of 100", large.1, small.1);
}

/// The charge of an index of a page of Tasks is what it holds: the bytes the allocator gets back when it is let go of are no more than the charge, and no less than a third of it. What the Tasks have
/// alike is held once, so nearly all of it is what the flows read, each a sheet with a few readings of its own.
#[test]
fn the_charge_of_the_index_of_a_page_of_tasks_covers_what_it_holds() {
    let large = BpmnPage::of(1_000);
    let mut doc = large.document().clone();
    let mut index = ReaderIndex::new();
    let place = place_of(&large, large.middle());
    commit(&mut index, &mut doc, large.page, place, 3.0);
    let charged = usize::try_from(index.held_bytes()).expect("a figure that fits");
    let region = stats_alloc::Region::new(crate::GLOBAL);
    drop(index);
    let change = region.change();
    let held = change.bytes_deallocated.saturating_sub(change.bytes_allocated);
    eprintln!("a page of 1,000 Tasks: charged {charged} bytes, held {held} bytes");
    assert!(charged > 0 && held <= charged, "the index holds {held} bytes and is charged {charged}");
    assert!(charged <= held.saturating_mul(3), "the index is charged {charged} bytes and holds {held}");
}

/// Fifty edits of the cells of 200 Tasks and their members, each worked out from the index kept from the one before, leave what a recalculation of the whole page leaves, cell by cell.
#[test]
fn fifty_edits_of_200_tasks_leave_what_a_whole_recalculation_leaves() {
    let large = BpmnPage::of(200);
    let mut doc = large.document().clone();
    let whole = |doc: &Document| {
        let mut worked = doc.clone();
        let report = commit_in(&mut worked, &Budget::default(), EvalOptions::default(), Scope::Page(large.page));
        assert!(!report.budget_exhausted && !report.memory_exhausted, "{report:?}");
        (worked, report)
    };
    // The faces of this commit are not the ones the page was opened with: what they change is worked out first.
    doc = whole(&doc).0;
    assert_eq!(whole(&doc).1.written, 0, "a page that is worked out has nothing to write");
    let mut rng = SplitMix(0x1A26_EED1);
    let mut index = ReaderIndex::new();
    let mut written = 0;
    for n in 0..50 {
        let before = doc.clone();
        let place = place_of(&large, rng.below(200));
        let members = doc.page(large.page).and_then(|page| page.shapes.get(place as usize)).map_or(0, |shape| shape.children.len());
        let member = rng.below(members + 1);
        let mut path = vec![place];
        path.extend(member.checked_sub(1).map(|at| u32::try_from(at).expect("a place")));
        let shape = SheetRef::Shape(ShapeRef { owner: Owner::Page(large.page), path });
        let task = SheetRef::Shape(ShapeRef::top(Owner::Page(large.page), place));
        let number = |rng: &mut SplitMix| CellEdit::Value(Value::from_text(&format!("{}.5", 1 + rng.below(4))));
        let formula =
            |text: &str, value: &str| CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(text)), value: Some(Value::from_text(value)) };
        let (sheet, addr, edit) = match rng.below(6) {
            0 => (task, CellAddr::direct("Width"), number(&mut rng)),
            1 => (task, CellAddr::direct("Height"), number(&mut rng)),
            2 => (task, CellAddr::direct("PinX"), number(&mut rng)),
            3 => {
                let kind = ["Service", "User", "Send", "Manual", "None"][rng.below(5)];
                (task, CellAddr::in_row("Property", None, RowKey::name("BpmnTaskType"), "Value"), formula(&format!("\"{kind}\""), kind))
            }
            4 => (shape, CellAddr::direct("Width"), number(&mut rng)),
            _ => (shape, CellAddr::in_row("User", None, RowKey::name("Beside"), "Value"), formula("ThePage!PageWidth+Width", "1")),
        };
        doc.write_cell(&sheet, &addr, edit, WriteOrigin::Drawing).expect("a write");
        let changes = changes_between_with(&mut index, &before, &doc, large.page);
        let report = commit_changed_with(&mut index, &mut doc, &Budget::default(), EvalOptions::default(), large.page, &changes);
        assert!(!report.budget_exhausted && !report.memory_exhausted, "edit {n}: {report:?}");
        written += report.written;
    }
    assert!(written > 50, "the edits reached other cells: {written}");
    let (worked, report) = whole(&doc);
    for (kept, whole) in doc.pages.iter().zip(worked.pages.iter()) {
        for (at, (kept, whole)) in kept.shapes.iter().zip(whole.shapes.iter()).enumerate() {
            assert_eq!(kept, whole, "the shape in place {at}");
        }
    }
    assert_eq!((report.written, &worked), (0, &doc));
}
