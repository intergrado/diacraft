//! The tests of the copy of an open box, where the end of a save meets it.

use std::time::Duration;

use serde_json::json;

use crate::files::recovery::store::Deadline;
use crate::files::recovery::tests::{LONG, Scratch, finish, with_a_copy};

/// A save that ends while a box holds words that the file lacks does not take the copy of them away.
#[test]
fn a_save_that_ends_while_a_box_holds_words_keeps_the_copy() {
    let (root, own) = (Scratch::new("box-save"), Scratch::new("box-save-drawing"));
    let (mut app, ctx, clock) = with_a_copy(root.path());
    app.execute("file.save_as", &json!({"path": own.path().join("plan.diacraft")})).unwrap();
    // The removal of the copy that the save retired holds the store's lock: a copy that is due meanwhile is written two seconds later, and not in the frame that this test looks at.
    assert!(app.recovery.cleaning.wait(Deadline::after(LONG)), "the removal ends");
    let sheet = app.session.document().unwrap().pages.get(0).unwrap();
    let (page, id) = (sheet.id, sheet.shapes.iter().next().unwrap().id);
    app.start_text(page, id);
    app.type_in_the_open_box("two");
    app.advance_recovery(&ctx);
    clock.advance(Duration::from_secs(600));
    app.advance_recovery(&ctx);
    finish(&mut app);
    let copy = app.recovery.copy.slot_path.clone().expect("a copy of the words");
    app.recovery_after_save(&json!({}));
    assert_eq!(app.recovery.copy.slot_path.as_ref(), Some(&copy), "the words are only in the box: the copy stays");
}
