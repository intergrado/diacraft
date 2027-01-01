//! The proof that a text opens again, held to texts that do not say what the page means.

use super::opens_again;
use crate::write::meant::Meant;
use crate::{Dress, ErrorKind, Form, Item, Join, Mark, Outline, Page, Stroke};

fn page() -> Page {
    let node =
        |id: &str| Item { id: id.to_owned(), label: id.to_owned(), parent: None, form: Form::Outline(Outline::Process), style: Dress::default() };
    let link = Join { from: 0, to: 1, stroke: Stroke::Normal, begin: None, end: Some(Mark::Point), label: "t".to_owned(), style: Dress::default() };
    Page { items: vec![node("A"), node("B")], links: vec![link], ..Page::default() }
}

#[test]
fn a_text_that_says_what_the_page_means_is_kept_and_any_other_refused() {
    let page = page();
    let meant = Meant::of(&page);
    let good = "flowchart TB\nA[\"A\"]\nB[\"B\"]\nA -->|\"t\"| B\n";
    assert_eq!(opens_again(&meant, good), Ok(()));
    for bad in [
        "flowchart LR\nA[\"A\"]\nB[\"B\"]\nA -->|\"t\"| B\n",
        "flowchart TB\nB[\"B\"]\nA[\"A\"]\nA -->|\"t\"| B\n",
        "flowchart TB\nA[\"A\"]\nB[\"c\"]\nA -->|\"t\"| B\n",
        "flowchart TB\nA(\"A\")\nB[\"B\"]\nA -->|\"t\"| B\n",
        "flowchart TB\nA[\"A\"]\nB[\"B\"]\nA --> B\n",
        "flowchart TB\nA[\"A\"]\nB[\"B\"]\nB -->|\"t\"| A\n",
        "flowchart TB\nA[\"A\"]\nB[\"B\"]\nA ==>|\"t\"| B\n",
        "flowchart TB\nA[\"A\"]\nB[\"B\"]\nA --o|\"t\"| B\n",
        "flowchart TB\nA[\"A\"]\nB[\"B\"]\nA -->|\"t\"| B\nC\n",
        "flowchart TB\nA[\"A\"]\nB[\"B\"]\n",
    ] {
        let error = opens_again(&meant, bad).expect_err(bad);
        assert_eq!(error.kind, ErrorKind::Unwritable, "{bad}");
        assert!(error.words.starts_with("this page could not be written safely as a Mermaid flowchart"), "{}", error.words);
    }
    let broken = opens_again(&meant, "flowchart TB\nA[\"A\"\n").expect_err("broken");
    assert!(broken.words.contains("line 2"), "{}", broken.words);
}
