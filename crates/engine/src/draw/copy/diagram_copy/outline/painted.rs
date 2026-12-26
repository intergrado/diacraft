//! What a section of a shape's outline paints: the shape's pattern turns the fill or the line on, and the section's flag takes it away from that section.
//!
//! Both are asked: a shape that came without a fill or a line has the pattern 0 and no flag, and a part that is never painted (an open path, a tab) has the flag whatever the pattern says.

use super::Section;

/// Whether `section` paints a fill in a shape that has one (`filled`: its `FillPattern` is not 0).
pub(in crate::draw::copy::diagram_copy) fn paints_fill(section: &Section, filled: bool) -> bool {
    filled && !section.no_fill
}

/// Whether `section` paints a line in a shape that has one (`lined`: its `LinePattern` is not 0).
pub(in crate::draw::copy::diagram_copy) fn paints_line(section: &Section, lined: bool) -> bool {
    lined && !section.no_line
}
