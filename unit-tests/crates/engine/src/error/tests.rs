use super::*;

#[test]
fn an_export_that_met_a_bug_is_an_internal_error_and_one_that_was_refused_is_a_failure() {
    let bug = export_failed("file.export", &ExportError::Bug("a frame that met a bug".to_owned()), String::new);
    assert_eq!(bug, EngineError::Internal { cmd: "file.export".to_owned(), msg: "drawing the page failed: a frame that met a bug".to_owned() });
    let refused = export_failed("file.export", &ExportError::NoPageSize, || "nothing to export".to_owned());
    assert_eq!(refused, EngineError::Failed { cmd: "file.export".to_owned(), msg: "nothing to export".to_owned() });
}

#[test]
fn a_lead_that_the_cause_opens_with_is_said_once() {
    let how = "this is not a drawing file";
    let of_an_opc_package = "this is not a drawing file (the package has no [Content_Types].xml)";
    assert_eq!(after_lead(how, of_an_opc_package), "the package has no [Content_Types].xml");
    assert_eq!(after_lead(how, "not a ZIP archive"), "not a ZIP archive");
    assert_eq!(after_lead(how, "this is not a drawing file: no relationship"), "this is not a drawing file: no relationship");
}
