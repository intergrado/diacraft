//! Autolink After Refresh: a data set with no rules opens no wizard, and one with rules links the new rows while the item is ticked. All values are
//! invented.

use std::sync::Arc;

use serde_json::json;

use super::{CHANGED, COSTS, click_on, import, refresh, trusted_costs, window_of};
use crate::edit::text::editing::shape_ids;
use crate::support::{TempDir, Window, run_command};

/// A rectangle at (`x`, 5) with the text `text`, and its `ID`.
fn rect(w: &mut Window, x: f64, text: &str) -> u32 {
    let before = shape_ids(w);
    run_command(w, "shape.drop", json!({"master": "rectangle", "page": 1, "x": x, "y": 5.0}));
    let id = *shape_ids(w).iter().find(|id| !before.contains(id)).unwrap();
    run_command(w, "shape.set_text", json!({"id": id, "text": text}));
    id
}

/// The shapes linked to row `row` of data set `set`, as `data.rows` lists them.
fn linked_to(w: &mut Window, set: u32, row: u64) -> Vec<u32> {
    let rows = w.state_mut().execute("data.rows", &json!({"set": set})).unwrap();
    let found = rows["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(row)).unwrap().clone();
    found["shapes"].as_array().unwrap().iter().map(|x| u32::try_from(x["shape"].as_u64().unwrap()).unwrap()).collect()
}

#[test]
fn a_refresh_with_the_item_cleared_asks_data_refresh_for_no_autolink() {
    let mut c = trusted_costs();
    c.cmd("window.autolinkAfterRefresh", json!({"on": false}));
    let drawing = c.dir.file("cleared.diacraft");
    c.cmd("file.save_as", json!({"path": drawing.to_str().unwrap()}));
    c.cmd("file.open", json!({"path": drawing.to_str().unwrap()}));
    assert_eq!(refresh(&c.w)["autolink"], json!(false), "the drawing keeps it cleared");
    c.file(CHANGED);
    c.refresh_all();
    let asked =
        c.w.state()
            .session()
            .journal()
            .iter()
            .rev()
            .find(|(id, _)| id == "data.refresh")
            .cloned()
            .unwrap_or_else(|| panic!("no data.refresh in the journal"));
    assert!(asked.1.get("autolink").is_none(), "a cleared item asks data.refresh for no autolink: {}", asked.1);
}

#[test]
fn autolink_after_refresh_opens_no_wizard_when_the_data_set_has_no_rules() {
    let mut c = trusted_costs();
    c.cmd("window.autolinkAfterRefresh", json!({"on": true}));
    let _shape = rect(&mut c.w, 4.0, "4");
    c.file(CHANGED);
    c.cmd("window.refreshData", json!({}));
    click_on(&mut c.w, "refreshdata.refresh_all");
    assert!(c.w.state().window_state()["linkData"]["wizard"].is_null(), "no wizard opens by hand with no rules");
    assert_eq!(refresh(&c.w)["dialog"]["sets"][0]["progress"], json!("Completed"));
    let rows = c.rows();
    assert!(rows["rows"].as_array().unwrap().iter().any(|r| r["id"] == json!(4)), "the new row is there: {rows}");
    assert!(rows["rows"].as_array().unwrap().iter().all(|r| r["shapes"] == json!([])), "no shape is linked: {rows}");

    let dir = TempDir::new("refresh-ui-no-rules-clock");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let set = import(&mut s, &dir, "costs.csv", COSTS);
    s.execute("data.configure_refresh", &json!({"set": set, "interval": 1})).unwrap();
    s.edit("test: a data set last read long ago", |doc| {
        Arc::make_mut(&mut doc.data_sets).get_mut(set).unwrap().settings_mut().time_refreshed = Some(Arc::from("2020-01-01T00:00:00"));
        Ok(())
    })
    .unwrap();
    let made = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 4.0, "y": 5.0})).unwrap();
    let shape = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.execute("shape.set_text", &json!({"id": shape, "page": 1, "text": "4"})).unwrap();
    std::fs::write(dir.file("costs.csv"), CHANGED).unwrap();
    let mut w = window_of(s);
    assert!(w.state().window_state()["linkData"]["wizard"].is_null(), "no wizard opens by the clock with no rules");
    let rows = w.state_mut().execute("data.rows", &json!({"set": set})).unwrap();
    assert!(rows["rows"].as_array().unwrap().iter().any(|r| r["id"] == json!(4)), "the new row is there: {rows}");
    assert!(rows["rows"].as_array().unwrap().iter().all(|r| r["shapes"] == json!([])), "no shape is linked: {rows}");
    run_command(&mut w, "window.refreshData", json!({}));
    assert_eq!(refresh(&w)["dialog"]["sets"][0]["progress"], json!("Completed"));
}

#[test]
fn a_refresh_links_a_new_row_to_an_unlinked_shape_while_the_item_is_ticked_and_not_after_it_is_cleared() {
    let dir = TempDir::new("refresh-ui-autolink");
    let mut s = diacraft_testkit::fixtures::landscape_session();
    let path = dir.file("items.csv");
    std::fs::write(&path, "Label,Owner,Count\nA-1,Ann,21\nA-2,Bo,42\n").unwrap();
    let answer = s.execute("data.import", &json!({"kind": "csv", "path": path.to_str().unwrap(), "key": ["Label"]})).unwrap();
    let set = u32::try_from(answer["set"].as_u64().unwrap()).unwrap();
    let mut w = window_of(s);
    let a = rect(&mut w, 2.0, "A-1");
    let b = rect(&mut w, 4.0, "A-2");
    run_command(&mut w, "edit.select", json!({"ids": []}));
    run_command(&mut w, "window.linkData", json!({}));
    click_on(&mut w, "linkdata.next");
    assert_eq!(w.state().window_state()["linkData"]["wizard"]["pairs"], json!([{"column": "Label", "to": "text"}]));
    click_on(&mut w, "linkdata.finish");
    assert_eq!(linked_to(&mut w, set, 1), [a]);
    assert_eq!(linked_to(&mut w, set, 2), [b]);

    std::fs::write(&path, "Label,Owner,Count\nA-1,Ann,21\nA-2,Bo,42\nA-3,Cy,63\nA-4,Dana,84\n").unwrap();
    let d = rect(&mut w, 6.0, "A-4");
    run_command(&mut w, "window.refreshAll", json!({}));
    assert!(w.state().window_state()["linkData"]["wizard"].is_null(), "no wizard opens on the refresh");
    assert_eq!(linked_to(&mut w, set, 4), [d], "the new row is linked to the unlinked shape by the saved rule");

    run_command(&mut w, "window.autolinkAfterRefresh", json!({"on": false}));
    std::fs::write(&path, "Label,Owner,Count\nA-1,Ann,21\nA-2,Bo,42\nA-3,Cy,63\nA-4,Dana,84\nA-5,Eve,105\n").unwrap();
    let _e = rect(&mut w, 8.0, "A-5");
    run_command(&mut w, "window.refreshAll", json!({}));
    assert!(linked_to(&mut w, set, 5).is_empty(), "the new row stays unlinked with the item cleared");
}
