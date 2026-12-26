//! What ends a word of Latin letters for the scan of names, as for the `except` words of the export.

use xtask::release::brands::{DENY, has_word};

#[test]
fn a_letter_with_a_case_goes_on_a_word_and_a_sign_or_a_script_without_cases_ends_it() {
    let name = DENY.iter().copied().find(|name| name.starts_with('v')).unwrap();
    // A letter with a case beside the name makes another word, as a letter of ASCII does.
    for joined in [format!("\u{e9}{name}"), format!("{name}\u{e9}"), format!("\u{3c3}{name}"), format!("{name}x")] {
        assert!(!has_word(&joined, name), "{joined}");
    }
    let beside =
        [format!("{name}\u{30d5}"), format!("\u{3001}{name}"), format!("\u{683c}{name}\u{3002}"), format!("({name})"), format!("{name}\u{ff01}")];
    for beside in beside {
        assert!(has_word(&beside, name), "{beside}");
    }
}
