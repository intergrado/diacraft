//! DiaCraft colour: sRGB colours, theme colour slots, the names and values of DrawingML-style colour transforms (tint, shade, luminance
//! modulation/offset, alpha…), the fixed palette of a colour index, the value of one hexadecimal digit ([`hex_digit`]) and
//! the black or white of letters that name no colour ([`letters_on`]).
//!
//! The colour model is copied from DeckCraft's colour crate (`docs/provenance.md`). Cut: the colour-picker grid and the standard colours,
//! the preset and system colour name lists, which nothing here reads, the dialog wording of `SchemeSlot::label`, which had no user and no
//! test, and the code that applies the transforms: `diacraft-calc` applies those a theme uses with its own code, as
//! says. New: [`fixed_color`], the palette of the integers 0 to 23, and the
//! names of two public colour lists, [`css_named`] (CSS) and [`x11_named`] (X11, as Graphviz reads it), which the readers of other
//! programs' files look colours up in.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod automatic;
mod color_transform;
mod css_names;
mod gradient;
mod hex_digit;
mod palette;
mod rgba;
mod scheme_slot;
mod x11_names;

pub use automatic::{letters_on, middle_of, over_white};
pub use color_transform::ColorTransform;
pub use css_names::lookup as css_named;
pub use gradient::colour_between;
pub use hex_digit::hex_digit;
pub use palette::{FIXED_PALETTE, fixed_color};
pub use rgba::{Rgba, gray_pixels, hsl_sectors, luma};
pub use scheme_slot::SchemeSlot;
pub use x11_names::lookup as x11_named;
