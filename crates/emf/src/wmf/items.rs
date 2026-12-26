//! The items of the EMF's picture, each written as records of a WMF.

use diacraft_color::Rgba;
use diacraft_metafile::{BitmapItem, Cap, Drawn, Join, Paint, PathItem, Picture, Stroke};
use diacraft_render::export::ExportError;
use kurbo::BezPath;

use super::bitmap::{self, Tint};
use super::clip::{Cut, Cutter};
use super::figures::{Figure, cut_line, cut_polygon, figures, whole, within};
use super::tints::Tints;
use super::units::Units;
use super::writer::{Pen, Writer};
use crate::emf_area::EmfArea;
use crate::limits::MAX_BYTES;
use crate::num::{color_ref, over};

/// Most points of one path: a file of [`MAX_BYTES`] holds no more, each point being two 16-bit words.
const MAX_PATH_POINTS: usize = MAX_BYTES / 4;

/// The WMF being written from the picture.
struct Out {
    writer: Writer,
    cutter: Cutter,
    units: Units,
    paper: [u8; 3],
    /// Whether anything is painted.
    painted: bool,
}

/// A line as a record holds it: its points, and whether it closes.
type Line = (Vec<[i16; 2]>, bool);

impl Out {
    /// The clip the records that follow are written under: an outline has cut the geometry already.
    fn under(&mut self, cut: &Cut) -> Result<(), ExportError> {
        let rect = match cut {
            Cut::Box(r) => Some(self.units.box_of(*r)),
            Cut::Free | Cut::Outline(_) | Cut::Nothing => None,
        };
        self.writer.clip_to(rect)
    }

    /// A path's fill, then its line.
    fn path(&mut self, item: &PathItem, cut: &Cut) -> Result<(), ExportError> {
        let path = self.units.path(&item.path);
        if let Some(fill) = &item.fill {
            let color = solid(&fill.paint)?;
            match cut {
                Cut::Outline(outline) => {
                    let inside = self.cutter.fill(&path, fill.even_odd, outline)?;
                    self.fill(&inside, false, color, cut)?;
                }
                _ => self.fill(&path, fill.even_odd, color, cut)?,
            }
        }
        if let Some(stroke) = &item.stroke {
            self.line(&path, stroke, cut)?;
        }
        Ok(())
    }

    /// Fills a path, already cut by an outline clip if there is one.
    fn fill(&mut self, path: &BezPath, even_odd: bool, color: u32, cut: &Cut) -> Result<(), ExportError> {
        let rings: Vec<Vec<[i16; 2]>> = flat(path)?.iter().map(|f| whole(&cut_polygon(&f.points))).filter(|r| r.len() > 2).collect();
        if rings.is_empty() {
            return Ok(());
        }
        self.under(cut)?;
        self.painted = true;
        self.writer.fill(&rings, even_odd, color)
    }

    /// Draws a line: with a pen, or under an outline clip as the fill of its own outline.
    fn line(&mut self, path: &BezPath, stroke: &Stroke, cut: &Cut) -> Result<(), ExportError> {
        // Every pen of the plain EMF is solid: a dashed line is its outline there.
        if !stroke.dashes.is_empty() {
            return Err(ExportError::Bug("the EMF of the part holds a dashed pen".to_owned()));
        }
        let color = solid(&stroke.paint)?;
        if let Cut::Outline(outline) = cut {
            let inside = self.cutter.line(path, &self.style(stroke), outline)?;
            return self.fill(&inside, false, color, cut);
        }
        let lines = lines(path)?;
        if lines.is_empty() {
            return Ok(());
        }
        self.under(cut)?;
        self.painted = true;
        self.writer.stroke(&lines, self.pen(stroke, color))
    }

    /// The reader's stroke as a line in units.
    fn style(&self, stroke: &Stroke) -> kurbo::Stroke {
        let cap = match stroke.cap {
            Cap::Butt => kurbo::Cap::Butt,
            Cap::Round => kurbo::Cap::Round,
            Cap::Square => kurbo::Cap::Square,
        };
        let join = match stroke.join {
            Join::Miter => kurbo::Join::Miter,
            Join::Round => kurbo::Join::Round,
            Join::Bevel => kurbo::Join::Bevel,
        };
        kurbo::Stroke::new(stroke.width * self.units.per_pixel).with_caps(cap).with_join(join).with_miter_limit(stroke.miter_limit)
    }

