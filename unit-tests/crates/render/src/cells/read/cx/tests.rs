use std::sync::Arc;

use diacraft_doc::{Cell, Owner, ShapeRef};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::super::eval_ctx;
use super::*;

/// `n` shapes that each hold `RGB(1,2,3)` as a formula and no value in their fill.
fn unsaved_fills(n: u32) -> Document {
    let mut page = PageBuilder::new();
    for id in 1..=n {
        page = page.shape(ShapeBuilder::new(id).set(CellAddr::direct("FillForegnd"), Cell::with_formula("RGB(1,2,3)", None)));
    }
    DocBuilder::new().page(1, page).build()
}

fn fill_of(at: u32) -> (SheetRef, CellAddr) {
    (SheetRef::Shape(ShapeRef::top(Owner::Page(1), at)), CellAddr::direct("FillForegnd"))
}

#[test]
fn the_steps_for_cells_with_no_saved_value_running_out_leave_the_rest_unanswered_and_keep_nothing_of_them() {
    let doc = Arc::new(unsaved_fills(4));
    // What one cell costs, counted.
    let one = {
        let mut ctx = eval_ctx();
        let cx = Cx::new(&doc, &mut ctx);
        let (sheet, addr) = fill_of(0);
        assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
        cx.own.borrow().stats.steps
    };
    assert!(one > 0, "a cell takes steps");
    // Steps for two cells and a half: the first two are answered and kept, the third runs out on the way, and so does the fourth, at once.
    let cache = WorkedCache::new(Arc::clone(&doc));
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache)).with_unsaved_steps(one * 2 + one / 2);
    let read: Vec<Option<Rgba>> = (0..4)
        .map(|at| {
            let (sheet, addr) = fill_of(at);
            cx.colour_at(&sheet, &addr)
        })
        .collect();
    assert_eq!(read[..2], [Some(Rgba::rgb(1, 2, 3)), Some(Rgba::rgb(1, 2, 3))]);
    assert_eq!(read[2..], [None, None], "the cells past the steps are read as they were before: no value, and so no colour");
    assert!(cx.unsaved_exhausted());
    assert_eq!(cx.take_skips().into_list().iter().filter(|s| s.kind == SkipKind::UnsavedUnanswered).map(|s| s.count).sum::<usize>(), 2);
    assert_eq!(cache.answers(), 2, "only what was worked out is kept");
    // A frame of the same document with steps of its own finds those two in the cache and works the other two out.
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache)).with_unsaved_steps(one * 2 + one / 2);
    for at in 0..4 {
        let (sheet, addr) = fill_of(at);
        assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)), "cell {at}");
    }
    assert!(!cx.unsaved_exhausted());
    assert_eq!(cache.answers(), 4);
}

/// The clock of a frame is looked at between shapes, so a frame that has more steps than one shape may take gives them out a shape at a time, to the last.
#[test]
fn the_steps_of_a_long_frame_are_given_out_a_shape_at_a_time_and_only_what_was_spent_is_charged() {
    let doc = Arc::new(unsaved_fills(2));
    let one = {
        let mut ctx = eval_ctx();
        let cx = Cx::new(&doc, &mut ctx);
        let (sheet, addr) = fill_of(0);
        cx.colour_at(&sheet, &addr);
        cx.own.borrow().stats.steps
    };
    assert!(one > 1, "a cell takes some steps");
    let extra = one + one / 2;
    let allowed =
        Allowance { theme_steps: MAX_THEME_STEPS_PER_SHAPE + extra, unsaved_steps: MAX_UNSAVED_STEPS_PER_SHAPE + extra, ..Allowance::of_reading() };
    let cache = WorkedCache::with_steps(Arc::clone(&doc), u64::MAX);
    let mut ctx = allowed.themed_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache)).with(allowed);
    let left = || (cx.ev.borrow().steps_left(), cx.own.borrow().steps_left());
    let mut unsaved = [0; 2];
    for (at, left_after) in unsaved.iter_mut().enumerate() {
        assert_eq!(left(), (MAX_THEME_STEPS_PER_SHAPE, MAX_UNSAVED_STEPS_PER_SHAPE), "shape {at} has what a shape may take, of either kind");
        let (sheet, addr) = fill_of(u32::try_from(at).unwrap());
        assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
        assert_eq!(left().1, MAX_UNSAVED_STEPS_PER_SHAPE - one);
        cx.next_shape();
        *left_after = left().1;
    }
    assert_eq!(unsaved, [MAX_UNSAVED_STEPS_PER_SHAPE, MAX_UNSAVED_STEPS_PER_SHAPE - one + one / 2], "the third has what is left");
    drop(cx);
    assert_eq!(cache.steps_spent(), 2 * one);
}

