use super::*;

/// A sheet with one row of the section `User`, as a stand-in's is.
fn with_a_row() -> Sheet {
    let mut sheet = Sheet::default();
    kit::user_row(&mut sheet, "drawio_shape", "x");
    sheet
}

fn bytes(sheet: &Sheet) -> usize {
    cost::sheet(sheet).0
}

fn user(sheet: &Sheet) -> &Arc<Section> {
    sheet.sections.iter().find(|s| s.name.as_str() == "User").unwrap()
}

#[test]
fn sheets_with_no_other_row_share_the_section_and_pay_for_it_once() {
    let mut words = WholeWords::new();
    let (mut one, mut two) = (Sheet::default(), Sheet::default());
    assert_eq!(words.put(&mut one), 0, "the first pays for all it holds");
    let shared = words.put(&mut two);
    assert!(Arc::ptr_eq(user(&one), user(&two)));
    let list = Sheet { sections: vec![Arc::new(Section::new("User", None))], ..Sheet::default() };
    let place = bytes(&list) - cost::section(0);
    assert!(bytes(&two) - shared >= place, "the second pays for its list of sections still");
    assert!(shared >= cost::section(1) + cost::row(&words.row).0, "and for neither the section nor its row");
}

#[test]
fn a_sheet_with_rows_of_its_own_shares_the_row() {
    let mut words = WholeWords::new();
    let (mut one, mut two, mut three) = (with_a_row(), with_a_row(), Sheet::default());
    assert_eq!(words.put(&mut one), 0);
    assert_eq!(words.put(&mut two), cost::row(&words.row).0);
    for sheet in [&one, &two] {
        let rows: Vec<_> = user(sheet).rows.iter().collect();
        assert_eq!(rows.len(), 2);
        assert!(Arc::ptr_eq(rows[1], &words.row), "behind the shape's own row");
    }
    // The first shape with the section alone pays for the section and not again for the row in it.
    assert_eq!(words.put(&mut three), cost::row(&words.row).0);
}

#[test]
fn the_row_holds_the_number_one_under_the_name_the_renderer_reads() {
    let mut sheet = Sheet::default();
    WholeWords::new().put(&mut sheet);
    let row = &user(&sheet).rows[0];
    assert_eq!(row.name.as_deref(), Some("DiaCraftWrap"));
    let value = row.cells.get("Value").unwrap();
    assert_eq!(value.value.as_ref().and_then(diacraft_doc::Value::number), Some(1.0));
    assert!(text_wrap::keeps_words_whole(value.value.as_ref().and_then(diacraft_doc::Value::number)));
}
