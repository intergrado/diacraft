use super::*;

/// The desktop dialog keeps its dictionary filter order.
#[test]
fn the_desktop_dictionary_filter_keeps_its_order() {
    assert_eq!(DICTIONARY_EXTENSIONS_DESKTOP, ["aff", "dic", "zip", "oxt"]);
}

/// The browser chooser keeps its dictionary order.
#[test]
fn the_browser_dictionary_chooser_keeps_its_order() {
    assert_eq!(DICTIONARY_EXTENSIONS_WEB, ["dic", "aff", "zip", "oxt"]);
}

/// The employee table chooser lists its extensions in the order both apps show them.
#[test]
fn the_employee_table_chooser_lists_its_extensions() {
    assert_eq!(EMPLOYEE_TABLE_EXTENSIONS, ["csv", "tsv", "txt", "xlsx"]);
}

/// The data choosers list workbooks and text files in the order both apps show them.
#[test]
fn the_data_choosers_list_their_extensions_in_order() {
    assert_eq!(DATA_WORKBOOK_EXTENSIONS, ["xlsx", "xlsm"]);
    assert_eq!(DATA_TEXT_EXTENSIONS, ["csv", "tsv", "txt"]);
    assert_eq!(DATA_FILE_EXTENSIONS, ["xlsx", "xlsm", "csv", "tsv", "txt"]);
}

/// The Open dialog lists XPDL packages after BPMN models, by their own ending and not `.xml`.
#[test]
fn the_open_dialog_lists_xpdl_after_bpmn() {
    let at = OPEN_GROUPS.iter().position(|(label, _)| *label == "BPMN process models (*.bpmn)").unwrap();
    assert_eq!(OPEN_GROUPS.get(at + 1), Some(&("XPDL process models (*.xpdl)", &["xpdl"][..])));
    assert!(OPEN_GROUPS.iter().all(|(_, extensions)| !extensions.contains(&"xml")));
}

/// The Insert Pictures chooser lists the compressed metafiles beside the plain ones.
#[test]
fn the_picture_chooser_lists_the_compressed_metafiles() {
    assert!(PICTURE_EXTENSIONS.contains(&"emz") && PICTURE_EXTENSIONS.contains(&"wmz"), "{PICTURE_EXTENSIONS:?}");
}
