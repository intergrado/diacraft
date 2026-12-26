use super::*;

/// What `params` ask for: a file with what it is read for, or the parameters of `file.new`; or the words of the refusal.
fn asked(params: Value) -> String {
    match wanted(params.as_object().unwrap()) {
        Ok(Wanted::File(path, kind)) => format!("{} {kind:?}", path.display()),
        Ok(Wanted::New(params)) => params.to_string(),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_request_names_a_file_a_template_or_a_sample_and_no_two() {
    assert_eq!(asked(json!({"path": "plan.vsdx"})), "plan.vsdx Open { edit_template: false }");
    assert_eq!(asked(json!({"path": "plan.vsdx", "template": null})), "plan.vsdx Open { edit_template: false }");
    assert_eq!(asked(json!({"template": "house.vstx"})), "house.vstx NewFromTemplate");
    assert_eq!(asked(json!({"template": "basic_flowchart"})), r#"{"template":"basic_flowchart"}"#);
    assert_eq!(asked(json!({"template": "no_such"})), r#"{"template":"no_such"}"#, "the engine refuses it by its name");
    assert_eq!(asked(json!({"sample": "order_process"})), r#"{"sample":"order_process"}"#);
    let one = "invalid parameters for `window.openDrawing`: give one of `path`, `template` and `sample`";
    assert_eq!(asked(json!({})), one);
    assert_eq!(asked(json!({"path": "plan.vsdx", "sample": "order_process"})), one);
    assert_eq!(asked(json!({"path": 3})), "invalid parameters for `window.openDrawing`: `path` must be text");
}
