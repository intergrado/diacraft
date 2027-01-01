//! The words of the refusal that a protected shape gives to a shape data set.

/// The heading of the refusal a protected shape gives: the window shows it as the heading of its message, with [`PROTECTED_DETAIL`] under it.
pub const PROTECTED_HEADING: &str = crate::said!("Shape Data definitions are protected");
/// What stands under [`PROTECTED_HEADING`]: which lock it is and how to clear it (`LockCustProp` has no box in the Protection dialog, so the ShapeSheet is the way).
pub const PROTECTED_DETAIL: &str = crate::said!(
    "One or more of the shapes have LockCustProp on, so nothing was changed. Set LockCustProp to 0 in the ShapeSheet of each of them, then try again."
);

/// The words delete and apply refuse in when a shape they would change is protected.
pub fn protected_words() -> String {
    crate::said!("Shape Data definitions are protected. One or more of the shapes have LockCustProp on, so nothing was changed. Set LockCustProp to 0 in the ShapeSheet of each of them, then try again.").to_owned()
}
