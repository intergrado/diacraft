//! What the Print Setup tab of Page Setup says of a page that names no paper.

use egui_kittest::kittest::Queryable;
use serde_json::json;

use crate::dialogs::page_setup::page_setup::{design_window, ok, open_dialog};

/// A page that names no paper is said to have Letter assumed only when it has: a page of A4's size is taken for A4.
#[test]
fn the_print_setup_tab_says_letter_is_assumed_only_where_it_is() {
    let mut w = design_window();
    let said = "This page names no paper, so Letter is assumed.";
    open_dialog(&mut w, "Print Setup");
    assert!(w.query_by_label(said).is_some(), "a new page is Letter's size");
    ok(&mut w);
    w.state_mut().execute("page.size", &json!({"width": 11.69, "height": 8.27})).unwrap();
    open_dialog(&mut w, "Print Setup");
    assert!(w.query_by_label(said).is_none(), "a page of A4's size is taken for A4");
    assert_eq!(w.state().ui_panics(), 0);
}
