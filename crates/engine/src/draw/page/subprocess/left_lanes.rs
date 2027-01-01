//! What the person is told of the swimlanes that the shapes Create from Selection moves leave behind.

/// The swimlanes that stay behind and have no copy on the new page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct LeftLanes {
    /// How many of the shapes that move stood in lanes of a structure whose parts are not known.
    pub untold: usize,
    /// Whether one of them stood in a BPMN pool.
    pub pool: bool,
}

impl LeftLanes {
    /// The words of what `count` shapes, moved to the page `name`, left behind: none for shapes that stood in no such lane. Where a flowchart is copied (`copied`), the shapes that arrive in no
    /// lane are counted alone.
    pub(super) fn words(self, count: usize, name: &str, copied: bool) -> Vec<String> {
        let moved = |count: usize| if count == 1 { ("1 shape".to_owned(), "its") } else { (format!("{count} shapes"), "their") };
        let mut words = Vec::new();
        if self.untold > 0 {
            let (moved, their) = moved(if copied { self.untold } else { count });
            words.push(format!("{moved} moved to page \"{name}\" without {their} swimlanes, which DiaCraft cannot copy."));
        }
        if self.pool {
            words.push(format!("{} moved to page \"{name}\". The pool stays here: a sub-process page has none.", moved(count).0));
        }
        words
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/page/subprocess/left_lanes/tests.rs"]
mod tests;
