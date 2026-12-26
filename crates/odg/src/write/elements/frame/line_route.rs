//! The route DiaCraft gave a connector, written on its tag: its path, and how far its legs stand from another program's.

use super::Editor;
use crate::read::values::names::Ns;
use crate::write::markup::scan::ScanShape;
use crate::write::splice::attrs::TagEdit;
use crate::write::splice::shapes::route::{self, Seg};
use crate::write::{SaveNote, WriteError};

impl Editor<'_, '_> {
    /// Writes a connector's path and its view box: `svg:d` and `svg:viewBox`, in place, added where the element has none.
    ///
    /// **In a part of ODF 1.0 or 1.1** a connector has neither: the route is its ends, which the frame's write has made, and the schemas
    /// of those versions have no `svg:d` or `svg:viewBox` on a `draw:connector`. Neither is added; one the file has (a file that is not valid for its
    /// version) is taken out, since it describes the route the ends no longer say.
    ///
    /// **`draw:line-skew` goes with the route** (Connectors): the one the file had describes the route the file had, and gives way to the one of `route`, whose page is `height` inches high.
    /// `route` is `None` for a connector with an end that has no name yet: the skew stays as it is then, and [`Editor::set_line_skew`] has to follow.
    ///
    /// **In a part of ODF 1.0 or 1.1 the save says so** ([`SaveNote::RouteDroppedForVersion`], naming the connector at `who`, its page and `ID`): the route the model has is
    /// not in the file, which draws the connector as its reader routes it from the ends.
    pub(crate) fn set_route(
        &mut self,
        shape: &ScanShape,
        (path, view_box): (&str, &str),
        who: (usize, u32),
        route: Option<(&[Seg], f64)>,
    ) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        if let Some((segs, height)) = route {
            let skew = self.skew_on(&tag, segs, who, (height, [None; 2]));
            self.put_skew(&mut tag, skew)?;
        }
        if self.legacy {
            for local in ["d", "viewBox"] {
                if let Some(at) = tag.find(&mut self.scopes, Ns::Svg, local, self.work) {
                    self.charge()?;
                    tag.remove(&mut self.splicer, at)?;
                }
            }
            self.notes.push(SaveNote::RouteDroppedForVersion { page: who.0, shape: who.1 });
            return Ok(());
        }
        for (local, text) in [("d", path), ("viewBox", view_box)] {
            self.charge()?;
            match tag.find(&mut self.scopes, Ns::Svg, local, self.work) {
                Some(at) => tag.set(&mut self.splicer, at, text)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Svg, local, text)?,
            }
        }
        Ok(())
    }

    /// The skew that has another program draw `route`, the route of the connector `id` of the page at `page_at`: `None` for one that program draws so by itself, for one no skew says, and for a
    /// connector whose ends the caller told nothing of. `named` are the glue points its ends name. **A part of ODF 1.0 or 1.1 has none**, as it has no path.
    pub(crate) fn line_skew(&self, route: &[Seg], (page_at, id): (usize, u32), (height, named): (f64, [Option<u32>; 2])) -> Option<String> {
        let page = self.doc.pages.get(page_at).filter(|_| !self.legacy)?;
        route::line_skew(route, height, self.work.route_ends.get(&(page.id, id))?, named)
    }

    /// Writes the skew of the connector `shape` of the file, whose route was written as `route` ([`Editor::set_route`]), now that its ends have names. `named` are the glue points of the ends that
    /// the save writes (`Some(None)` for the whole of a shape); any other end names the one its tag has.
    pub(crate) fn set_line_skew(
        &mut self,
        shape: &ScanShape,
        route: &[Seg],
        who: (usize, u32),
        (height, named): (f64, [Option<Option<u32>>; 2]),
    ) -> Result<(), WriteError> {
        let mut tag = self.tag(shape)?;
        let skew = self.skew_on(&tag, route, who, (height, named));
        self.put_skew(&mut tag, skew)
    }

    /// Writes `skew` on `tag`, in the place of the one it has, and takes that out for `None`. **Once in a save**: the tag is read as the file has it, so one taken out before is still found on it.
    fn put_skew(&mut self, tag: &mut TagEdit<'_>, skew: Option<String>) -> Result<(), WriteError> {
        let held = tag.find(&mut self.scopes, Ns::Draw, "line-skew", self.work);
        if held.is_none() && skew.is_none() {
            return Ok(());
        }
        self.charge()?;
        match (held, skew) {
            (Some(at), Some(skew)) => tag.set(&mut self.splicer, at, &skew),
            (Some(at), None) => tag.remove(&mut self.splicer, at),
            (None, Some(skew)) => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "line-skew", &skew),
            (None, None) => Ok(()),
        }
    }

    /// [`Editor::line_skew`] for the connector of the file whose start tag is `tag`; `None` for one that is not right-angled.
    fn skew_on(&mut self, tag: &TagEdit<'_>, route: &[Seg], who: (usize, u32), (height, named): (f64, [Option<Option<u32>>; 2])) -> Option<String> {
        if self.work.route_ends.is_empty() {
            return None;
        }
        let mut said = |local: &str| tag.find(&mut self.scopes, Ns::Draw, local, self.work).map(|at| tag.text(at).trim().to_owned());
        if said("type").is_some_and(|kind| kind != "standard") {
            return None;
        }
        let mut id = |named: Option<Option<u32>>, local: &str| named.unwrap_or_else(|| said(local)?.parse().ok());
        let named = [id(named[0], "start-glue-point"), id(named[1], "end-glue-point")];
        self.line_skew(route, who, (height, named))
    }
}
