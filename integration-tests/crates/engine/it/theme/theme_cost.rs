//! What the theme commands cost on a large page: the page of `edit_cost.rs`, 500 rectangles and 300 glued connectors.
//!
//! The cost is counted (`diacraft_calc::work`: the commits a command makes and the steps they take), not timed: a time moves with the load on the
//! machine. **What the fixture lacks** (so the numbers are not claimed for it): its shapes follow no style before the first application, it holds no
//! groups, no master whose shapes hold theme formulas and no number cached under one, so the recalculation writes nothing. A theme asks for the whole
//! page to be worked out (`theme/apply.rs`: what `THEMEVAL` reads of the sheet's cells is not followed), once, with the cells of the masters its shapes
//! use, in the drawing now and as the command found it: a master's cell the theme changed is worked out, and an instance is given a cell it
//! inherits only where the theme changed it); the first application also links every shape (three families each) and so copies each shape once, and the
//! next ones change the page's seven cells.

use diacraft_calc::{Budget, CellAddress, EvalCtx, EvalOptions, Evaluator, OperandMode, Scope, commit_in};
use diacraft_doc::{CellAddr, Document, Owner, RowKey, Shape, ShapeRef, SheetRef, Value as CellValue};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::draw::shapes::edit_cost::{CONNECTORS, big_page, steps_of_the_whole_page};
use crate::{check_session, run};

/// Runs a command and gives its answer, the commits the recalculation made for it and the steps they took.
fn counted(s: &mut Session, id: &str, params: Value) -> (Value, u64, u64) {
    diacraft_calc::work::reset();
    let answer = run(s, id, params);
    (answer, diacraft_calc::work::commits(), diacraft_calc::work::steps())
}

/// The steps the recalculation of every sheet of the drawing takes once the page holds no shape: the document's, the styles', the masters' and the page's
/// own, each worked out by an evaluator that has worked nothing else out. At least the steps of the cells of the masters the page's shapes use, which a
/// theme works out twice: in the drawing now (a step for each and its working out, after the page's) and as the command found it (by an evaluator of its own).
fn steps_of_the_rest(s: &Session) -> u64 {
    let mut copy = s.document().unwrap().clone();
    let page = std::sync::Arc::make_mut(copy.pages.get_mut(0).unwrap());
    page.shapes = Default::default();
    page.connects = Default::default();
    let report = commit_in(&mut copy, &Budget::default(), EvalOptions::default(), Scope::Document);
    assert!(!report.budget_exhausted, "{report:?}");
    report.stats.steps
}

#[test]
fn the_theme_commands_on_a_page_of_500_shapes_and_300_connectors() {
    let mut s = big_page();
    assert_eq!(s.document().unwrap().page(1).unwrap().shapes.len(), 500 + CONNECTORS);
    let page = steps_of_the_whole_page(&s);
    let rest = steps_of_the_rest(&s);
    // The page once, and the masters' cells twice: a step and a working out each in the drawing, and a working out in the drawing as it was found. And the words of each connector, whose block is
    // as large as they are, are measured again: 20 steps more for a theme, and 40 where it is taken off.
    let whole = page + 3 * rest + 41 * u64::try_from(CONNECTORS).unwrap();
    // The first theme links the three families of each of the 800 shapes, writes the page's cells, and works the page out once.
    let (r, commits, steps) = counted(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!(r["shapes_linked"], 3 * (500 + CONNECTORS), "{r}");
    eprintln!(
        "the first theme.apply on 800 shapes: {commits} commit of {steps} steps; the whole page is {page} steps, the rest of the drawing {rest}"
    );
    assert_eq!(commits, 1, "the page is worked out once");
    assert!(steps <= whole, "{steps} steps against {whole} for the page as it was and its masters twice: a theme works them out and no more");
    // The same theme again finds nothing to do, and works out nothing.
    let (r, commits, steps) = counted(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert_eq!((r["changed_pages"].clone(), commits, steps), (json!([]), 0, 0), "{r}");
    // Another theme, a variant and no theme each change the page's seven cells and work the page out once.
    for (id, params) in [
        ("theme.apply", json!({"theme": "cinderglow", "variant": 1})),
        ("theme.variant", json!({"variant": 3})),
        ("theme.variant", json!({"colors": 0})),
        ("theme.apply", json!({"theme": "none"})),
    ] {
        let (r, commits, steps) = counted(&mut s, id, params.clone());
        assert_eq!(r["shapes_linked"], 0, "{id} {params}: the shapes follow already");
        assert_eq!(commits, 1, "{id} {params}");
        assert!(steps <= whole, "{id} {params}: {steps} steps against {whole}");
    }
    assert_eq!(check_session(&s), Ok(()));
}

/// The steps that a reader of a page spends on what a picture asks the theme of each shape (every cell the `Theme` style leaves to it), with the answers kept by look as a frame keeps them.
fn steps_of_a_picture(doc: &Document) -> u64 {
    let style = doc.styles.iter().find(|style| style.name_u.as_deref() == Some("Theme")).expect("the Theme style");
    let mut cells: Vec<CellAddr> = style
        .sheet
        .cells
        .iter()
        .filter(|(_, cell)| cell.value.as_ref().is_some_and(CellValue::is_themed))
        .map(|(name, _)| CellAddr::direct(name.as_str()))
        .collect();
    cells.extend(["Color", "Font"].map(|cell| CellAddr::in_row("Character", None, RowKey::Ix(0), cell)));
    let mut ctx = EvalCtx::new(EvalOptions { operands: OperandMode::Cached, ..EvalOptions::default() }, Budget::with_steps(u64::MAX));
    let mut evaluator = Evaluator::new(doc, &mut ctx);
    let shapes = doc.page(1).expect("the page").shapes.len();
    for at in 0..shapes {
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), u32::try_from(at).expect("a page of thousands")));
        for cell in &cells {
            // A cell that a master holds itself asks no theme.
            drop(evaluator.theme_answer(&CellAddress::new(sheet.clone(), cell.clone())));
        }
    }
    ctx.stats.steps
}

