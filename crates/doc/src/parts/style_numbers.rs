//! The numbers of a drawing's style sheets.

use crate::Style;

/// The names that have a number of their own. 0 is the root's alone.
const NAMES: [(u32, &str); 5] = [(1, "Text Only"), (2, "None"), (3, "Normal"), (4, "Guide"), (6, "Theme")];

/// The last of the numbers that no style of another name may have. (*Theme* is found by its name, whatever its number.)
const LAST_SHOWN: u32 = 4;

/// The lowest number for a style of any other name.
const FIRST_FREE: u32 = 7;

/// **The numbers that new style sheets of a drawing get**: *Text Only*, *None*, *Normal* and *Guide* have the numbers 1 to 4, *Theme* has 6, and another style is numbered from 7. The program that
/// opens a VSDX file calls the styles 1 to 3 by these names whatever the file says, and gives the third to every shape drawn there.
#[derive(Clone, Copy, Debug)]
pub struct StyleNumbers {
    /// Whether a style has the number of the name at this place of [`NAMES`].
    taken: [bool; NAMES.len()],
    /// The number for the next style of another name, one past the highest; `None` when none is left.
    next: Option<u32>,
}

impl StyleNumbers {
    /// The numbers for the styles that join those numbered `held`.
    pub fn beside(held: impl IntoIterator<Item = u32>) -> StyleNumbers {
        let mut numbers = StyleNumbers { taken: [false; NAMES.len()], next: Some(FIRST_FREE) };
        for held in held {
            for (taken, (id, _)) in numbers.taken.iter_mut().zip(NAMES) {
                *taken |= id == held;
            }
            numbers.next = numbers.next.and_then(|next| Some(next.max(held.checked_add(1)?)));
        }
        numbers
    }

    /// The number of a new style with the names `name_u` and `name`: that of its name where the number is free, else the next one. `None` when no number is left.
    pub fn take(&mut self, name_u: Option<&str>, name: Option<&str>) -> Option<u32> {
        let own = own_number(name_u, name);
        for (taken, (id, _)) in self.taken.iter_mut().zip(NAMES) {
            if own == Some(id) && !*taken {
                *taken = true;
                return own;
            }
        }
        let next = self.next?;
        self.next = next.checked_add(1);
        Some(next)
    }

    /// Whether `style` has a number from 1 to 4, which is of another name than its own.
    pub fn is_anothers(style: &Style) -> bool {
        (1..=LAST_SHOWN).contains(&style.id) && own_number(style.name_u.as_deref(), style.name.as_deref()) != Some(style.id)
    }

    /// Whether the name of `style` has a number of its own.
    pub fn has_its_own(style: &Style) -> bool {
        own_number(style.name_u.as_deref(), style.name.as_deref()).is_some()
    }

    /// Whether `id` is the number of a name.
    pub fn is_of_a_name(id: u32) -> bool {
        NAMES.iter().any(|(own, _)| *own == id)
    }
}

/// The number of its own that the style of these names has, told by `NameU` where there is one: `Name` may be in another language.
fn own_number(name_u: Option<&str>, name: Option<&str>) -> Option<u32> {
    let held = name_u.or(name)?;
    NAMES.iter().find(|(_, own)| own.eq_ignore_ascii_case(held)).map(|(id, _)| *id)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/parts/style_numbers/tests.rs"]
mod tests;
