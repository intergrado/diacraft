//! The index of a page of many instances of a few group masters, held to the walk of the whole page as `tests.rs` holds the index of any page: what the instances of one structure have alike is held
//! once, and the readers of a cell, the cells an edit reaches and the document after a commit are those of a walk that asks every instance.

use diacraft_doc::{Document, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use proptest::prelude::*;

use super::{Reader, Rng, graph_matches_the_walk, reached_by_index, reached_by_walk, run, written_pins};
use crate::propagate::changes::changes_between;
use crate::propagate::index::ReaderIndex;

/// The masters, each a group of the shapes 1 to 5: 1 holds 2, 3 and 5, and 3 holds 4.
const FIGURES: std::ops::Range<u32> = 10..13;

/// A formula for a shape of a master, `other` being another shape of it: references that the structure of an instance answers (a shape of the master, the page's sheet, the document's), and those it
/// does not (a row's number, a name, a shape the master does not hold, a call, a letter outside ASCII).
fn master_formula(rng: &mut Rng) -> String {
    let (a, b) = (1 + rng.below(5), 1 + rng.below(5));
    match rng.below(24) {
        0 | 1 => format!("Sheet.{a}!Width*0.5"),
        2 => format!("Sheet.{a}!User.A+Sheet.{b}!User.a"),
        3 => format!("Sheet.{a}!Geometry1.X2+Sheet.{b}!Height"),
        4 => format!("PAR(PNT(Sheet.{a}!Width,0))"),
        5 => format!("LOCTOPAR(PNT(1,2),Sheet.{a}!PinX,Sheet.{b}!PinX)"),
        6 => "LOC(PNT(1,2))".into(),
        7 => format!("TEXTHEIGHT(Sheet.{a}!TheText)"),
        8 => "TEXTWIDTH(TheText)+ThePage!PageWidth".into(),
        9 => format!("SEGMENTCOUNT(Sheet.{a}!Geometry1.Path)"),
        10 => "ThePage!User.Step*2".into(),
        11 => "TheDoc!User.Count+1".into(),
        12 => format!("GETVAL(Sheet.{a}!PinX)+Sheet.{b}!Width"),
        13 => format!("HASCATEGORY(\"Box\")+Sheet.{a}!HASCATEGORY(\"Box\")"),
        14 => format!("Sheet.{a}!Connections.X1"),
        15 => format!("Sheet.{a}!Controls.Y2+Sheet.{b}!Width"),
        16 => "Sheet.77!Width".into(),
        17 => "Box3!Width".into(),
        18 => "LISTMEMBERCOUNT()".into(),
        19 => format!("SHEETREF()!Width+Sheet.{a}!Width"),
        20 => format!("Sheet.{a}!User.\u{c9}t\u{e9}"),
        21 => "Width*0.5+User.A".into(),
        22 => "Pages[Other]!PageWidth".into(),
        _ => format!("Sheet.{a}!Prop.Name"),
    }
}

fn master_shape(rng: &mut Rng, id: u32) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id).cell("Width", "2").cell("Height", "1");
    for name in ["PinX", "LocPinX", "LocPinY", "Angle", "TxtPinX"] {
        if rng.below(2) == 0 {
            shape = shape.formula(name, &master_formula(rng), "1");
        }
    }
    for row in ["A", "B"] {
        if rng.below(2) == 0 {
            shape = shape.row_formula("User", None, RowKey::name(row), "Value", &master_formula(rng), "1");
        }
    }
    if rng.below(2) == 0 {
        shape = shape.row_formula("Geometry", Some(0), RowKey::Ix(2), "X", &master_formula(rng), "1");
    }
    shape
}