/// The colour of words is asked of the look and then of each shape's fill and, where it decides, of its text block. A theme of another program, whose
/// lists have the last word, is what a page cost with no such question.
#[test]
fn the_colour_of_words_that_read_costs_a_page_of_ten_thousand_shapes_a_third_more_at_most() {
    const SHAPES: u32 = 10_000;
    let mut worst: f64 = 0.0;
    // A Process has dark words on a pale fill, a Document white words on a dark one, which asks for the text block, and a gradient asks for its stops.
    for (master, variant) in [("process", 0), ("document", 0), ("process", 1), ("decision", 1)] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        run(&mut s, "theme.apply", json!({"theme": "fernwood", "variant": variant}));
        run(&mut s, "shape.drop", json!({"master": master, "stencil": "flowchart", "page": 1, "x": 2.0, "y": 2.0}));
        let mut ours = s.document().expect("a drawing").clone();
        let page = std::sync::Arc::make_mut(ours.pages.get_mut(0).expect("the page"));
        let dropped = (**page.shapes.get(0).expect("the shape dropped")).clone();
        for id in 1..SHAPES {
            page.shapes.push(std::sync::Arc::new(Shape { id: dropped.id + id, ..dropped.clone() }));
        }
        let another = of_another_program(&ours);
        let (with, without) = (steps_of_a_picture(&ours), steps_of_a_picture(&another));
        let ratio = with as f64 / without as f64;
        eprintln!("10,000 of {master} in variant {variant}: {with} steps, {without} with the lists' own words, {ratio:.3} times");
        worst = worst.max(ratio);
    }
    assert!(worst <= 1.3, "{worst:.3} times the steps");
}

/// The theme's part of `doc` as another program's: the same lists under another GUID.
fn of_another_program(doc: &Document) -> Document {
    let mut another = doc.clone();
    let theme = another.themes.get_mut(0).expect("the theme's part");
    let bytes = String::from_utf8(theme.bytes.to_vec()).expect("the part is XML").replace("{D1AC4AF7-", "{11111111-");
    *theme = std::sync::Arc::new(diacraft_vsdx::read_theme_part(&theme.part, bytes.as_bytes()));
    another
}

/// A page of `count` copies of a 3-D icon with a word typed on it: a group of members that each paint a part of its box.
fn icons_with_words(count: u32) -> Document {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "theme.apply", json!({"theme": "fernwood"}));
    let dropped = run(
        &mut s,
        "shape.drop",
        json!({"master": "workflow-departments-3d.payroll", "stencil": "workflow-departments-3d", "page": 1, "x": 2.0, "y": 2.0}),
    );
    run(&mut s, "shape.set_text", json!({"id": dropped["id"], "text": "Word"}));
    let mut doc = s.document().expect("a drawing").clone();
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).expect("the page"));
    let icon = (**page.shapes.get(0).expect("the icon dropped")).clone();
    for n in 1..count {
        page.shapes.push(std::sync::Arc::new(Shape { id: icon.id + n * 100, ..icon.clone() }));
    }
    doc
}

