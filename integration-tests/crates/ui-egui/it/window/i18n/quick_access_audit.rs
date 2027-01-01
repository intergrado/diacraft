//! File, Options, Quick Access Toolbar in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a word drawn without its marks was
//! written outside the lookup. The descriptions of the tips table stay English, as the names the engine's tables give do.

use serde_json::json;

use super::audit::{Audit, WIDE, escape, frames, judged, new_texts, painted, pseudo_window};
use crate::support::{Window, move_to, press, run_command};

const PAGE: &str = "Quick Access Toolbar";

fn open_page(w: &mut Window) {
    run_command(w, "window.options", json!({"tab": PAGE}));
    frames(w, 4);
}

/// Moves the pointer to the element `name` and leaves it there until a tip is up.
fn rest_on(w: &mut Window, name: &str) {
    let at = w.state().element(name).unwrap_or_else(|| panic!("{name} is not drawn")).rect.center();
    move_to(w, at);
    move_to(w, at);
    frames(w, 8);
}

#[test]
fn every_word_of_the_page_is_looked_up() {
    let mut w = pseudo_window(WIDE);
    let before = painted(&w);
    open_page(&mut w);
    let mut audit = Audit::new();
    audit.judge(&new_texts(&w, &before), "the page");
    let shown = painted(&w);
    press(&mut w, "options.qat.source");
    frames(&mut w, 3);
    audit.judge(&new_texts(&w, &shown), "the list of sources");
    escape(&mut w);
    let shown = painted(&w);
    rest_on(&mut w, "options.qat.entry.file.save");
    audit.judge(&new_texts(&w, &shown), "the tip of an entry");
    press(&mut w, "options.qat.entry.file.save");
    frames(&mut w, 3);
    let shown = painted(&w);
    rest_on(&mut w, "options.qat.add");
    audit.judge(&new_texts(&w, &shown), "the reason Add is greyed");
    judged(audit);
}