/// An instance of a master of [`FIGURES`]: whole, or with a member less, deleted, twice or in another place, with cells of its own now and then, and now and then with an instance of another in it.
fn instance(rng: &mut Rng, ids: &mut std::ops::RangeFrom<u32>, depth: usize) -> ShapeBuilder {
    let mut next = || ids.next().expect("an ID");
    let id = next();
    let mut top = ShapeBuilder::new(id).group().master(FIGURES.start + u32::try_from(rng.below(FIGURES.len())).expect("a master")).cell("PinX", "3");
    let own = |rng: &mut Rng, mut shape: ShapeBuilder| {
        if rng.below(3) == 0 {
            shape = shape.cell("Width", "4");
        }
        if rng.below(6) == 0 {
            shape = shape.formula("LocPinX", &master_formula(rng), "1");
        }
        if rng.below(6) == 0 {
            shape = shape.row_cell("User", None, RowKey::name("a"), "Value", "5");
        }
        if rng.below(8) == 0 {
            shape = shape.row_cell("Control", None, RowKey::name("Y2"), "X", "5");
        }
        if rng.below(10) == 0 {
            shape = shape.named(&format!("Box{}", 1 + rng.below(5)), &format!("Box{}", 1 + rng.below(5)));
        }
        shape
    };
    top = own(rng, top);
    let mut members: Vec<u32> = vec![2, 3, 5];
    match rng.below(8) {
        0 => drop(members.pop()),
        1 => members.swap(0, 2),
        2 => members.push(2),
        _ => {}
    }
    for stands_for in members {
        let mut member = ShapeBuilder::new(next()).master_shape(stands_for);
        if stands_for == 3 {
            let below = ShapeBuilder::new(next()).master_shape(4);
            member = member.group().child(own(rng, below));
        }
        if rng.below(12) == 0 {
            member = member.deleted();
        }
        top = top.child(own(rng, member));
    }
    if depth == 0 && rng.below(6) == 0 {
        top = top.child(instance(rng, ids, 1));
    }
    top
}

/// A page of instances, most of them whole, some in a group of their own, with a second page.
fn generate(rng: &mut Rng, shapes: u32) -> Document {
    let mut docs = DocBuilder::new();
    for id in FIGURES {
        let [one, two, three, four, five] = [1, 2, 3, 4, 5].map(|n| master_shape(rng, n));
        let figure = one.group().child(two).child(three.group().child(four)).child(five);
        docs = docs.master(id, MasterBuilder::new().name(&format!("Figure {id}")).shape(figure));
    }
    let mut page = PageBuilder::new();
    let mut ids = 1..;
    for _ in 0..2 + shapes / 3 {
        page = page.shape(match rng.below(8) {
            0 => {
                let group = ShapeBuilder::new(ids.next().expect("an ID")).group().cell("PinX", "1");
                group.child(instance(rng, &mut ids, 0)).child(instance(rng, &mut ids, 0))
            }
            1 => ShapeBuilder::new(ids.next().expect("an ID")).cell("PinX", "1").formula("Width", &super::formula(rng, shapes), "1"),
            _ => instance(rng, &mut ids, 0),
        });
    }
    docs.page(1, page).page(2, PageBuilder::new().name("Other")).build()
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 1_000, max_shrink_iters: 0, failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))), ..ProptestConfig::default() })]

    #[test]
    fn the_index_of_a_page_of_instances_is_the_walk_of_the_whole_page(seed in any::<u64>(), shapes in 2u32..28, steps in 1usize..10) {
        if let Err(why) = run(seed, shapes, steps, generate) {
            prop_assert!(false, "seed {seed}, {shapes} shapes, {steps} steps: {why}");
        }
    }
}

