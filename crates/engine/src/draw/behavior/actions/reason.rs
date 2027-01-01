//! Why an item cannot be chosen.

/// Why an item cannot be chosen. The words name the kind of call and no text of the file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The row has no `Action` formula: what the item does is not known.
    NoCommand,
    /// The `Disabled` cell is true.
    Disabled,
    /// The `ReadOnly` cell is true.
    ReadOnly,
    /// A `DOCMD` of an id DiaCraft has no command for.
    UnknownCommand(u32),
    /// A `DOCMD` of a command that works on a shape, on the menu of a page's own rows.
    NeedsShape(u32),
    /// A `DOCMD` whose argument is not a whole number written out.
    CommandNotWrittenOut,
    /// A call that runs an add-on or speaks to one.
    AddOn,
    /// A call that runs a macro.
    Macro,
    /// A function that acts and that DiaCraft does not run from a menu: its name, one of ours and not the file's spelling.
    NotFromAMenu(&'static str),
    /// A call that opens the window of a group, of a shape that is none.
    NoGroup,
    /// A formula that calls nothing that acts, or that does not parse.
    NoEffect,
    /// The formulas of the menu have more parts than are looked at.
    TooLong,
}

impl Reason {
    /// The words of a refusal and of the greyed row's tip.
    pub fn words(self) -> String {
        match self {
            Reason::NoCommand => crate::said!("what it does is not yet known: the item has no command to run").to_owned(),
            Reason::Disabled => crate::said!("the item is disabled").to_owned(),
            Reason::ReadOnly => crate::said!("the item is read only").to_owned(),
            Reason::UnknownCommand(id) => format!(crate::said!("this item calls DOCMD({id}), and DiaCraft has no command for that number"), id = id),
            Reason::NeedsShape(id) => format!(crate::said!("this item calls DOCMD({id}), which needs a shape, and this menu is the page's"), id = id),
            Reason::CommandNotWrittenOut => {
                crate::said!("this item calls DOCMD, and DiaCraft does not run it without a whole number written out in it").to_owned()
            }
            Reason::AddOn => crate::said!("this item runs an add-on, and DiaCraft runs no add-ons").to_owned(),
            Reason::Macro => crate::said!("this item runs a macro, and DiaCraft runs no macros").to_owned(),
            Reason::NotFromAMenu(function) => {
                format!(crate::said!("this item calls {function}, which DiaCraft does not run from a menu"), function = function)
            }
            Reason::NoGroup => crate::said!("this item opens a group in a window of its own, and the shape is not a group").to_owned(),
            Reason::NoEffect => crate::said!("DiaCraft does not run its formula, which sets no cell").to_owned(),
            Reason::TooLong => crate::said!("DiaCraft does not run its formula: the formulas of this menu are too long to read").to_owned(),
        }
    }
}
