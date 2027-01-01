//! What the recalculation crate's tests use that the program does not: forgetting the memo, the readings of a change to the page list, and the marks a language writes numbers
//! with, which a test of another crate holds to the CLDR data it has.

#[path = "test_support/work.rs"]
pub mod work;

use crate::Evaluator;
use crate::PageNames;
use crate::functions::picture::Locale;

impl<'d, 'c> Evaluator<'d, 'c> {
    /// Forgets every cell worked out (the memo of a `Live` evaluation), as after a change to the document.
    pub fn invalidate_memo(&mut self) {
        self.ctx.invalidate();
        self.ties.clear();
        self.glue.clear();
        self.row_names.clear();
        self.row_order.clear();
        self.scheme_groups.clear();
        self.document_language = std::cell::OnceCell::new();
        self.style_reach = None;
    }
}

impl PageNames {
    /// Whether the names of the pages changed: what `PAGENAME()` and `BKGPAGENAME()` read.
    pub fn changed_names(&self) -> bool {
        self.list.names
    }

    /// Whether the order of the pages, their count, which are backgrounds or which background a page shows changed: what `PAGENUMBER()`, `PAGECOUNT()` and `BKGPAGENAME()` read. A page that is only renamed
    /// changes none of them.
    pub fn changed_order(&self) -> bool {
        self.list.order
    }
}

/// The decimal mark and the grouping mark that a number of the language tag `tag` is written with.
pub fn locale_marks(tag: &str) -> (char, char) {
    let marks = Locale::of_tag(tag);
    (marks.decimal, marks.group)
}

/// As [`locale_marks`], for an LCID number.
pub fn locale_marks_of_lcid(lcid: u32) -> (char, char) {
    let marks = Locale::of_lcid(lcid);
    (marks.decimal, marks.group)
}
