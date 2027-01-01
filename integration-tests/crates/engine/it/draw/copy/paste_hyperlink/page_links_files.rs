//! The links of a page itself in files (`docs/commands/clipboard.md`, "The links of a page"): a `.vsdx`, an `.odg` and a `.diacraft` keep them, written new and saved over, and a `.vdx` that
//! holds one opens with it. A `.drawio` has no place for one, and its save says so. A web page lists a link it can hold, and a PDF counts it as left out.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::io::formats::legacyxmlfile::legacy_xml_open::document;
use crate::support::native_common::Dir;
use crate::{blank_session, run};

/// A path with a blank, the signs of an address and a letter outside ASCII, and one with the marks of XML.
const PATHS: [&str; 2] = ["/home/a/my plan #1 50% \u{fc}ber.txt", r"C:\Users\R&D <q>\l1.txt"];

/// The address, the description and the sub-address of each link of page `page` itself.
fn told(s: &mut Session, page: u32) -> Vec<[String; 3]> {
    let listed = run(s, "hyperlink.list", json!({"page": page}));
    let links = listed["links"].as_array().unwrap();
    links.iter().map(|link| ["address", "description", "sub_address"].map(|key| link[key].as_str().unwrap().to_owned())).collect()
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

fn page_ids(s: &Session) -> Vec<u32> {
    s.document().unwrap().pages.iter().map(|page| page.id).collect()
}

/// A drawing of two pages with a rectangle on the first.
fn two_pages() -> Session {
    let mut s = blank_session();
    run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 6.0}));
    run(&mut s, "page.add", json!({"name": "Detail"}));
    s
}

fn want() -> Vec<[String; 3]> {
    PATHS.iter().map(|path| [(*path).to_owned(), (*path).to_owned(), String::new()]).collect()
}

fn paste_paths(s: &mut Session, page: u32) {
    for path in PATHS {
        run(s, "edit.paste_hyperlink", json!({"address": path, "page": page}));
    }
}

/// A drawing made here and saved: the file holds the rows of both pages, its check finds nothing lost, and an open gives them back. Then a row more, saved over that file.
#[test]
fn the_three_formats_keep_the_links_of_a_page() {
    for format in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let path = dir.path(&format!("made.{format}"));
        let mut s = two_pages();
        paste_paths(&mut s, 1);
        let second = page_ids(&s)[1];
        run(&mut s, "hyperlink.set", json!({"page": second, "links": [{"sub_address": "Page-1", "description": "Back"}]}));
        let saved = run(&mut s, "file.save_as", json!({"path": path}));
        assert_eq!(saved["warnings"], json!([]), "{format}: {saved}");
        let mut again = opened(&path);
        let pages = page_ids(&again);
        assert_eq!(told(&mut again, pages[0]), want(), "{format}");
        assert_eq!(told(&mut again, pages[1]), [["".to_owned(), "Back".to_owned(), "Page-1".to_owned()]], "{format}");
        run(&mut again, "edit.paste_hyperlink", json!({"address": "https://example.org/a", "page": pages[1]}));
        run(&mut again, "file.save", json!({}));
        let mut last = opened(&path);
        let pages = page_ids(&last);
        assert_eq!(told(&mut last, pages[0]), want(), "{format}: saved over");
        assert_eq!(told(&mut last, pages[1]).len(), 2, "{format}: the row added to a page of the file");
    }
}

/// A page of a file with no link of its own gets its first in a save over the file.
#[test]
fn the_first_link_of_a_page_is_saved_over_its_file() {
    for format in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let path = dir.path(&format!("plain.{format}"));
        run(&mut two_pages(), "file.save_as", json!({"path": path}));
        let mut s = opened(&path);
        let first = page_ids(&s)[0];
        paste_paths(&mut s, first);
        run(&mut s, "file.save", json!({}));
        let mut again = opened(&path);
        let first = page_ids(&again)[0];
        assert_eq!(told(&mut again, first), want(), "{format}");
    }
}

