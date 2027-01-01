use super::*;

#[test]
fn a_web_page_is_a_name_that_ends_in_html_or_htm_in_any_case() {
    for yes in ["a.html", "a.HTML", "x/y.Htm", "a.b.htm"] {
        assert!(is_web_page(Path::new(yes)), "{yes}");
    }
    for no in ["a.png", "a.html.png", "html", "a.", "a.xhtml", ""] {
        assert!(!is_web_page(Path::new(no)), "{no}");
    }
}

#[test]
fn the_parameters_name_the_pages_the_title_the_data_and_the_text() {
    let options = WebPageOptions::default();
    assert_eq!(
        params_for("a.html", &options, "Plan", &Which::All),
        json!({"path": "a.html", "pages": "all", "title": "Plan", "details": true, "text": "text"})
    );
    let outlines = WebPageOptions { details: false, outlines: true, ..WebPageOptions::default() };
    assert_eq!(
        params_for("a.html", &outlines, "  ", &Which::One(4)),
        json!({"path": "a.html", "page": 4, "details": false, "text": "outlines"}),
        "a blank title is left out"
    );
    assert_eq!(params_for("a.html", &options, "t", &Which::Ids(vec![2, 5]))["pages"], json!([2, 5]));
}

#[test]
fn the_card_starts_as_the_reference_defaults_say() {
    let options = WebPageOptions::default();
    assert_eq!((options.pages, options.details, options.outlines, options.open), (PagesToPublish::All, true, false, true));
}