    /// The pen of a stroke: its width in whole units, its cap and its join (MS-WMF §2.1.1.23).
    #[expect(clippy::cast_possible_truncation, reason = "the width is clamped to the range of an i16 first")]
    fn pen(&self, stroke: &Stroke, color: u32) -> Pen {
        let cap = match stroke.cap {
            Cap::Butt => 0x0200,
            Cap::Round => 0,
            Cap::Square => 0x0100,
        };
        let join = match stroke.join {
            Join::Miter => 0x2000,
            Join::Round => 0,
            Join::Bevel => 0x1000,
        };
        let width = (stroke.width * self.units.per_pixel).round().clamp(1.0, f64::from(i16::MAX)) as i16;
        Pen { style: cap | join, width, color }
    }

    /// A picture, with the tints that lie over it.
    fn bitmap(&mut self, item: &BitmapItem, clip: &[(BezPath, bool)], cut: &Cut, tints: &[&Tint]) -> Result<(), ExportError> {
        let Some(placed) = bitmap::place(item, self.units, clip, tints, self.paper)? else {
            return Ok(());
        };
        let [left, top, right, bottom] = self.units.box_of(placed.dest);
        let side = |v: u32| i16::try_from(v).map_err(|_| ExportError::Bug("a picture's side past 16 bits".to_owned()));
        let size = [side(placed.width)?, side(placed.height)?];
        if right <= left || bottom <= top {
            return Ok(());
        }
        self.under(cut)?;
        self.painted = true;
        self.writer.bitmap([left, top, right.saturating_sub(left), bottom.saturating_sub(top)], size, &placed.dib)
    }
}

/// The WMF of the picture the reader made of the EMF of `area`.
pub(super) fn write(picture: &Picture, area: &EmfArea, paper: Option<Rgba>) -> Result<Vec<u8>, ExportError> {
    let units = Units::new(area.right - area.left, area.top - area.bottom);
    let clips: Vec<Vec<(BezPath, bool)>> =
        picture.clips.iter().map(|c| c.parts.iter().map(|p| (units.path(&p.path), p.even_odd)).collect()).collect();
    let mut cutter = Cutter::default();
    let cuts = clips.iter().map(|parts| cutter.cut_of(parts)).collect::<Result<Vec<Cut>, ExportError>>()?;
    let paper = paper.map_or(Rgba::WHITE, |p| over(p, Rgba::WHITE));
    let mut out = Out { writer: Writer::new(units.window, MAX_BYTES)?, cutter, units, paper: [paper.r, paper.g, paper.b], painted: false };

    let tints = Tints::find(picture, units, &clips)?;
    for (at, item) in picture.items.iter().enumerate() {
        let index = item.clip as usize;
        let (Some(cut), Some(clip)) = (cuts.get(index), clips.get(index)) else {
            return Err(ExportError::Bug("an item of the EMF names a clip it does not hold".to_owned()));
        };
        if matches!(cut, Cut::Nothing) || tints.used(at) {
            continue;
        }
        match &item.drawn {
            Drawn::Path(path) => out.path(path, cut)?,
            Drawn::Bitmap(b) => out.bitmap(b, clip, cut, &tints.over(at))?,
            Drawn::Text(_) => return Err(ExportError::Bug("the EMF of the part holds text".to_owned())),
        }
    }
    if !out.painted {
        return Err(ExportError::Encode(crate::NOTHING_DRAWN.to_owned()));
    }
    out.writer.finish(units.inch)
}

/// The figures of a path, flat.
fn flat(path: &BezPath) -> Result<Vec<Figure>, ExportError> {
    figures(path, MAX_PATH_POINTS).ok_or_else(|| ExportError::TooLarge(format!("the WMF picture would pass {MAX_BYTES} bytes")))
}

/// The lines of a path as records hold them: each with whether it closes. A closed figure cut at the edge of 16 bits is open pieces.
fn lines(path: &BezPath) -> Result<Vec<Line>, ExportError> {
    let mut out = Vec::new();
    for mut figure in flat(path)? {
        if figure.closed && figure.points.iter().all(|p| within(*p)) {
            out.push((whole(&figure.points), true));
            continue;
        }
        if figure.closed {
            figure.points.extend(figure.points.first().copied());
        }
        out.extend(cut_line(&figure.points).iter().map(|piece| (whole(piece), false)));
    }
    out.retain(|(points, _)| points.len() > 1);
    Ok(out)
}

/// The plain EMF of the part has solid paints only: its gradients are bands already.
fn solid(paint: &Paint) -> Result<u32, ExportError> {
    match paint {
        Paint::Solid([r, g, b, _]) => Ok(color_ref(Rgba { r: *r, g: *g, b: *b, a: 255 })),
        Paint::Linear(_) | Paint::Radial(_) | Paint::Boundary(_) => Err(ExportError::Bug("the EMF of the part holds a gradient".to_owned())),
    }
}