/// Draws the first page of `doc` small, as a window that keeps its answers in `kept` does.
fn drawn_small(doc: &std::sync::Arc<Document>, kept: Option<&std::sync::Arc<diacraft_render::WorkedCache>>) {
    let mut renderer = crate::support::untimed::renderer();
    renderer.set_worked_cache(kept.cloned());
    let view = diacraft_render::View::fit_page(doc, 1, 20.0).expect("the page has a size");
    assert!(!renderer.render(doc, 1, &view).rgba_premul.is_empty());
}

/// The words of a group go by what its members paint under them, so a picture reads the members near the words twice: once to draw them and once for the words. A window reads
/// them for the words once, and not again until the drawing changes.
#[test]
fn the_words_of_a_page_of_a_thousand_groups_cost_their_members_read_once_more_and_the_next_frame_nothing() {
    let ours = std::sync::Arc::new(icons_with_words(1_000));
    let another = std::sync::Arc::new(of_another_program(&ours));
    let rows = |doc: &std::sync::Arc<Document>, kept: Option<&std::sync::Arc<diacraft_render::WorkedCache>>| {
        diacraft_doc::work::reset();
        drawn_small(doc, kept);
        diacraft_doc::work::rows_merged()
    };
    let (with, without) = (rows(&ours, None), rows(&another, None));
    let ratio = with as f64 / without as f64;
    eprintln!("1,000 groups: {with} rows read, {without} with the words left black, {ratio:.3} times");
    assert!(with > without, "the members are looked at");
    assert!(ratio <= 2.0, "{ratio:.3} times the rows");
    let kept = diacraft_render::WorkedCache::new(std::sync::Arc::clone(&ours));
    assert_eq!(rows(&ours, Some(&kept)), with, "the first frame of a window");
    assert_eq!(rows(&ours, Some(&kept)), without, "the second one finds each colour kept");
    // The cells, on a tenth of the page: their log holds each one that is asked for.
    let cells = |count: u32, another: bool| {
        let doc = icons_with_words(count);
        let doc = std::sync::Arc::new(if another { of_another_program(&doc) } else { doc });
        diacraft_doc::work::cells_looked_up(|| drawn_small(&doc, None)).len()
    };
    let (with, without) = (cells(100, false), cells(100, true));
    let ratio = with as f64 / without as f64;
    eprintln!("100 groups: {with} cells read, {without} with the words left black, {ratio:.3} times");
    assert!(ratio <= 1.6, "{ratio:.3} times the cells");
}

/// A page of 5,000 rectangles, one dropped and the rest copies of it.
fn five_thousand_rectangles() -> Session {
    let mut s = crate::blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0}));
    s.edit("test: 5,000 shapes", |d| {
        let page = std::sync::Arc::make_mut(d.pages.get_mut(0).expect("the page"));
        let dropped = (**page.shapes.get(0).expect("the shape dropped")).clone();
        for id in 1..5_000 {
            page.shapes.push(std::sync::Arc::new(Shape { id: dropped.id + id, ..dropped.clone() }));
        }
        Ok(())
    })
    .unwrap();
    s
}

/// A page of `count` Cubes, one dropped and the rest copies of it: groups that draw a figure of their own, with two members each that are shades of it.
fn cubes(count: u32) -> Session {
    let mut s = crate::blank_session();
    run(&mut s, "shape.drop", json!({"master": "cube", "page": 1, "x": 2.0, "y": 2.0}));
    s.edit("test: a page of cubes", |d| {
        let page = std::sync::Arc::make_mut(d.pages.get_mut(0).expect("the page"));
        let dropped = (**page.shapes.get(0).expect("the cube dropped")).clone();
        for n in 1..count {
            let mut cube = Shape { id: dropped.id + n * 10, ..dropped.clone() };
            for k in 0..cube.children.len() {
                std::sync::Arc::make_mut(cube.children.get_mut(k).expect("a face")).id += n * 10;
            }
            page.shapes.push(std::sync::Arc::new(cube));
        }
        Ok(())
    })
    .unwrap();
    s
}