/// A page of `n` instances of one figure whose members read each other, the group, the page's sheet and the document's.
fn alike(n: u32) -> Document {
    let member = |id: u32, other: u32| {
        ShapeBuilder::new(id)
            .formula("Width", &format!("Sheet.{other}!Width*0.5"), "1")
            .formula("Height", "Sheet.1!Height+ThePage!PageScale", "1")
            .formula("TxtPinX", "TheDoc!User.Count", "1")
    };
    let figure = ShapeBuilder::new(1).group().cell("Width", "2").cell("Height", "1").child(member(2, 1)).child(member(3, 2));
    let mut page = PageBuilder::new().cell("PageScale", "1");
    for id in (0..n).map(|k| 3 * k + 1) {
        let of = |k: u32| ShapeBuilder::new(id + k).master_shape(k + 1);
        page = page.shape(ShapeBuilder::new(id).group().master(10).cell("PinX", "1").child(of(1)).child(of(2)));
    }
    DocBuilder::new().master(10, MasterBuilder::new().name("Figure").shape(figure)).page(1, page).build()
}

/// What the graph is charged grows by the place of an instance and by none of its readers.
#[test]
fn instances_alike_are_charged_a_place_each_and_their_readers_once() {
    let charged = |n: u32| {
        let mut index = ReaderIndex::new();
        graph_matches_the_walk(&mut index, &alike(n)).unwrap();
        assert_eq!(index.graph_of(1).unwrap().instances_and_patterns(), (n as usize, 1));
        index.held_bytes()
    };
    let (one, many) = (charged(1), charged(101));
    // Each path is one number.
    assert_eq!(many - one, 100 * (crate::rules::INSTANCE_BYTES + 4));
}

/// A cell of the page's sheet reaches its readers in every instance, in the order of the page, and a cell of one instance those of that instance alone.
#[test]
fn a_cell_of_the_page_reaches_every_instance_and_a_cell_of_an_instance_reaches_itself() {
    let doc = alike(4);
    let mut index = ReaderIndex::new();
    graph_matches_the_walk(&mut index, &doc).unwrap();
    let place = |name: &str| (None, None, diacraft_doc::CellName::new(name));
    let paths = |readers: Vec<Reader>| -> Vec<Vec<u32>> {
        let path = |sheet| match sheet {
            SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path }) => path,
            other => panic!("{other:?}"),
        };
        readers.into_iter().map(|(sheet, _)| path(sheet)).collect()
    };
    let graph = index.graph_of(1).unwrap();
    let every: Vec<Vec<u32>> = (0..4).flat_map(|at| [vec![at, 0], vec![at, 1]]).collect();
    assert_eq!(paths(graph.readers_of(&(SheetRef::Page(1), place("PageScale")))), every);
    let third = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![2] });
    assert_eq!(paths(graph.readers_of(&(third.clone(), place("Height")))), [[2, 0], [2, 1]]);
    assert_eq!(paths(graph.readers_of(&(third, place("Width")))), [[2, 0]]);
    let moved = written_pins(&doc, 4, "9");
    let changes = changes_between(&doc, &moved, 1);
    assert_eq!(reached_by_index(&mut index, &moved, &changes, 3), reached_by_walk(&moved, &changes, 3));
}

/// A deleted-member marker is no shape: the formulas it holds read nothing, in a group added at the end of the page as in one a walk of the page meets.
#[test]
fn a_deleted_member_of_a_group_added_at_the_end_of_the_page_reads_nothing() {
    let group = |id: u32| {
        let marker = ShapeBuilder::new(id + 1).master_shape(2).formula("LocPinX", "Sheet.1!Width*2", "1").deleted();
        ShapeBuilder::new(id).group().master(10).child(marker).child(ShapeBuilder::new(id + 2).master_shape(3))
    };
    let page = |ids: &[u32]| ids.iter().fold(PageBuilder::new(), |page, id| page.shape(group(*id)));
    let doc = |ids: &[u32]| {
        let figure = ShapeBuilder::new(1).group().cell("Width", "2").child(ShapeBuilder::new(2)).child(ShapeBuilder::new(3));
        DocBuilder::new().master(10, MasterBuilder::new().name("Figure").shape(figure)).page(1, page(ids)).build()
    };
    let mut index = ReaderIndex::new();
    let before = doc(&[1]);
    graph_matches_the_walk(&mut index, &before).unwrap();
    let mut after = before.clone();
    let added = doc(&[11]).page(1).and_then(|page| page.shapes.get(0)).cloned().expect("a group");
    std::sync::Arc::make_mut(after.pages.get_mut(0).expect("a page")).shapes.push(added);
    let appended = crate::tally::get(&crate::tally::APPENDED);
    graph_matches_the_walk(&mut index, &after).unwrap();
    assert_eq!(crate::tally::get(&crate::tally::APPENDED), appended + 1, "the graph was put right, not made again");
}

