use super::super::super::styles::pages::*;
use crate::write::splice::styles::backgrounds::NewMaster;

#[test]
fn a_plan_says_where_the_edit_goes_and_a_split_names_its_copies() {
    let split = Split { master: "Default_2".into(), display: "Default 2".into(), layout: "PM2".into() };
    let plan =
        PagePlan { scan_page: Some(1), made_page: 1, master: "Default".into(), layout: "PM1".into(), split: Some(split.clone()), ops: Vec::new() };
    assert_eq!(plan.split.as_ref(), Some(&split));
    assert_eq!(refuse("x"), WriteError::Unsupported("x"));
}

fn named(name: &str) -> ScanPage {
    ScanPage { name: Some(name.to_owned()), display: Some(name.to_owned()), ..ScanPage::default() }
}

/// The copy of a master page is named for the lowest number from 2 that no master page has after its name, each copy goes on from the one before, and the layout of
/// each is the next free name in its prefix.
#[test]
fn the_name_of_a_copy_of_a_master_page_is_the_lowest_number_from_2_in_no_name_and_each_copy_goes_on() {
    let mut scan = super::super::super::super::markup::scan::Scan::default();
    for name in ["Default", "Default_2", "Default_4", "Other_3"] {
        scan.pages.push(named(name));
    }
    let mut work = WriteWork::default();
    let mut namer = Namer::of(&scan, &mut work).unwrap();
    assert_eq!(work.master_name_tries, 4, "each name looked at once");
    let master = named("Default");
    let first = namer.copy("Default", &master, &mut work).unwrap();
    assert_eq!((first.master.as_str(), first.display.as_str()), ("Default_3", "Default 3"));
    let second = namer.copy("Default", &master, &mut work).unwrap();
    assert_eq!((second.master.as_str(), second.display.as_str()), ("Default_5", "Default 5"), "4 is in use, and the cursor goes on from 3");
    assert_ne!(first.layout, second.layout);
    assert!(first.layout.starts_with("PM") && second.layout.starts_with("PM"));
    // Another master page's copies are numbered apart, from 2 again, and a display name that is none is the name.
    let other = namer.copy("Other", &ScanPage { name: Some("Other".into()), ..ScanPage::default() }, &mut work).unwrap();
    assert_eq!((other.master.as_str(), other.display.as_str()), ("Other_2", "Other 2"));
    // A copy whose name a master page already has, under no number the names found hold, is refused.
    let mut scan = super::super::super::super::markup::scan::Scan::default();
    scan.pages.push(named("Default"));
    let mut namer = Namer::of(&scan, &mut work).unwrap();
    namer.taken.insert("Default_2".to_owned());
    assert!(matches!(namer.copy("Default", &named("Default"), &mut work), Err(WriteError::Unsupported(w)) if w.contains("repeat")));
}

/// A master page that the plan of the background pages makes, on the layout `layout`.
fn made(name: &str, layout: &str, before: Option<usize>) -> NewMaster {
    NewMaster {
        name: name.to_owned(),
        display: None,
        layout: layout.to_owned(),
        style: None,
        own_style: false,
        page_at: None,
        contents: None,
        kept: diacraft_doc::Kept::default(),
        before,
    }
}

/// The plan of a page that leaves `master` for a copy of it.
fn copied(master: &str, copy: &str) -> PagePlan {
    let split = Split { master: copy.into(), display: copy.into(), layout: "PM9".into() };
    PagePlan { scan_page: None, made_page: 0, master: master.into(), layout: "PM1".into(), split: Some(split), ops: Vec::new() }
}

/// A copy of a master page takes no name that the plan of the background pages gave one of its own.
#[test]
fn a_copy_of_a_master_page_has_no_name_that_the_plan_of_the_background_pages_took() {
    let mut scan = super::super::super::super::markup::scan::Scan::default();
    scan.pages.push(named("Default"));
    let mut work = WriteWork::default();
    let mut namer = Namer::of(&scan, &mut work).unwrap();
    let masters = vec![made("Default_2", "PM2", None), made("Plan", "PM2", None), made("Default_4", "PM3", None)];
    namer.take_those_of(&BackPlan { masters, ..BackPlan::default() });
    let names = [(); 2].map(|()| namer.copy("Default", &named("Default"), &mut work).unwrap().master);
    assert_eq!(names, ["Default_3", "Default_5"]);
}

