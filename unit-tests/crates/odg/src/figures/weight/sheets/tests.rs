use super::*;

/// The weight of what `walk` walks.
fn of(walk: impl FnOnce(&mut Weight)) -> u64 {
    let mut weight = Weight::default();
    walk(&mut weight);
    weight.bytes
}

/// A map of `count` cells of a value, whose letters are nine, with names that are no known cell's.
fn cells(count: usize) -> Cells {
    (0..count)
        .map(|at| (CellName::new(&format!("C{at:04}")), Cell { value: Some(diacraft_doc::Value::from_text("123456789")), ..Cell::new() }))
        .collect()
}

/// A map of up to eleven cells has one leaf, and a larger one at the most as many as it has with half of the places of each empty.
#[test]
fn a_map_of_cells_is_weighed_by_its_nodes() {
    let (leaf, inner) = (allocation(LEAF), allocation(LEAF + LINKS));
    assert_eq!([0, 1, 11, 12, 16, 17, 71].map(cells_nodes), [0, leaf, leaf, 2 * leaf + inner, 2 * leaf + inner, 3 * leaf + inner, 12 * leaf + inner]);
    assert_eq!(cells_nodes(83), 14 * leaf + 3 * inner);
    assert!(cells_nodes(usize::MAX) > u64::MAX / 2);
}

/// Each cell has its value, and a name that is no known cell's; a value that two cells share is held once.
#[test]
fn a_cell_is_weighed_with_its_name_and_its_value() {
    let (name, value) = (allocation(COUNTS + 5), allocation(COUNTS + 9));
    assert_eq!(of(|weight| weight.cells(&cells(5))), cells_nodes(5) + 5 * (name + value));
    let shared = Cell { value: Some(diacraft_doc::Value::from_text("123456789")), ..Cell::new() };
    let two: Cells = ["Width", "Height"].into_iter().map(|name| (CellName::new(name), shared.clone())).collect();
    assert_eq!(of(|weight| weight.cells(&two)), cells_nodes(2) + value);
}

/// The order that a reader read the cells in is a list of their names, once for the places that share it.
#[test]
fn the_order_of_the_cells_is_weighed_once() {
    let mut read = Cells::new();
    read.insert_read(CellName::new("Width"), Cell::new());
    let order = read.read_order_list().map_or(0, |names| allocation(COUNTS + 24) + allocation(names.capacity() * size_of::<CellName>()));
    assert!(order > 0);
    assert_eq!(of(|weight| [&read, &read.clone()].into_iter().for_each(|cells| weight.cells(cells))), 2 * cells_nodes(1) + order);
}

/// A formula is held with its text and its tree, once for all the cells that share it, and one that does not parse has no tree.
#[test]
fn a_formula_is_weighed_with_its_tree() {
    let itself = allocation(COUNTS + size_of::<Formula>());
    let parsed = Arc::new(diacraft_formula::parse("Width*0.5"));
    let nodes = parsed.node_count() as u64;
    assert!(nodes >= 3);
    let whole = itself + allocation(COUNTS + 9) + allocation(9) + nodes * FORMULA_NODE_BYTES;
    assert_eq!(of(|weight| [&parsed, &Arc::clone(&parsed)].into_iter().for_each(|formula| weight.formula(formula))), whole);
    let broken = Arc::new(diacraft_formula::parse("Width*("));
    assert_eq!(of(|weight| weight.formula(&broken)), itself + allocation(COUNTS + 7));
}

/// A sheet, a section and a row that two places share are weighed once, with the places of their lists.
#[test]
fn a_sheet_is_weighed_once_with_its_sections_and_rows() {
    let row = Arc::new(Row { cells: cells(1), ..Row::default() });
    let mut section = Section::new("Geometry", Some(0));
    section.rows = vec![Arc::clone(&row), Arc::clone(&row)].into();
    let section = Arc::new(section);
    let sheet = Arc::new(Sheet { sections: vec![Arc::clone(&section)], ..Sheet::default() });
    let of_the_row = allocation(COUNTS + size_of::<Row>()) + of(|weight| weight.cells(&row.cells));
    let of_the_section = allocation(COUNTS + size_of::<Section>()) + allocation(2 * 8) + of_the_row;
    let whole = allocation(COUNTS + size_of::<Sheet>()) + allocation(8) + of_the_section;
    assert_eq!(of(|weight| [&sheet, &Arc::clone(&sheet)].into_iter().for_each(|sheet| weight.sheet(sheet))), whole);
    let other = Arc::new(Sheet { sections: vec![section], ..Sheet::default() });
    assert_eq!(
        of(|weight| [&sheet, &other].into_iter().for_each(|sheet| weight.sheet(sheet))),
        whole + allocation(COUNTS + size_of::<Sheet>()) + allocation(8)
    );
}

/// A long section whose rows have names has the table that finds them.
#[test]
fn a_long_section_of_named_rows_is_weighed_with_its_table() {
    let section = |named: bool| {
        let mut section = Section::new("Property", None);
        let name = named.then(|| Arc::<str>::from("Row"));
        let row = Arc::new(Row { name, ..Row::default() });
        section.rows = vec![row; ROW_SCAN_LIMIT + 1].into();
        of(|weight| weight.section(&Arc::new(section)))
    };
    assert_eq!(section(true) - section(false), allocation(table(ROW_SCAN_LIMIT + 1, ROW_PLACE)) + allocation(COUNTS + 3));
}

/// A list is weighed by its chunks, and one that shares all but the last with another by that one.
#[test]
fn a_list_is_weighed_by_the_chunks_that_it_shares() {
    let list: SharedVec<u64> = (0..130).collect();
    let mut longer = list.clone();
    longer.push(130);
    let each = |weight: &mut Weight, _: &u64| weight.add(8);
    let one = of(|weight| weight.list(&list, each));
    assert!(one >= 130 * (allocation(8) + 9) + 3 * allocation(COUNTS + 24));
    let both = of(|weight| [&list, &longer, &list.clone()].into_iter().for_each(|list| weight.list(list, each)));
    let last = 3 * allocation(8) + allocation(COUNTS + 24) + allocation(longer.chunk_arcs()[2].capacity() * 8);
    assert!((last..last + 2 * allocation(COUNTS + 24 + 8 * 8)).contains(&(both - one)), "{both} {one} {last}");
}
