//! What a shape shows of the package: its picture, and **the document its relationship leads to**.
//!
//! An embedded object is a row of the page's part and the part at its target, and the shape names the row by its `Id`. That the file holds the part is not enough ([`Compare::parts`] asks that): a
//! shape whose row leads to its preview picture has lost its document though a copy on another page still leads to it, and one whose row leads to the document of another shape opens the wrong one. So
//! each shape is asked where it leads in the drawing and in the file, and the bytes or the address there are compared, whatever the `Id`s, the rows and the parts are called.
//!
//! **The drawing's rows are the truth of it**: they are held under the name of the page's part, or for the shapes of a copied page under the part they came from
//! ([`diacraft_doc::Shape::rel_source`]). A row that the drawing does not hold, or whose part it does not hold, is asked of nobody. An `.odg` holds an object of a VSDX file as a frame of its own,
//! whose element names the entry with the bytes.
//!
//! **A file that is read in parts** has its rows and parts beside the parts in hand, and its shapes in them: what the shapes of the drawing's page name is found once, and of the file for each part.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::package::{Care, around_shapes, each_named_id, entry_names_of, is_lead, is_object_frame};
use diacraft_doc::{Document, Ext, ForeignData, Format, Part, Rel, Shape, ShapeList};

use super::super::super::class::Class;
use super::super::super::meter::Stop;
use super::super::{Compare, node_cost};

/// The bytes of a part that a step compares.
const BYTES_A_STEP: usize = 4096;

/// What the comparison knows of the leads of the two drawings. Empty for a drawing that holds none, which costs one look at each of its rows.
#[derive(Default)]
pub(in crate::io::check::compare) struct Leads<'d, 'p> {
    /// Whether the rows were looked for: when the first page is compared.
    looked: bool,
    /// The rows and parts of the drawing and of the file; `None` for a drawing with no lead.
    rows: Option<(Rows<'d>, Rows<'d>)>,
    /// The page or master in hand, in the drawing and in the file, or in the part of it that is compared; `None` where the walk of its shapes did not see all of them.
    here: (Option<Sheet<'d>>, Option<Sheet<'p>>),
    /// Whether two parts hold the same bytes, by where each is held: a document that many shapes lead to is compared once.
    same: HashMap<(usize, usize), bool>,
}

/// The leads that a drawing holds, by the part each is of and its `Id`, both in lower case (the first of an `Id` stands), and the parts of its packages by their names in lower case.
struct Rows<'d> {
    leads: HashMap<String, HashMap<String, &'d Rel>>,
    parts: HashMap<(Format, String), &'d Arc<Part>>,
}

/// A page or master in hand: the name of its part, and the relationship `Id`s that each of its shapes names, by where the shape is held.
struct Sheet<'d> {
    part: Option<&'d str>,
    named: HashMap<usize, Vec<&'d str>>,
}

/// Where a shape leads.
#[derive(Clone, Copy)]
enum Goal<'d> {
    /// Outside the package, to an address.
    Outside(&'d str),
    Held(&'d Arc<Part>),
}

/// The page or master to compare: the name of its part, its slot and its shapes.
type Asked<'d, T> = (Option<&'d str>, &'d Ext<T>, &'d ShapeList);

impl<'d> Rows<'d> {
    fn of(doc: &'d Document) -> Rows<'d> {
        let mut leads: HashMap<String, HashMap<String, &'d Rel>> = HashMap::new();
        for row in doc.vsdx.iter().flat_map(|held| held.rels.iter()).filter(|row| is_lead(&row.kind)) {
            leads.entry(row.source.to_ascii_lowercase()).or_default().entry(row.id.to_ascii_lowercase()).or_insert(row);
        }
        let mut parts = HashMap::new();
        for part in doc.parts.iter() {
            parts.entry((part.format, part.name.to_ascii_lowercase())).or_insert(part);
        }
        Rows { leads, parts }
    }

    /// Where the lead `id` of the part `source` goes, and whether it is a picture's. `None` for no lead, and for one to a part that the drawing does not hold.
    fn goal(&self, source: &str, id: &str) -> Option<(Goal<'d>, bool)> {
        let row = *self.leads.get(&source.to_ascii_lowercase())?.get(&id.to_ascii_lowercase())?;
        let goal = if row.external {
            Goal::Outside(&row.target)
        } else {
            let name = diacraft_opc::name::resolve(&row.source, &row.target)?;
            Goal::Held(self.parts.get(&(Format::Vsdx, name.to_ascii_lowercase())).copied()?)
        };
        Some((goal, row.kind.ends_with("/image")))
    }

    /// Where the `Id`s that `shape` names on `sheet` lead, and whether each is a picture's.
    fn goals(&self, sheet: &Sheet<'_>, shape: &Shape) -> Vec<(Goal<'d>, bool)> {
        let Some(source) = sheet.part.or_else(|| shape.rel_source()) else { return Vec::new() };
        sheet.named.get(&address(shape)).into_iter().flatten().filter_map(|id| self.goal(source, id)).collect()
    }

    /// The entries that the frame of an object names.
    fn entries(&self, shape: &Shape) -> Vec<Goal<'d>> {
        if !is_object_frame(shape) {
            return Vec::new();
        }
        let entry = |said: &str| {
            let name = said.trim_start_matches("./").replace("%20", " ").to_ascii_lowercase();
            self.parts.get(&(Format::Odf, name)).copied().map(Goal::Held)
        };
        entry_names_of(shape).unwrap_or_default().into_iter().filter_map(entry).collect()
    }
}