/// A `.vdx` whose page sheet holds a link opens with it, and a `.vsdx` made of it keeps it.
#[test]
fn a_link_of_a_page_of_a_vdx_is_read() {
    let dir = Dir::new();
    let sheet = "<PageSheet><PageProps><PageWidth>10</PageWidth><PageHeight>7</PageHeight></PageProps>\
        <Hyperlink ID='1' NameU='Row_1'><Description>Plan</Description><Address>C:\\a b\\plan.txt</Address><SubAddress></SubAddress></Hyperlink></PageSheet>";
    let path = dir.write("old.vdx", document(&format!("<Pages><Page ID='1' NameU='P' Name='P'>{sheet}<Shapes></Shapes></Page></Pages>")).as_bytes());
    let mut s = opened(&path);
    let link = [r"C:\a b\plan.txt".to_owned(), "Plan".to_owned(), String::new()];
    assert_eq!(told(&mut s, 1), std::slice::from_ref(&link));
    run(&mut s, "file.save_as", json!({"path": dir.path("new.vsdx")}));
    let mut new = opened(&dir.path("new.vsdx"));
    let page = page_ids(&new)[0];
    assert_eq!(told(&mut new, page), [link]);
}

/// A `.drawio` holds no link of a page: the save says how many are left out and of which page, and a drawing whose pages have none says nothing of it.
#[test]
fn a_drawio_save_says_that_a_pages_link_is_left_out() {
    let dir = Dir::new();
    let notes = |saved: &Value| -> Vec<Value> {
        let notes = saved["written"]["notes"].as_array().unwrap().iter();
        notes.filter(|note| note["class"] == json!("drawio_write_page_link_dropped")).cloned().collect()
    };
    let mut s = two_pages();
    let saved = run(&mut s, "file.save_as", json!({"path": dir.path("none.drawio")}));
    assert!(notes(&saved).is_empty(), "{saved}");
    paste_paths(&mut s, 1);
    let saved = run(&mut s, "file.save_as", json!({"path": dir.path("two.drawio")}));
    assert_eq!(notes(&saved), [json!({"class": "drawio_write_page_link_dropped", "count": 2, "cases": ["Page-1", "Page-1"]})], "{saved}");
}

/// A web page lists the links of a page that a page of the web may hold, under the page's name, and counts a file as it counts a shape's link to one. A PDF has no place for either and counts them.
#[test]
fn a_web_page_lists_a_pages_web_link_and_a_pdf_counts_it() {
    let dir = Dir::new();
    let mut s = two_pages();
    run(
        &mut s,
        "hyperlink.set",
        json!({"page": 1, "links": [{"address": "https://example.org/a", "description": "The site"}, {"address": PATHS[0]}, {"address": "https://example.org/hidden", "invisible": true}]}),
    );
    let answer = run(&mut s, "file.export", json!({"path": dir.path("p.html"), "pages": [1]}));
    let html = String::from_utf8(dir.read("p.html")).unwrap();
    assert_eq!(answer["links"], json!({"written": 1, "refused": 1}), "{answer}");
    assert!(
        html.contains(r#"<tr><td>Page-1</td><td>Link</td><td><a href="https://example.org/a" rel="noopener noreferrer">The site</a></td></tr>"#),
        "{html}"
    );
    assert!(!html.contains("my plan") && !html.contains("example.org/hidden"), "{html}");
    let answer = run(&mut s, "file.export", json!({"path": dir.path("p.html"), "pages": [1], "details": false}));
    assert_eq!(answer["links"], json!({"written": 0, "refused": 1}), "with no table there is no place for it: {answer}");
    let answer = run(&mut s, "file.export", json!({"path": dir.path("p.pdf"), "scope": "all"}));
    assert_eq!((&answer["links_written"], &answer["links_left_out"]), (&json!(0), &json!(2)), "{answer}");
}