/// The place of each master page after a save is the one that its name has in the order of the part made, whatever is put in and taken out: copies after some of them, new ones before others and at the end.
#[test]
fn the_place_of_a_master_page_after_a_save_is_that_of_its_name_in_the_order_of_the_part_made() {
    let mut scan = super::super::super::super::markup::scan::Scan::default();
    for name in ["A", "B", "C", "D"] {
        scan.pages.push(named(name));
    }
    let bit = |set: usize, at: usize| set & (1 << at) != 0;
    let names = ["A", "B", "C", "D"];
    let mut moved = 0;
    for case in 0..1usize << 13 {
        // Four bits for the master pages that are copied, four for those taken out and five for the places that a new one is put before, the last of them the end.
        let plans: Vec<PagePlan> = (0..4).filter(|at| bit(case, *at)).map(|at| copied(names[at], &format!("{}_2", names[at]))).collect();
        let (unnamed, removed): (Vec<usize>, Vec<usize>) = (0..4).filter(|at| bit(case >> 4, *at)).partition(|at| at % 2 == 0);
        let put = (0..5).filter(|at| bit(case >> 8, *at)).map(|at| made(&format!("new {at}"), "PM1", Some(at).filter(|at| *at < 4)));
        let back = BackPlan { masters: put.collect(), removed, ..BackPlan::default() };
        let unnamed: Vec<(usize, String)> = unnamed.into_iter().map(|at| (at, names[at].to_owned())).collect();
        let mut work = WriteWork::default();
        let order = master_order(&scan, &back, &plans, &unnamed, &mut work).unwrap();
        let gone: Vec<usize> = back.removed.iter().copied().chain(unnamed.iter().map(|(at, _)| *at)).collect();
        let plan = PagesPlan { plans, unnamed_masters: unnamed, back: std::sync::Arc::new(back), ..PagesPlan::default() };
        let places = master_places(&plan, &scan.pages, &mut work).unwrap();
        for at in (0..4).filter(|at| !gone.contains(at)) {
            let place = if places.is_empty() { at } else { places[at] };
            assert_eq!(order.get(place).map(String::as_str), Some(names[at]), "case {case}: {order:?} {places:?}");
            moved += usize::from(place != at);
        }
    }
    assert!(moved > 10_000, "{moved}");
}

/// The layouts that no page's change is written into: those of the background pages in the file, those the plan gives to a master page, and those of the master pages it puts a page on.
#[test]
fn a_layout_that_the_plan_of_the_background_pages_gives_away_is_edited_under_no_page() {
    let mut styles = super::super::super::super::markup::scan::Scan::default();
    let (mut masters, mut by_name) = (Vec::new(), HashMap::new());
    let of_file = [("Default", "PM1", None), ("Back", "PM2", Some(2)), ("Wide", "PM3", None), ("Tall", "PM4", None), ("Free", "PM5", None)];
    for (at, (name, layout, page)) in of_file.into_iter().enumerate() {
        styles.pages.push(ScanPage { layout: Some(layout.to_owned()), ..named(name) });
        masters.push(MasterInfo { name: name.to_owned(), layout: Some(layout.to_owned()), page, ..MasterInfo::default() });
        by_name.insert(name, at);
    }
    let of = |back: &BackPlan| {
        let mut layouts: Vec<String> = backing_layouts(&masters, back, (&styles, &by_name)).into_iter().map(str::to_owned).collect();
        layouts.sort();
        layouts
    };
    assert_eq!(of(&BackPlan::default()), ["PM2"]);
    assert_eq!(of(&BackPlan { masters: vec![made("New", "PM1", None)], ..BackPlan::default() }), ["PM1", "PM2"]);
    assert_eq!(of(&BackPlan { relayout: vec![(1, "PM3".to_owned())], ..BackPlan::default() }), ["PM2", "PM3"]);
    assert_eq!(of(&BackPlan { pages: vec![(0, "Tall".to_owned())], ..BackPlan::default() }), ["PM2", "PM4"]);
    assert_eq!(of(&BackPlan { added: HashMap::from([(3, "Default".to_owned())]), ..BackPlan::default() }), ["PM1", "PM2"]);
}

/// The layout cells of two pages make one key when each cell is the same number in the same unit, and two when one is another number, another unit or missing; a cell with
/// a formula counts as its value, and one with no value has no key.
#[test]
fn two_pages_have_one_layout_key_only_when_their_seven_cells_are_the_same() {
    use diacraft_doc::{Cell, CellName, Sheet, Value};
    let sheet = |cells: &[(&str, &str, Option<&str>)]| {
        let mut s = Sheet::default();
        for (name, value, unit) in cells {
            let mut cell = Cell::constant(Value::from_text(value));
            if let Some(unit) = unit {
                cell = cell.with_unit(unit);
            }
            s.cells.insert(CellName::new(name), cell);
        }
        s
    };
    let base = [("PageWidth", "11", Some("IN")), ("PageHeight", "8.5", Some("IN")), ("PageLeftMargin", "0", Some("IN"))];
    let key = |cells: &[(&str, &str, Option<&str>)]| layout_key(&sheet(cells)).unwrap();
    assert_eq!(key(&base), key(&base));
    assert_ne!(key(&base), key(&[("PageWidth", "12", Some("IN")), base[1], base[2]]), "another number");
    assert_ne!(key(&base), key(&[("PageWidth", "11", Some("CM")), base[1], base[2]]), "another unit");
    assert_ne!(key(&base), key(&[base[0], base[1]]), "a margin missing");
    assert_ne!(key(&base), key(&[base[0], base[1], ("PageRightMargin", "0", Some("IN"))]), "another cell");
    assert_eq!(key(&base), key(&[base[2], base[0], base[1]]), "the cells are taken in the order of the layout, whatever order they were put in");
    // A cell that is not a layout cell is no part of the key.
    assert_eq!(key(&base), key(&[base[0], base[1], base[2], ("DrawingScale", "5", None)]));
    let mut formula = sheet(&base);
    formula.cells.insert(CellName::new("PageWidth"), Cell::read(Some("1+10"), Some("11"), Some("IN"), None, &mut 100));
    assert_eq!(
        layout_key(&formula).unwrap(),
        key(&base),
        "a formula counts as what it came to: the page's entry in DiaCraft's data holds the formula"
    );
    formula.cells.insert(CellName::new("PageWidth"), Cell::read(Some("1+10"), None, Some("IN"), None, &mut 100));
    assert!(layout_key(&formula).is_err(), "a cell with no value has none a layout can say");
}