impl<'d, 'p> Compare<'d, 'p> {
    /// Takes in hand the page or master `before` of the drawing and `after` of the file: what each of their shapes names is found in one walk of each.
    pub(in crate::io::check::compare) fn leads_of_sheet<T, U>(&mut self, before: Asked<'d, T>, after: Asked<'p, U>) -> Result<(), Stop>
    where
        T: Default + Clone + PartialEq,
        U: Default + Clone + PartialEq,
    {
        self.leads_of_drawing(before)?;
        self.leads_of_file(after)
    }

    /// Takes in hand the page or master `before` of the drawing. (One past the limits of the walk is asked for nothing: a difference that was not found is none.)
    pub(in crate::io::check::compare) fn leads_of_drawing<T: Default + Clone + PartialEq>(&mut self, before: Asked<'d, T>) -> Result<(), Stop> {
        if !self.leads.looked {
            self.leads.looked = true;
            self.leads.rows = self.rows_of_both()?;
        }
        self.leads.here = (None, None);
        if self.leads.rows.is_some() {
            self.leads.here.0 = self.sheet_in_hand(before)?;
        }
        Ok(())
    }

    /// Takes in hand what the file has for it, or the part of that which is compared.
    pub(in crate::io::check::compare) fn leads_of_file<T: Default + Clone + PartialEq>(&mut self, after: Asked<'p, T>) -> Result<(), Stop> {
        self.leads.here.1 = if self.leads.here.0.is_some() { self.sheet_in_hand(after)? } else { None };
        Ok(())
    }

    /// The rows and parts of the two drawings, each charged before it is looked at; `None` when the drawing holds no lead.
    fn rows_of_both(&mut self) -> Result<Option<(Rows<'d>, Rows<'d>)>, Stop> {
        let (before, after) = (self.before, self.after);
        let rows = |doc: &Document| doc.vsdx.as_deref().map_or(0, |held| held.rels.len());
        self.step(rows(before))?;
        if !before.vsdx.iter().flat_map(|held| held.rels.iter()).any(|row| is_lead(&row.kind)) {
            return Ok(None);
        }
        self.step(rows(before).saturating_add(rows(after)).saturating_add(before.parts.len()).saturating_add(after.parts.len()))?;
        Ok(Some((Rows::of(before), Rows::of(after))))
    }

