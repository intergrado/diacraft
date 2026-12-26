//! A raster picture of a part of a page: drawn at the size the choices give, then written as its type.

use std::collections::HashSet;

use diacraft_color::Rgba;
use diacraft_picture::{Pixels, Resolution, Rotation, Size, SizePlan};
use diacraft_render::Renderer;
use diacraft_render::export::{AreaRequest, Exported, area_pixels, encode_png};

use super::ask::Ask;
use super::options::RasterAsk;
use super::part::Part;
use crate::Result;
use crate::error::{bad, export_failed, failed};

/// The most colours tried for the one that marks what nothing drew.
const MARKS: u32 = 4096;

/// The picture of `part` as `ask` wants it, with its pixels to the inch across and down.
pub(super) fn draw(cmd: &str, renderer: &mut Renderer, part: &Part, ask: &Ask) -> Result<(Exported, (f64, f64))> {
    let Some(raster) = &ask.raster else {
        return Err(failed(cmd, "the picture has no choices"));
    };
    let plan = plan(cmd, part, raster, ask)?;
    let request = AreaRequest {
        part: part.rect(),
        canvas: (plan.width, plan.height),
        drawing: (plan.drawing.x, plan.drawing.y, plan.drawing.width, plan.drawing.height),
        paper: (!ask.see_through).then(|| {
            let [r, g, b] = raster.common.background;
            Rgba { r, g, b, a: 255 }
        }),
    };
    let mut drawn = area_pixels(renderer, &part.view, part.page, &request).map_err(|why| export_failed(cmd, &why, || why.to_string()))?;
    let plain_png = ask.options_left_out && ask.picture == super::Picture::Png;
    if plain_png {
        let bytes = encode_png(plan.width, plan.height, &drawn.rgba, Some(plan.ppi.0)).map_err(|why| export_failed(cmd, &why, || why.to_string()))?;
        let exported = Exported { bytes, width: plan.width, height: plan.height, skipped: drawn.skipped, hidden_shapes: 0 };
        return Ok((exported, plan.ppi));
    }
    let mut common = raster.common;
    if ask.see_through {
        common.transparent_color = Some(mark_untouched(&mut drawn.rgba, common.background));
    }
    let pixels = Pixels::new(plan.width, plan.height, drawn.rgba, plan.ppi).map_err(|why| bad(cmd, why.to_string()))?;
    let bytes = diacraft_picture::write::picture(pixels, &common, &raster.choices).map_err(|why| bad(cmd, why.to_string()))?;
    let turned = common.rotation != Rotation::None;
    let (width, height) = if turned { (plan.height, plan.width) } else { (plan.width, plan.height) };
    let ppi = if turned { (plan.ppi.1, plan.ppi.0) } else { plan.ppi };
    Ok((Exported { bytes, width, height, skipped: drawn.skipped, hidden_shapes: 0 }, ppi))
}

/// The size of the picture in pixels and the box of the drawing in it. A `dpi` is a resolution each way alike with no bound: a screen's,
/// and the size at the printer is then worked out from the screen's own pixels first.
fn plan(cmd: &str, part: &Part, raster: &RasterAsk, ask: &Ask) -> Result<SizePlan> {
    let mut inches = (part.width, part.height);
    let (mut resolution, mut size, mut screen) = (raster.resolution, raster.size, ask.screen_ppi);
    if let Some(dpi) = ask.dpi {
        if size == Size::Printer {
            let at_printer = |side: f64| (side * ask.screen_ppi).round().max(1.0) / ask.printer_ppi;
            (inches, size) = ((at_printer(part.width), at_printer(part.height)), Size::Source);
        }
        (resolution, screen) = (Resolution::Screen, dpi);
    }
    SizePlan::of(inches, resolution, size, screen, ask.printer_ppi).map_err(|why| bad(cmd, why.to_string()))
}

/// Gives every pixel that nothing drew a colour that no drawn pixel has, and lays the others on `background`: the see-through colour of a
/// picture whose background is to be left out. A white fill stays white. With every colour tried taken, the background is the colour.
fn mark_untouched(rgba: &mut [u8], background: [u8; 3]) -> [u8; 3] {
    let lay = |c: u8, a: u32, under: u8| u8::try_from((u32::from(c) * a + u32::from(under) * (255 - a) + 127) / 255).unwrap_or(u8::MAX);
    for pixel in rgba.as_chunks_mut::<4>().0 {
        let [r, g, b, a] = *pixel;
        if a > 0 && a < 255 {
            let a = u32::from(a);
            *pixel = [lay(r, a, background[0]), lay(g, a, background[1]), lay(b, a, background[2]), 255];
        }
    }
    let used: HashSet<[u8; 3]> = rgba.as_chunks::<4>().0.iter().filter(|p| p[3] != 0).map(|p| [p[0], p[1], p[2]]).collect();
    let mark = (0..MARKS)
        .map(|k| {
            let [_, _, high, low] = k.to_be_bytes();
            [255 - high, low, 255 - low]
        })
        .find(|c| !used.contains(c))
        .unwrap_or(background);
    for pixel in rgba.as_chunks_mut::<4>().0 {
        if pixel[3] == 0 {
            *pixel = [mark[0], mark[1], mark[2], 255];
        }
    }
    mark
}