/// A shape whose `LineCap` and `Rounding` take every step there is: each evaluates the last of forty cells, each of which evaluates the one before it twice, and the first makes a long text.
fn endless(id: u32) -> ShapeBuilder {
    let row = |i: u32| CellAddr::in_row("User", None, RowKey::name(&format!("r{i}")), "Value");
    let held = |formula: &str| Cell::with_formula(formula, Some(diacraft_doc::Value::from_text("1")));
    let first = held("LEN(SUBSTITUTE(REPT(\"a\",100000),\"a\",\"bc\"))");
    let shape = (1..40).fold(ShapeBuilder::new(id).set(row(0), first), |shape, i| {
        shape.set(row(i), held(&format!("EVALCELL(User.r{0})+EVALCELL(User.r{0})", i - 1)))
    });
    ["LineCap", "Rounding"].iter().fold(shape, |shape, name| shape.set(CellAddr::direct(name), Cell::with_formula("EVALCELL(User.r39)", None)))
}

/// The clock of a frame is looked at between shapes, so what one shape may take is how long a crafted one holds the window.
#[test]
fn a_shape_whose_formulas_never_end_is_left_to_its_defaults_at_the_steps_of_one_shape_and_says_so() {
    let doc = Arc::new(DocBuilder::new().page(1, PageBuilder::new().shape(endless(1))).build());
    let cache = WorkedCache::new(Arc::clone(&doc));
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache));
    let sheet = fill_of(0).0;
    let read = ["LineCap", "Rounding"].map(|name| cx.val(&sheet, &CellAddr::direct(name)));
    let steps = cx.own.borrow().stats.steps;
    assert!(steps <= 750_000, "{steps} steps for one shape");
    assert_eq!(read, [Val::Missing, Val::Missing], "both cells are as they were before their formulas were worked out");
    assert_eq!(cx.take_skips().into_list().iter().map(|s| (s.kind, s.count)).collect::<Vec<_>>(), [(SkipKind::UnsavedUnanswered, 2)]);
    assert_eq!(cache.answers(), 0, "nothing of them is kept");
    drop(cx);
    assert!(cache.steps_spent() <= 750_000, "the document is charged {} steps", cache.steps_spent());
}

/// The fill of the shape after the crafted one names a shape at the end of a long page, which takes the list of the page's shapes.
#[test]
fn the_shape_after_one_whose_formulas_never_end_is_worked_out_whole() {
    const SHAPES: u32 = 2_000;
    let named = Cell::with_formula(&format!("RGB(Sheet.{SHAPES}!User.Red,2,3)"), None);
    let page = PageBuilder::new().shape(endless(1)).shape(ShapeBuilder::new(2).set(CellAddr::direct("FillForegnd"), named));
    let red = |id: u32| ShapeBuilder::new(id).row_cell("User", None, RowKey::name("Red"), "Value", "1");
    let page = (3..=SHAPES).fold(page, |page, id| page.shape(red(id)));
    let doc = DocBuilder::new().page(1, page).build();
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx);
    cx.val(&fill_of(0).0, &CellAddr::direct("LineCap"));
    assert!(cx.unsaved_exhausted());
    cx.next_shape();
    assert!(!cx.unsaved_exhausted(), "the next shape has steps of its own");
    let (sheet, addr) = fill_of(1);
    assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
    assert_eq!(cx.take_skips().into_list().iter().map(|s| s.count).sum::<usize>(), 1, "the one cell of the shape before");
    assert!(cx.fell_short(), "a share of a walk that met such a shape sends the page to the walk in order");
}

/// A page of nothing but crafted shapes spends what a frame has and no more.
#[test]
fn many_shapes_whose_formulas_never_end_take_the_steps_of_a_frame_in_all() {
    let steps = 2 * MAX_UNSAVED_STEPS_PER_SHAPE + 1_000;
    let doc = DocBuilder::new().page(1, (1..=4).fold(PageBuilder::new(), |page, id| page.shape(endless(id)))).build();
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_unsaved_steps(steps);
    for at in 0..4 {
        cx.val(&fill_of(at).0, &CellAddr::direct("LineCap"));
        cx.next_shape();
    }
    let spent = cx.own.borrow().stats.steps;
    assert!(spent <= steps, "{spent} steps of {steps}");
    assert!(spent > steps * 3 / 4, "{spent} steps of {steps}: the second shape has as many as the first");
    assert!(cx.unsaved_exhausted(), "the last shape finds none left");
    assert_eq!(cx.take_skips().into_list().iter().map(|s| s.count).sum::<usize>(), 4, "each of the four is noted");
}