    /// What each shape of a page or master names; `None` when the walk did not see every shape.
    fn sheet_in_hand<'s, T: Default + Clone + PartialEq>(&mut self, (part, ext, shapes): Asked<'s, T>) -> Result<Option<Sheet<'s>>, Stop> {
        let mut named: HashMap<usize, Vec<&'s str>> = HashMap::new();
        let left = self.meter.left();
        let mut room = left;
        let whole = each_named_id(shapes, &around_shapes(ext), Care::Named, &mut room, &mut |shape, id| {
            named.entry(address(shape)).or_default().push(id);
        });
        self.step(usize::try_from(left.saturating_sub(room)).unwrap_or(usize::MAX))?;
        Ok(whole.then_some(Sheet { part, named }))
    }

    /// What the shape shows: its picture or the preview of its object ([`Compare::foreign`]), and where its relationships lead. A shape is counted once.
    pub(super) fn shown_by_shape(&mut self, before: &Shape, after: &Shape) -> Result<(), Stop> {
        let counted = before.foreign.as_ref().is_some_and(|wanted| self.foreign(wanted, after.foreign.as_deref()));
        if counted {
            return Ok(());
        }
        let Some((drawing, file)) = &self.leads.rows else { return Ok(()) };
        let (Some(here), Some(there)) = &self.leads.here else { return Ok(()) };
        let wanted = drawing.goals(here, before);
        if wanted.is_empty() {
            return Ok(());
        }
        let mut found: Vec<Goal<'d>> = file.goals(there, after).into_iter().map(|(goal, _)| goal).collect();
        let markup = after.ext.get().map_or(0, |data| data.odf.kept.kept.iter().map(|placed| node_cost(&placed.node)).fold(0, usize::saturating_add));
        self.meter.charge(markup);
        self.meter.check()?;
        found.extend(file.entries(after));
        self.step(wanted.len().saturating_mul(found.len()))?;
        for (goal, picture) in wanted {
            let mut there = false;
            for other in &found {
                there = there || self.same_goal(goal, *other)?;
            }
            if !there {
                let class = if picture { Class::Pictures } else { Class::Objects };
                self.count(class, 1, || "the shape leads to something else in the file than in the drawing".to_owned());
                return Ok(());
            }
        }
        Ok(())
    }

    fn same_goal(&mut self, wanted: Goal<'d>, found: Goal<'d>) -> Result<bool, Stop> {
        let (wanted, found) = match (wanted, found) {
            (Goal::Held(wanted), Goal::Held(found)) => (wanted, found),
            (Goal::Outside(wanted), Goal::Outside(found)) => return Ok(wanted == found),
            _ => return Ok(false),
        };
        if Arc::ptr_eq(&wanted.bytes, &found.bytes) {
            return Ok(true);
        }
        if wanted.bytes.len() != found.bytes.len() {
            return Ok(false);
        }
        let key = (Arc::as_ptr(wanted).addr(), Arc::as_ptr(found).addr());
        if let Some(same) = self.leads.same.get(&key) {
            return Ok(*same);
        }
        self.step(wanted.bytes.len().div_ceil(BYTES_A_STEP))?;
        let same = wanted.bytes == found.bytes;
        self.leads.same.insert(key, same);
        Ok(same)
    }

    /// A picture or an object a shape shows, and the paragraphs a picture held. → whether the picture or the object was counted.
    fn foreign(&mut self, before: &ForeignData, after: Option<&ForeignData>) -> bool {
        let object = before.attr("ForeignType") == Some("Object");
        let class = if object { Class::Objects } else { Class::Pictures };
        // **The paragraphs a picture's `draw:image` held** (the words LibreOffice draws on a picture, which the `.odg` reader keeps whole on the picture): each in the file's, or the
        // paragraphs are counted as text that differs.
        if let Some(wanted) = before.ext.get().map(|data| &data.odf.kept).filter(|kept| !kept.is_empty()) {
            let none = diacraft_doc::Passthrough::new();
            let have = after.and_then(|f| f.ext.get()).map_or(&none, |data| &data.odf.kept);
            if !self.nodes_kept(wanted, have) {
                let n = u64::try_from(wanted.len()).unwrap_or(u64::MAX);
                self.count(Class::Text, n, || format!("the {n} paragraphs the picture held are not in the file's"));
            }
        }
        let Some(found) = after else {
            self.count(class, 1, || "the shape shows none in the file".to_owned());
            return true;
        };
        let same_picture = match (&before.picture, &found.picture) {
            (Some(wanted), Some(have)) => Arc::ptr_eq(wanted, have) || wanted.bytes == have.bytes,
            (Some(_), None) => false,
            (None, _) => true,
        };
        let same_kind = !object || found.attr("ForeignType") == Some("Object");
        if same_picture && same_kind {
            return false;
        }
        self.count(class, 1, || if same_kind { "the picture's bytes differ" } else { "it is no object in the file" }.to_owned());
        true
    }
}

/// `leads` for another part of the file, whose shapes are walked anew.
pub(in crate::io::check::compare) fn of_a_part<'d, 'f>(leads: Leads<'d, '_>) -> Leads<'d, 'f> {
    Leads { looked: leads.looked, rows: leads.rows, here: (leads.here.0, None), same: leads.same }
}

/// Where a shape is held, which tells it from every other of the drawing.
fn address(shape: &Shape) -> usize {
    std::ptr::from_ref(shape).addr()
}