/// A group that draws a figure of its own is linked as a shape is, and its members' shades are worked out with the page: once, and once more in the drawing as the command found it,
/// since a member is given the shade it inherits only where the theme changed it. One dropped on such a page works out its own shades and not those of the others.
#[test]
fn a_theme_on_a_page_of_1_000_cubes_works_the_page_out_once_and_a_cube_dropped_there_itself_alone() {
    let mut s = cubes(1_000);
    let last = s.document().unwrap().page(1).unwrap().shapes.iter().map(|cube| cube.id).max().unwrap();
    let page = steps_of_the_whole_page(&s);
    // The shades are two cells of each Cube's hundred, so a quarter of the page is more than what they cost.
    let whole = page + page / 4 + 3 * steps_of_the_rest(&s);
    for (id, params) in [
        ("theme.apply", json!({"theme": "tidepool"})),
        ("theme.apply", json!({"theme": "cinderglow", "variant": 1})),
        ("theme.variant", json!({"variant": 3})),
        ("theme.apply", json!({"theme": "none"})),
        ("theme.apply", json!({"theme": "fernwood"})),
    ] {
        let (r, commits, steps) = counted(&mut s, id, params.clone());
        eprintln!("{id} {params} on 1,000 cubes: {commits} commit of {steps} steps; the whole page is {page} steps");
        assert_eq!(commits, 1, "{id} {params}: {r}");
        assert!(steps <= whole, "{id} {params}: {steps} steps against {whole}");
        let fill = run(&mut s, "shape.formatting", json!({"ids": [last]}))["shapes"][0]["fill"].clone();
        assert_eq!(fill == json!("#ffffff"), params["theme"] == "none", "{id} {params}: the last Cube is {fill}");
    }
    let (_, commits, steps) = counted(&mut s, "shape.drop", json!({"master": "cube", "page": 1, "x": 6.0, "y": 6.0}));
    eprintln!("a cube dropped among 1,000: {commits} commits of {steps} steps");
    assert!(steps * 20 < page, "{steps} steps against {page} for the page");
    assert_eq!(check_session(&s), Ok(()));
}

/// A theme looks for new sketch seeds: shapes with none that are not sketched cost no batch of writes and no second working out of the page; sketched ones take one batch.
#[test]
fn new_seeds_cost_a_page_of_5_000_shapes_a_batch_only_where_they_are_sketched() {
    let mut s = five_thousand_rectangles();
    let (r, commits, _) = counted(&mut s, "theme.apply", json!({"theme": "tidepool"}));
    assert!(r.get("seeds_renewed").is_none(), "{r}");
    assert_eq!(commits, 1, "no shape holds a seed and none is sketched: the page is worked out once");

    run(&mut s, "document.sketch", json!({"on": true}));
    let started = std::time::Instant::now();
    let (r, commits, _) = counted(&mut s, "theme.apply", json!({"theme": "cinderglow"}));
    eprintln!("theme.apply that gives 5,000 shapes new seeds took {:?}", started.elapsed());
    assert_eq!(r["seeds_renewed"], 5_000, "{r}");
    assert_eq!(commits, 2, "one batch of seeds, and the page worked out once more");
}

/// Four flowcharts of 250 lanes each take a theme in one step and one working out of the page, and a lane added to one of them works out what it changes.
#[test]
fn a_theme_on_a_page_of_1_000_lanes_works_the_page_out_once() {
    let mut s = crate::blank_session();
    for n in 0..4 {
        run(&mut s, "swimlane.create", json!({"lanes": 250, "x": 1.0, "y": 1_000.0 - 150.0 * f64::from(n), "length": 6.0, "thickness": 0.5}));
    }
    let lane = s.document().unwrap().page(1).unwrap().shapes.iter().map(|lane| lane.id).max().unwrap();
    // What the page takes with a theme on: the theme answers a call of each heading, each edge and each word.
    run(&mut s, "theme.apply", json!({"theme": "plumline"}));
    let page = steps_of_the_whole_page(&s);
    let whole = page + page / 4 + 3 * steps_of_the_rest(&s);
    for (id, params) in [
        ("theme.apply", json!({"theme": "tidepool"})),
        ("theme.apply", json!({"theme": "cinderglow", "variant": 1})),
        ("theme.variant", json!({"variant": 3})),
        ("theme.apply", json!({"theme": "none"})),
        ("theme.apply", json!({"theme": "fernwood"})),
    ] {
        let (r, commits, steps) = counted(&mut s, id, params.clone());
        eprintln!("{id} {params} on 1,000 lanes: {commits} commit of {steps} steps; the whole page is {page} steps");
        assert_eq!(commits, 1, "{id} {params}: {r}");
        assert!(steps <= whole, "{id} {params}: {steps} steps against {whole}");
        let fill = run(&mut s, "shape.formatting", json!({"ids": [lane]}))["shapes"][0]["fill"].clone();
        assert_eq!(fill == json!("#115472"), params["theme"] == "none", "{id} {params}: the last lane is {fill}");
    }
    assert_eq!(check_session(&s), Ok(()));
}
