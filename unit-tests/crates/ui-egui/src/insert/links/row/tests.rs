use super::*;

fn refusal(address: &str, drawing: Option<&str>) -> Option<&'static str> {
    let row = Row { address: address.to_owned(), ..Row::made() };
    row.browse_refusal(drawing.map(Path::new))
}

#[test]
fn an_empty_address_and_the_rows_zoom_browse_this_drawing() {
    for address in ["", "   ", "?zoom=150", "?zoom=-1"] {
        assert_eq!(refusal(address, None), None, "{address:?}");
    }
}

#[test]
fn an_address_that_is_no_drawing_file_browses_nothing() {
    for address in
        ["https://example.com", "https://example.com/plan.vsdx", "mailto:a@example.org", "www.example.com", "notes.txt", "plan.odg", "vsdx"]
    {
        assert_eq!(refusal(address, Some("/w/plan.vsdx")), Some(NOT_A_DRAWING), "{address:?}");
    }
}

#[test]
fn the_drawings_own_file_browses_and_another_drawings_does_not() {
    for address in ["plan.vsdx", "./plan.vsdx", "/w/plan.vsdx"] {
        assert_eq!(refusal(address, Some("/w/plan.vsdx")), None, "{address:?}");
    }
    for address in ["other.vsdx", "Plan.VSD", "old.vdx", "../plan.diacraft", "/x/plan.vsdx"] {
        assert_eq!(refusal(address, Some("/w/plan.vsdx")), Some(ANOTHER_DRAWING), "{address:?}");
    }
    assert_eq!(refusal("plan.vsdx", None), Some(ANOTHER_DRAWING), "a drawing with no file has no file of its own");
}
