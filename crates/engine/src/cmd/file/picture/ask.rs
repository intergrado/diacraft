//! What `file.export` is asked for a picture of a drawing: the part, the choices of the type and the devices of the window.

use diacraft_render::LayerRule;
use diacraft_render::export::TextMode;
use serde_json::Value;

use super::Picture;
use super::options::RasterAsk;
use super::scope::Scope;
use crate::Result;
use crate::cmd::file::drawing::Drawing;
use crate::cmd::optional_text;
use crate::error::bad;

/// The pixels to the inch of a screen and of a printer when the caller says none.
const SCREEN_PPI: f64 = 96.0;
const PRINTER_PPI: f64 = 600.0;
/// The most pixels to the inch of a screen or a printer.
const MAX_DEVICE_PPI: f64 = 65_535.0;

/// What a picture is asked to be.
pub(super) struct Ask {
    pub(super) picture: Picture,
    pub(super) scope: Scope,
    /// The choices of a raster picture; none for a vector one.
    pub(super) raster: Option<RasterAsk>,
    /// Whether no choice of the raster picture was named.
    pub(super) options_left_out: bool,
    /// The short form of a custom resolution, each way alike, with no bound of 400.
    pub(super) dpi: Option<f64>,
    pub(super) screen_ppi: f64,
    pub(super) printer_ppi: f64,
    /// Whether the paper is left out, so that what nothing draws is see-through.
    pub(super) see_through: bool,
    pub(super) text: TextMode,
}

impl Ask {
    /// What `p` asks of the picture `drawing` names: a choice the type does not take is refused in words, before anything is drawn.
    pub(super) fn of(cmd: &str, p: &Value, drawing: &Drawing) -> Result<Ask> {
        let picture = drawing.format;
        let scope = Scope::of(p, cmd)?;
        let format = picture.raster();
        let options = p.get("options").filter(|v| !v.is_null());
        if format.is_none() {
            refuse_raster_choices(cmd, p, drawing)?;
        }
        if optional_text(p, "text", cmd)?.is_some() && !matches!(picture, Picture::Svg | Picture::Pdf) {
            return Err(bad(cmd, "`text` is for an SVG or a PDF: a raster picture has only pixels and an EMF keeps its letters"));
        }
        if drawing.transparent && !matches!(picture, Picture::Png | Picture::Gif | Picture::Svg | Picture::Pdf) {
            return Err(bad(cmd, "`transparent` is for a PNG, a GIF, an SVG or a PDF"));
        }
        let raster = match (format, options) {
            (Some(format), Some(options)) => Some(RasterAsk::of(options, format, cmd)?),
            (Some(format), None) => Some(RasterAsk::first(format)),
            (None, _) => None,
        };
        let ask = Ask {
            picture,
            scope,
            raster,
            options_left_out: options.is_none(),
            dpi: drawing.dpi,
            screen_ppi: device(cmd, p, "screen_ppi")?.unwrap_or(SCREEN_PPI),
            printer_ppi: device(cmd, p, "printer_ppi")?.unwrap_or(PRINTER_PPI),
            see_through: drawing.transparent,
            text: drawing.text,
        };
        if let Some(raster) = &ask.raster {
            if drawing.transparent && raster.common.transparent_color.is_some() {
                return Err(bad(cmd, "`transparent` and `options.transparent_color` say two see-through colours: give one"));
            }
            raster.choices.check_see_through(raster.common.transparent_color).map_err(|why| bad(cmd, why.to_string()))?;
        }
        if drawing.dpi.is_some() && options.is_some_and(|o| o.get("resolution").is_some()) {
            return Err(bad(cmd, "`dpi` and `options.resolution` both say the resolution: give one"));
        }
        Ok(ask)
    }

    /// Whether the page is written as it was before any of these choices: a whole page as PNG with no options, SVG or PDF.
    pub(super) fn is_plain_page(&self) -> bool {
        self.scope == Scope::Page
            && match self.picture {
                Picture::Png => self.options_left_out,
                Picture::Svg | Picture::Pdf => true,
                _ => false,
            }
    }

    /// How a picture of this type reads layers and whether it leaves out what does not print ([`Picture::layer_rule`]).
    pub(super) fn layer_rule(&self) -> LayerRule {
        self.picture.layer_rule()
    }
}

/// The choices of a raster picture that a vector one refuses.
fn refuse_raster_choices(cmd: &str, p: &Value, drawing: &Drawing) -> Result<()> {
    if drawing.dpi.is_some() {
        return Err(bad(cmd, "`dpi` is for a raster picture: an SVG is in CSS pixels, a PDF in points and an EMF at its true size"));
    }
    for key in ["options", "screen_ppi", "printer_ppi"] {
        if p.get(key).is_some_and(|v| !v.is_null()) {
            return Err(bad(cmd, format!("`{key}` is for a raster picture: an SVG, a PDF and an EMF take none")));
        }
    }
    Ok(())
}

/// A device's pixels to the inch under `key`.
fn device(cmd: &str, p: &Value, key: &str) -> Result<Option<f64>> {
    let Some(value) = p.get(key).filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    match value.as_f64() {
        Some(n) if (1.0..=MAX_DEVICE_PPI).contains(&n) => Ok(Some(n)),
        _ => Err(bad(cmd, format!("`{key}` must be a number from 1 to {MAX_DEVICE_PPI}"))),
    }
}