/// A reading that is no walk of a page (the faces of a drawing's texts, the measures of its cards) is asked for a shape at a time, and more than once for the same.
#[test]
fn a_reading_that_is_asked_for_one_shape_after_another_gives_each_the_steps_of_one_shape_once() {
    let next = ShapeBuilder::new(2).set(CellAddr::direct("FillForegnd"), Cell::with_formula("RGB(1,2,3)", None));
    let doc = DocBuilder::new().page(1, PageBuilder::new().shape(endless(1)).shape(next)).build();
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx);
    for name in ["LineCap", "Rounding", "LineCap"] {
        cx.reads_shape(&ShapeRef::top(Owner::Page(1), 0));
        cx.val(&fill_of(0).0, &CellAddr::direct(name));
    }
    let spent = cx.own.borrow().stats.steps;
    assert!(spent <= MAX_UNSAVED_STEPS_PER_SHAPE, "{spent} steps for one shape asked for three times");
    cx.reads_shape(&ShapeRef::top(Owner::Page(1), 1));
    let (sheet, addr) = fill_of(1);
    assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
}

#[test]
fn a_cache_of_another_document_is_not_used() {
    let (doc, other) = (Arc::new(unsaved_fills(2)), Arc::new(unsaved_fills(2)));
    let cache = WorkedCache::new(Arc::clone(&other));
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with_kept(Some(&cache));
    let (sheet, addr) = fill_of(0);
    assert_eq!(cx.colour_at(&sheet, &addr), Some(Rgba::rgb(1, 2, 3)));
    assert_eq!(cache.answers(), 0, "the cache of the other document was neither read nor written");
}

/// A page of any length is read within the table: a full one is emptied, and says so, because a walk in shares, each with a table of its own, would not have been.
#[test]
fn a_reading_keeps_no_more_cells_than_its_table_has_room_for_and_says_when_it_was_emptied() {
    const MOST: u32 = 1_000;
    let doc = Document::new_blank();
    let mut ctx = eval_ctx();
    let cx = Cx::new(&doc, &mut ctx).with(Allowance { cells: MOST as usize, ..Allowance::of_reading() });
    let addr = CellAddr::direct("FillForegnd");
    for page in 0..MOST {
        cx.keep((SheetRef::Page(page), addr.clone()), &Val::Num(1.0));
    }
    assert_eq!((cx.themed.borrow().len(), cx.fell_short()), (MOST as usize, false));
    cx.keep((SheetRef::Page(MOST), addr), &Val::Num(1.0));
    assert_eq!((cx.themed.borrow().len(), cx.fell_short()), (1, true));
}

/// The cells worked out for the shapes that a walk is past take memory that the shapes after them need: they are let go of between two shapes, and a share that did so says that it fell short.
#[test]
fn a_page_of_any_length_is_worked_out_in_the_memory_of_a_few_shapes() {
    const SHAPES: u32 = 200;
    let doc = unsaved_fills(SHAPES);
    let read = |bytes: u64, shape_by_shape: bool| {
        let mut ctx = eval_ctx();
        let cx = Cx::new(&doc, &mut ctx).with(Allowance { bytes, ..Allowance::of_reading() });
        let coloured = (0..SHAPES).filter(|at| {
            if shape_by_shape {
                cx.next_shape();
            }
            let (sheet, addr) = fill_of(*at);
            cx.colour_at(&sheet, &addr) == Some(Rgba::rgb(1, 2, 3))
        });
        (coloured.count(), cx.own.borrow().stats.bytes_peak, cx.fell_short())
    };
    let (coloured, held, short) = read(u64::MAX, false);
    assert_eq!((coloured, short), (SHAPES as usize, false), "with room for all of them");
    let few = held / 10;
    let (coloured, _, short) = read(few, false);
    assert!(coloured < SHAPES as usize / 5 && short, "{coloured} shapes are worked out in {few} bytes when nothing is let go of");
    let (coloured, peak, short) = read(few, true);
    assert_eq!((coloured, short), (SHAPES as usize, true), "every shape, in {few} bytes");
    assert!(peak <= few, "{peak} bytes at once");
}
