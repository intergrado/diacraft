use super::*;

fn text(content: &str) -> Inline {
    Inline::Text(content.to_owned(), Fmt::default())
}

fn linked(content: &str, address: &Arc<str>, bold: bool) -> Inline {
    Inline::Text(content.to_owned(), Fmt { bold, link: Some(Arc::clone(address)), ..Fmt::default() })
}

#[test]
fn a_link_of_several_runs_is_held_back_once() {
    let address: Arc<str> = "javascript:x".into();
    let mut held = Held::default();
    let runs = held.runs(&[linked("a", &address, false), linked("b", &address, true), text(" "), linked("c", &address, false)], Style::default());
    assert_eq!(held.links_dropped, 2);
    assert_eq!(runs.iter().map(|run| run.text.as_str()).collect::<Vec<_>>(), ["a", "b", " c"]);
    assert!(runs.iter().all(|run| run.link.is_none()));
}

#[test]
fn blanks_before_a_line_break_and_at_the_end_go_but_those_of_a_code_span_stay() {
    let code = Inline::Text("b  ".to_owned(), Fmt { code: true, ..Fmt::default() });
    let runs = Held::default().runs(&[text("a  \n  "), code, text("\nc  \n"), text("d  \n \n")], Style::default());
    assert_eq!(runs.iter().map(|run| run.text.as_str()).collect::<Vec<_>>(), ["a\n  ", "b  ", "\nc\nd"]);
}

#[test]
fn a_run_of_blanks_before_a_break_in_the_next_run_goes() {
    let bold = Inline::Text("\nb".to_owned(), Fmt { bold: true, ..Fmt::default() });
    let runs = Held::default().runs(&[text("a  "), bold], Style::default());
    assert_eq!(runs.iter().map(|run| run.text.as_str()).collect::<Vec<_>>(), ["a", "\nb"]);
}
