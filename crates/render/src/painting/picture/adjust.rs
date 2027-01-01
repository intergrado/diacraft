//! The adjustments of `Image Properties` for a picture of pixels: `Transparency` is
//! drawn, and the others are named as not drawn. A metafile takes none of them.

use diacraft_color::Rgba;
use diacraft_doc::SheetRef;
use vello_cpu::Pixmap;

use crate::cells::read::Cx;

/// The opacity of a picture as decoded, of 255.
pub(super) const OPAQUE: u8 = u8::MAX;

/// The opacity `Transparency` leaves the picture of the shape at `sheet`, of 255: one less the share the cell names, which is held
/// to 0 to 1.
pub(super) fn opacity(cx: &Cx<'_, '_>, sheet: &SheetRef) -> u8 {
    let share = cx.num(sheet, "Transparency").clamp(0.0, 1.0);
    ((1.0 - share) * 255.0).round() as u8
}

/// The names of the cells of the shape at `sheet` that ask for an adjustment which is not drawn, or `None` when each leaves a picture as
/// it is.
pub(super) fn left_out(cx: &Cx<'_, '_>, sheet: &SheetRef) -> Option<String> {
    let moved = |name: &str, neutral: f64| (cx.num_or(sheet, name, neutral).clamp(0.0, 1.0) - neutral).abs() > 1.0e-9;
    // `Gamma` has no stated range, and one of 0 or less skips its step.
    let gamma = cx.num_or(sheet, "Gamma", 1.0);
    let names: Vec<&str> = [
        ("Brightness", moved("Brightness", 0.5)),
        ("Contrast", moved("Contrast", 0.5)),
        ("Gamma", gamma > 0.0 && (gamma - 1.0).abs() > 1.0e-9),
        ("Blur", moved("Blur", 0.0)),
        ("Sharpen", moved("Sharpen", 0.0)),
        ("Denoise", moved("Denoise", 0.0)),
    ]
    .into_iter()
    .filter_map(|(name, asked)| asked.then_some(name))
    .collect();
    (!names.is_empty()).then(|| names.join(", "))
}

/// `byte` times `opacity` of 255, to the nearest.
pub(super) fn scaled(byte: u8, opacity: u8) -> u8 {
    u8::try_from((u16::from(byte) * u16::from(opacity) + 127) / 255).unwrap_or(u8::MAX)
}

/// `image` with the alpha of every pixel scaled to `opacity` of 255. The pixels are premultiplied, so all four bytes of each are
/// scaled, and their colour stays.
pub(super) fn faded_pixmap(image: &Pixmap, opacity: u8) -> Pixmap {
    let mut faded = image.clone();
    for byte in faded.data_as_u8_slice_mut() {
        *byte = scaled(*byte, opacity);
    }
    faded
}

/// `image` lit by `veil` through each pixel's own alpha: its colour takes the light and its alpha stays.
pub(super) fn lit_pixmap(image: &Pixmap, veil: Rgba) -> Pixmap {
    let mut lit = image.clone();
    let v = u32::from(veil.a);
    let veiled = |channel: u8, light: u8, a: u8| {
        let kept = u32::from(channel) * (255 - v);
        let added = u32::from(light) * v * u32::from(a) / 255;
        u8::try_from((kept + added + 127) / 255).unwrap_or(u8::MAX)
    };
    for [r, g, b, a] in lit.data_as_u8_slice_mut().as_chunks_mut::<4>().0 {
        let alpha = *a;
        *r = veiled(*r, veil.r, alpha);
        *g = veiled(*g, veil.g, alpha);
        *b = veiled(*b, veil.b, alpha);
    }
    lit
}

/// `image` as the two pictures of a mask and its colours: its alpha as an opaque grey picture, and its colours made opaque.
pub(super) fn split_pixmap(image: &Pixmap) -> (Pixmap, Pixmap) {
    let (mut grey, mut colour) = (image.clone(), image.clone());
    for ((from, to_grey), to_colour) in image
        .data_as_u8_slice()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(grey.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut())
        .zip(colour.data_as_u8_slice_mut().as_chunks_mut::<4>().0.iter_mut())
    {
        let [r, g, b, a] = *from;
        *to_grey = [a, a, a, u8::MAX];
        let straight = |c: u8| {
            if a == 0 { 0 } else { u8::try_from((u32::from(c) * 255 + u32::from(a) / 2) / u32::from(a)).unwrap_or(u8::MAX) }
        };
        *to_colour = [straight(r), straight(g), straight(b), u8::MAX];
    }
    (grey, colour)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/render/src/painting/picture/adjust/tests.rs"]
mod tests;
