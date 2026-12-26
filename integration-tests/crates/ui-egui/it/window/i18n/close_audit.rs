//! The close of the window while a file is being written, in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a word drawn
//! without its marks was written outside the lookup: the notice of the wait, and the question a second close asks.

use serde_json::json;

use super::audit::{Audit, judged, new_texts, painted};
use crate::files::closing::during_export::{ask_to_close, begin_export, held_window, let_go};
use crate::support::{Rest, TempDir, press, run_command};

#[test]
fn a_close_that_waits_for_a_file_draws_no_word_outside_the_lookup() {
    let dir = TempDir::new("close-audit");
    let (mut w, hold) = held_window(Some(dir.file("page.svg")));
    run_command(&mut w, "window.displayLanguage", json!({"code": "pseudo"}));
    begin_export(&mut w);
    ask_to_close(&mut w);
    w.step();
    let mut audit = Audit::new();
    let notice = w.state().notice().map(str::to_owned).unwrap_or_default();
    assert!(!notice.is_empty(), "the close that waits says so");
    audit.judge(&[notice], "the notice of the wait");
    let before = painted(&w);
    ask_to_close(&mut w);
    w.step();
    let question = new_texts(&w, &before);
    assert!(question.len() >= 4, "the heading, the words and the two buttons: {question:?}");
    audit.judge(&question, "the question of a second close");
    press(&mut w, "closewait.wait");
    let_go(&mut w, &hold);
    w.rest();
    judged(audit);
}
