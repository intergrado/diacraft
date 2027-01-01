//! A group that the rule asked to refit and that was left as it was, or a connector glued to a refitted group that was not routed again, with the reason, in words.

/// How the reason of a connector routed without going round other shapes begins, so that a window tells it from one that was left as it was.
pub const NOT_AROUND_START: &str = crate::said!("it was routed without going round other shapes");

/// A group that the rule asked to refit and that was left as it was, or a connector glued to a refitted group that was not routed again, with the reason, in words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Left {
    pub page: u32,
    /// The `ID` of the group, or of the connector.
    pub id: u32,
    /// `"group"` or `"connector"`.
    pub kind: &'static str,
    pub why: String,
}

impl Left {
    pub(super) fn group(page: u32, id: u32, why: String) -> Left {
        Left { page, id, kind: "group", why }
    }

    pub(super) fn connector(page: u32, id: u32, why: String) -> Left {
        Left {
            page,
            id,
            kind: "connector",
            why: format!(crate::said!("it was not routed again ({why}): its ends follow the frame, its route is the one it had"), why = why),
        }
    }

    /// A connector routed without going round other shapes, since the edit's routing work ran out (`crate::draw::sheet::settle::MAX_WORK_PER_EDIT`).
    pub(in crate::draw) fn not_around(page: u32, id: u32) -> Left {
        Left { page, id, kind: "connector", why: format!("{NOT_AROUND_START}: the edit's routing work ran out") }
    }

    /// A connector a plain edit (a move, a resize, a new connector) did not route again, past the tries of the edit ([`crate::draw::MAX_ROUTED_PER_EDIT`]).
    pub(in crate::draw) fn not_routed(page: u32, id: u32) -> Left {
        Left {
            page,
            id,
            kind: "connector",
            why: format!(
                crate::said!(
                    "it was not routed again (an edit routes {max} connectors again at the most): its ends follow the shapes they are glued to, its route is the one it had"
                ),
                max = crate::draw::MAX_ROUTED_PER_EDIT
            ),
        }
    }
}

/// Why a group was left: its refit failed for `problem`.
pub(super) fn refit_failed(problem: &str) -> String {
    format!(crate::said!("its refit failed: {problem}"), problem = problem)
}

/// Why a group was left: what reads its cells could not be worked out, for `problem`.
pub(super) fn unread_words(problem: &str) -> String {
    format!(crate::said!("what reads its cells could not be worked out: {problem}"), problem = problem)
}

/// Why a connector was left: the edit routed as many as it may, `most`.
pub(super) fn most_routed(most: usize) -> String {
    format!(crate::said!("an edit routes {most} connectors again at the most"), most = most)
}

/// Why a connector was left: the edit's budget did not cover it, for `problem`.
pub(super) fn budget_words(problem: &str) -> String {
    format!(crate::said!("the edit's budget did not cover it: {problem}"), problem = problem)
}