/// A page of instances of a master whose formulas read their own shapes alone holds an empty graph, as a page of shapes with no formula does.
#[test]
fn instances_of_a_master_that_reads_nothing_are_charged_nothing() {
    let figure = ShapeBuilder::new(1).group().cell("Width", "2").child(ShapeBuilder::new(2).formula("LocPinX", "Width*0.5", "1"));
    let page = (0..50_u32).fold(PageBuilder::new(), |page, k| {
        page.shape(ShapeBuilder::new(2 * k + 1).group().master(10).child(ShapeBuilder::new(2 * k + 2).master_shape(2)))
    });
    let doc = DocBuilder::new().master(10, MasterBuilder::new().name("Figure").shape(figure)).page(1, page).build();
    let mut index = ReaderIndex::new();
    graph_matches_the_walk(&mut index, &doc).unwrap();
    assert_eq!(index.held_bytes(), 0);
}

/// A shape of a master is not the instance that stands in the same place on the page: a cell of it is read by no member of the instance.
#[test]
fn a_cell_of_a_masters_shape_is_not_read_as_that_of_the_instance_in_its_place() {
    let mut index = ReaderIndex::new();
    graph_matches_the_walk(&mut index, &alike(2)).unwrap();
    let readers = |owner: Owner| {
        let height = (None, None, diacraft_doc::CellName::new("Height"));
        index.graph_of(1).unwrap().readers_of(&(SheetRef::Shape(ShapeRef { owner, path: vec![0] }), height)).len()
    };
    assert_eq!((readers(Owner::Page(1)), readers(Owner::Master(10))), (2, 0));
}

/// The paths of readers that stand deep in groups are charged with them: an instance 190 groups deep, whose two members read a cell of its own and a cell of the page's sheet.
#[test]
fn the_readers_of_a_cell_are_charged_for_paths_as_long_as_they_are() {
    const DEEP: u32 = 190;
    let flat = alike(1);
    let mut doc = flat.clone();
    let page = std::sync::Arc::make_mut(doc.pages.get_mut(0).expect("a page"));
    let mut shape = page.shapes.get(0).cloned().expect("an instance");
    for id in 100..100 + DEEP {
        let mut group = diacraft_doc::Shape::new(id);
        group.kind = diacraft_doc::ShapeType::Group;
        group.children.push(shape);
        shape = std::sync::Arc::new(group);
    }
    *page.shapes.get_mut(0).expect("a shape") = shape;
    let charge = |doc: &Document, depth: usize| {
        let mut index = ReaderIndex::new();
        graph_matches_the_walk(&mut index, doc).unwrap();
        let graph = index.graph_of(1).unwrap();
        let own = SheetRef::Shape(ShapeRef { owner: Owner::Page(1), path: vec![0; depth] });
        let place = |name: &str| (None, None, diacraft_doc::CellName::new(name));
        [(own, place("Height")), (SheetRef::Page(1), place("PageScale"))].map(|key| {
            assert_eq!(graph.readers_of(&key).len(), 2);
            graph.list_charge(&key)
        })
    };
    // A member of the instance on the page itself has a path of two numbers.
    let readers = |numbers: u64| 2 * (crate::rules::READING_BYTES + 4 * numbers);
    assert_eq!(charge(&flat, 1), [readers(2); 2]);
    assert_eq!(charge(&doc, 1 + DEEP as usize), [readers(2 + u64::from(DEEP)); 2]);
}
