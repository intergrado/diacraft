//! A background page named exactly `Page 1`: LibreOffice takes a master page of that display name for one of its own and shows the page in its own size, so the file gives the
//! master page no display name, and its name says the page's.

use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::json;

use super::super::super::{Trip, cells, rect, root_style};
use crate::run;
use crate::support::odg_build::part_of;

/// A page of 20 by 10 inches on a background page of the name `back`.
fn on_back(back: &str) -> Vec<u8> {
    // (The pages keep their size: these tests are of the names.)
    let size = cells(&[("PageWidth", 20.0, ""), ("PageHeight", 10.0, ""), ("DrawingResizeType", 2.0, "")]);
    let front = PageSpec::new(1, "Page-1").sheet(&size).shapes(&rect(1, 5.0, 5.0)).attrs(r#" BackPage="2""#);
    let behind = PageSpec::new(2, back).sheet(&size).shapes(&rect(1, 15.0, 5.0)).attrs(r#" Background="1""#);
    VsdxBuilder::new().styles(&root_style("")).page(front).page(behind).build()
}

/// The names of the pages of the file, read again.
fn names(trip: &Trip) -> Vec<String> {
    trip.after().pages.iter().map(|page| page.name.to_string()).collect()
}

#[test]
fn a_background_page_named_page_1_has_no_display_name_in_the_file_and_keeps_its_name() {
    for (name, display) in [("Page 1", None), ("Page 2", Some("Page 2")), ("page 1", Some("page 1"))] {
        let trip = Trip::of(&on_back(name));
        let styles = part_of(&trip.bytes(), "styles.xml");
        let tag =
            styles.split("<style:master-page ").find(|tag| tag.contains("style:name=\"Page_20_") || tag.contains("style:name=\"page_20_")).unwrap();
        let said = tag.split('>').next().unwrap().split_once("style:display-name=\"").map(|(_, rest)| rest.split('"').next().unwrap());
        assert_eq!(said, display, "{styles}");
        assert_eq!(names(&trip), ["Page-1", name]);
        trip.same();
    }
}

/// The same for a background page that is added to an opened file.
#[test]
fn a_background_page_named_page_1_that_a_file_is_given_has_no_display_name() {
    let trip = Trip::of(&on_back("Behind"));
    let mut s = trip.open();
    run(&mut s, "page.add", json!({ "background": true, "name": "Page 1" }));
    let said = run(&mut s, "file.save", json!({}));
    assert_eq!(said["checked"]["classes"], json!([]), "{said}");
    let styles = part_of(&trip.bytes(), "styles.xml");
    assert!(styles.contains("style:name=\"Page_20_1\"") && !styles.contains("style:display-name=\"Page 1\""), "{styles}");
    let mut names = names(&trip);
    names.sort();
    assert_eq!(names, ["Behind", "Page 1", "Page-1"]);
}
