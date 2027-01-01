//! The follow rules' test hook for tests: the rule a test has the session run after the program's own.

use diacraft_doc::Document;

/// What a test has set for the follow rules.
#[derive(Clone, Copy, Default)]
pub(crate) struct FollowHook {
    pub(crate) double: Option<FollowDouble>,
    /// Whether the test's rule says that it put the drawing back (`Followed::put_back`).
    pub(crate) put_back: bool,
    /// Whether an edit changes the words of a table's cells, which the program's own rules refuse: for the tests of what a save writes of them.
    pub(crate) tables_open: bool,
}

/// What a test makes the follow rules say or refuse (`Session::set_follow_double`), after the program's own rules have run.
pub type FollowDouble = fn(&mut Document, &Document) -> std::result::Result<Vec<String>, String>;

/// Whether the edit's rules for tables are left out.
pub(crate) fn tables_open(hook: FollowHook) -> bool {
    hook.tables_open
}

/// What the rule of a test says of `after`, the copy an edit made of `before`: its words and whether it put the drawing back, or its refusal. `None` with no rule.
pub(crate) fn said(hook: FollowHook, after: &mut Document, before: &Document) -> Option<std::result::Result<(Vec<String>, bool), String>> {
    let double = hook.double?;
    Some(double(after, before).map(|notes| (notes, hook.put_back)))
}
