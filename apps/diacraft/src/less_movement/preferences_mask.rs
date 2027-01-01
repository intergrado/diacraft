//! The person's choice about animations as Windows keeps it: a bit of the value `UserPreferencesMask` under `Control Panel\Desktop`.
//!
//! The mask holds one bit for each choice of `SystemParametersInfo` from 0x1000 on, two numbers a choice, the lowest bit first. `SPI_GETCLIENTAREAANIMATION` is 0x1042, which
//! is bit 33: the second bit of the fifth byte. The call itself has no safe binding here, and the value is what it reads when a person signs in.

/// Where the bit of the animations stands: the byte, and the bit in it.
const ANIMATIONS: (usize, u8) = (4, 0b10);

/// Whether the person turned "Animation effects" off. A value that is missing or too short is no wish.
#[cfg(windows)]
pub(super) fn wants_less() -> bool {
    let desktop = windows_registry::CURRENT_USER.open(r"Control Panel\Desktop");
    desktop.and_then(|key| key.get_value("UserPreferencesMask")).is_ok_and(|mask| turns_animations_off(&mask))
}

/// Whether `mask` has the bit of the animations, and has it clear.
fn turns_animations_off(mask: &[u8]) -> bool {
    let (byte, bit) = ANIMATIONS;
    mask.get(byte).is_some_and(|held| held & bit == 0)
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/less_movement/preferences_mask/tests.rs"]
mod tests;
