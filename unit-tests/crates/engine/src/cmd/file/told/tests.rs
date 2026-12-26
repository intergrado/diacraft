//! The words a count makes, for 0, 1, 2 and 1,000: what they were before the two sentences of a count stood in one mark.

use super::*;

fn told(ignored: usize, what: &'static str) -> Option<String> {
    Told { ignored, what, ..Told::default() }.words()
}

#[test]
fn the_warning_of_names_not_opened_is_the_words_of_the_count() {
    let rest =
        "a name is opened only when it is the id of a built-in stencil, and is never followed to a file (open a stencil file with stencil.open)";
    assert_eq!(told(0, "file"), None);
    for what in ["file", "template"] {
        assert_eq!(told(1, what).unwrap(), format!("1 stencil name in the {what} was not opened: {rest}"));
        for n in [2, 1000] {
            assert_eq!(told(n, what).unwrap(), format!("{n} stencil names in the {what} were not opened: {rest}"));
        }
    }
}

#[test]
fn a_list_that_is_longer_than_is_looked_at_says_so_after_the_names_not_opened() {
    let cut = Told { cut: true, what: "file", ..Told::default() };
    assert_eq!(
        cut.words().unwrap(),
        format!(
            "the list of stencils in the file names more than DiaCraft looks at: only the first {} names (within the first 4 KiB) were looked at",
            crate::template::MAX_NAMES
        )
    );
}
