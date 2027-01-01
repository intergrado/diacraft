//! The canvas of a picture, the box the drawing fills in it and the resolution written in the file.

use crate::{MAX_SIDE, PictureError, Pixels};

/// The resolutions a person may type, in pixels to the inch.
const CUSTOM: std::ops::RangeInclusive<f64> = 32.0..=400.0;

/// The resolutions a display or a printer may have.
const RESOLUTION: std::ops::RangeInclusive<f64> = 1.0..=65_535.0;

/// The centimeters in an inch.
const CM_PER_INCH: f64 = 2.54;

/// The resolution of a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Resolution {
    /// The display's pixels to the inch.
    Screen,
    /// The printer's.
    Printer,
    /// The source's: the display's.
    Source,
    /// The person's own, in pixels to the inch.
    Custom {
        /// Across.
        x: f64,
        /// Down.
        y: f64,
    },
}

/// The size of the drawing in a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Size {
    /// The part's own inches.
    Screen,
    /// The part's screen pixels at the printer's resolution.
    Printer,
    /// The part's own inches.
    Source,
    /// The person's own canvas, the drawing fitted inside it.
    Custom {
        /// The canvas's width.
        width: f64,
        /// The canvas's height.
        height: f64,
        /// What `width` and `height` count.
        unit: SizeUnit,
    },
}

/// What a custom size counts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeUnit {
    /// Pixels.
    Pixels,
    /// Centimeters.
    Centimeters,
    /// Inches.
    Inches,
}

/// A rectangle of whole pixels in a canvas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingBox {
    /// The left side.
    pub x: u32,
    /// The top side.
    pub y: u32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

/// The canvas of a picture and where the drawing goes in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SizePlan {
    /// The canvas's width in pixels.
    pub width: u32,
    /// The canvas's height in pixels.
    pub height: u32,
    /// The box the drawing fills.
    pub drawing: DrawingBox,
    /// The resolution written in the file, in pixels to the inch, across and down.
    pub ppi: (f64, f64),
}

impl SizePlan {
    /// The plan of a part that is `inches` wide and high on paper.
    ///
    /// * Source resolution is the screen's. Size Source and Screen are the part's own inches. Size Printer is the part's screen
    ///   pixels at the printer's resolution. A custom size fits the drawing inside, its proportion kept on paper, in the middle.
    /// * A side is inches times resolution to the nearest whole pixel, at least 1.
    ///
    /// # Errors
    ///
    /// A value is out of its range, or the canvas is past the bounds of a picture.
    pub fn of(inches: (f64, f64), resolution: Resolution, size: Size, screen_ppi: f64, printer_ppi: f64) -> Result<Self, PictureError> {
        if ![inches.0, inches.1].iter().all(|side| side.is_finite() && *side > 0.0) {
            return Err(refused("the drawing has no size"));
        }
        if !RESOLUTION.contains(&screen_ppi) || !RESOLUTION.contains(&printer_ppi) {
            return Err(refused("a resolution is 1 to 65,535 pixels to the inch"));
        }
        let ppi = ppi_of(resolution, screen_ppi, printer_ppi)?;
        let (width, height) = canvas_of(inches, size, ppi, (screen_ppi, printer_ppi))?;
        Pixels::check_size(width, height)?;
        let drawing = match size {
            Size::Custom { .. } => fit(inches, (width, height), ppi),
            _ => DrawingBox { x: 0, y: 0, width, height },
        };
        Ok(Self { width, height, drawing, ppi })
    }
}

/// The pixels to the inch of `resolution`, across and down.
fn ppi_of(resolution: Resolution, screen_ppi: f64, printer_ppi: f64) -> Result<(f64, f64), PictureError> {
    match resolution {
        Resolution::Screen | Resolution::Source => Ok((screen_ppi, screen_ppi)),
        Resolution::Printer => Ok((printer_ppi, printer_ppi)),
        Resolution::Custom { x, y } if CUSTOM.contains(&x) && CUSTOM.contains(&y) => Ok((x, y)),
        Resolution::Custom { .. } => Err(refused("a custom resolution is 32 to 400 pixels to the inch each way")),
    }
}

/// The canvas of `size` in whole pixels.
fn canvas_of(inches: (f64, f64), size: Size, ppi: (f64, f64), devices: (f64, f64)) -> Result<(u32, u32), PictureError> {
    let (screen_ppi, printer_ppi) = devices;
    match size {
        Size::Screen | Size::Source => Ok((side(inches.0 * ppi.0)?, side(inches.1 * ppi.1)?)),
        Size::Printer => {
            let on_screen = (side(inches.0 * screen_ppi)?, side(inches.1 * screen_ppi)?);
            let on_paper = (f64::from(on_screen.0) / printer_ppi, f64::from(on_screen.1) / printer_ppi);
            Ok((side(on_paper.0 * ppi.0)?, side(on_paper.1 * ppi.1)?))
        }
        Size::Custom { width, height, unit } => {
            if ![width, height].iter().all(|side| side.is_finite() && *side > 0.0) {
                return Err(refused("a custom width and height are more than 0"));
            }
            let per_unit = match unit {
                SizeUnit::Pixels => (1.0, 1.0),
                SizeUnit::Centimeters => (ppi.0 / CM_PER_INCH, ppi.1 / CM_PER_INCH),
                SizeUnit::Inches => ppi,
            };
            Ok((side(width * per_unit.0)?, side(height * per_unit.1)?))
        }
    }
}

/// A side of `pixels` to the nearest whole pixel, at least 1.
fn side(pixels: f64) -> Result<u32, PictureError> {
    let whole = pixels.round().max(1.0);
    if whole > f64::from(MAX_SIDE) {
        return Err(refused("the picture would be past 16,384 pixels on a side"));
    }
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "a whole number of 1 to 16,384")]
    let whole = whole as u32;
    Ok(whole)
}

/// The box of the drawing in a custom canvas: the largest that keeps the drawing's proportion on paper, in the middle.
fn fit(inches: (f64, f64), canvas: (u32, u32), ppi: (f64, f64)) -> DrawingBox {
    let paper = (f64::from(canvas.0) / ppi.0, f64::from(canvas.1) / ppi.1);
    let scale = (paper.0 / inches.0).min(paper.1 / inches.1);
    let inside = |length: f64, ppi: f64, limit: u32| side(length * scale * ppi).map_or(limit, |pixels| pixels.min(limit));
    let width = inside(inches.0, ppi.0, canvas.0);
    let height = inside(inches.1, ppi.1, canvas.1);
    DrawingBox { x: (canvas.0 - width) / 2, y: (canvas.1 - height) / 2, width, height }
}

fn refused(why: &str) -> PictureError {
    PictureError::Refused(why.to_owned())
}
