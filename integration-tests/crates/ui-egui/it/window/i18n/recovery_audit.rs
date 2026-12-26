//! The card Recover drawings and the notice of a copy that was opened, in the pseudo language, the language that writes every text it looks up between `⟦` and `⟧`, so that a
//! word drawn without its marks was written outside the lookup. The drawing's own title stays as it is.

use serde_json::json;

use super::audit::{Audit, judged, new_texts, painted};
use crate::files::recovery_start::{leave_a_copy, start};
use crate::support::{Rest, TempDir, press, run_command};

#[test]
fn the_recovery_card_and_its_notice_draw_no_word_outside_the_lookup() {
    let root = TempDir::new("recovery-audit");
    leave_a_copy(root.path());
    let mut w = start(root.path());
    run_command(&mut w, "window.displayLanguage", json!({"code": "pseudo"}));
    press(&mut w, "recovery.later");
    w.rest();
    let mut audit = Audit::new();
    // The title of the drawing of the copy is data, and the engine names a new drawing `Untitled`.
    audit.exempt.insert("Untitled".to_owned());
    let before = painted(&w);
    run_command(&mut w, "window.recover", json!({}));
    w.rest();
    let card = new_texts(&w, &before);
    assert!(card.len() >= 4, "the title, the copy's lines and its buttons: {card:?}");
    audit.judge(&card, "Recover drawings");
    press(&mut w, "recovery.open.0");
    w.rest();
    let notice = w.state().notice().map(str::to_owned).unwrap_or_default();
    assert!(!notice.is_empty(), "opening a copy says so");
    audit.judge(&[notice], "the notice of a recovered drawing");
    judged(audit);
}
