//! The shade of each set of an outline, by the type of the shape and by a letter in its path.

/// The sets of a `quad-bevel` and of the types that go on from it.
const BEVEL: [i8; 5] = [0, 20, -40, -20, 40];

/// The shade, in per cent, of the filled set of the number `set`, from 1, of a shape of the type `ty`: past the end of a type's list its last shade goes on. 0 for a type with no shades.
pub(super) fn of_type(ty: Option<&str>, set: u16) -> i8 {
    let place = usize::from(set).saturating_sub(1);
    let (list, more) = ty.map_or((&[][..], &[][..]), shades);
    list.iter().chain(more).nth(place).or_else(|| more.last()).or_else(|| list.last()).copied().unwrap_or(0)
}

/// The shades of the sets of the type `ty` in their order: a list, and what goes on from it.
fn shades(ty: &str) -> (&'static [i8], &'static [i8]) {
    match ty {
        "can" => (&[0, 40], &[]),
        "cube" => (&[0, 20, -20], &[]),
        "paper" | "smiley" | "horizontal-scroll" | "vertical-scroll" | "mso-spt53" | "mso-spt54" | "mso-spt107" | "mso-spt108" => (&[0, -20], &[]),
        "mso-spt102" | "mso-spt103" | "mso-spt104" | "mso-spt105" => (&[0, -30], &[]),
        "quad-bevel" | "col-502ad400" | "mso-spt189" => (&BEVEL, &[]),
        "col-60da8460" => (&[0, -20, -40, -40, 20, 40], &[]),
        "mso-spt190" => (&BEVEL, &[-40, -20, -20]),
        "mso-spt191" | "mso-spt195" | "mso-spt196" => (&BEVEL, &[-40, -40]),
        "mso-spt192" => (&BEVEL, &[-40, 50, 50]),
        "mso-spt193" | "mso-spt194" | "mso-spt197" | "mso-spt199" | "mso-spt200" => (&BEVEL, &[-40]),
        "mso-spt198" => (&BEVEL, &[-20, -40]),
        _ => (&[], &[]),
    }
}

/// The shade, in per cent, that the command `letter` of a path gives the set it stands in.
pub(in crate::read::elements::custom) fn letter_shade(letter: char) -> Option<i8> {
    Some(match letter {
        'H' => -40,
        'I' => -20,
        'J' => 40,
        'K' => 20,
        _ => return None,
    })
}

/// Whether the letters of a path shade its sets in a shape of the type `ty`: a shape with no type passes them over.
pub(super) fn is_shaded_by_letters(ty: Option<&str>) -> bool {
    ty.is_some_and(|ty| ty == "non-primitive" || ty.starts_with("ooxml-"))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/custom/faces/shades/tests.rs"]
mod tests;
