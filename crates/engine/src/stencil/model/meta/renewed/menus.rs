//! The masters whose menu writes cells that their figure follows.

/// **The poly-lines of Arrow Shapes**, whose figure follows `User.DrawType`, `User.SegmentType` and the number of points, and whose handles, rows and fill follow them too (a master whose
/// cells change under its identity takes a new one and keeps none of the old): `(master id, the ordinal of its series it writes)`, **in the order of the ids**. A master listed in another table of
/// this module's parent writes the ordinal of this one.
pub(super) const MENUS: [(&str, u16); 3] = [("arrows.multi-arrow", 65), ("arrows.multi-line", 64), ("arrows.multi-line-2d", 66)];
