//! The generator: the stencil files, made from the source as `diacraft_doc::Document`s of masters and written with the native writer. No clock, no network: the same input
//! gives the same bytes.
//!
//! The 253 downloaded crops are made into **five crop stencils of 250**: the table `sets.tsv` says which crop stands in which, and
//! [`LEFT_OUT`] are in none. A crop that is in neither, or a name of the table that is no crop of the download, stops the generator.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, FormulaSlot, Master, RawAttrs, Shape, ShapeList, ShapeType, SharedVec};
use diacraft_native::{Kind, State, WriteOptions};

use super::outline::{Form, areas, polygons_of};
use super::plant::{self, Art, Plant};
use super::{icon, own, source};

pub const CLIPART: &str = "residential-electrical-clipart.diacraft-stencil";

/// The sets table: one line `title TAB crop` for each of the 250.
const SETS_TABLE: &str = include_str!("sets.tsv");

/// The crops of the download that no bundled stencil holds. The download, its index and its CC0 credit keep all 253.
pub const LEFT_OUT: [&str; 3] = ["Cannabis", "Hemp", "Psilocybin Mushroom"];

/// The builds of a crop master that its identities tell apart: the download's picture at the centre of the ring, and a picture of DiaCraft's own.
const PLACED: u8 = 2;
const DRAWN: u8 = 3;

/// The build of the clipart masters whose members are tied to them.
const CLIPART_TIED: u8 = 1;

/// The five, in the order a listing offers them.
pub const SETS: [Set; 5] = [
    Set { id: "crops-flowers", title: "Flowers" },
    Set { id: "crops-field-fibre", title: "Field and Fibre Crops" },
    Set { id: "crops-kitchen-garden", title: "Kitchen Garden" },
    Set { id: "crops-vegetables", title: "Vegetables" },
    Set { id: "crops-fruit", title: "Fruit" },
];

/// One of the five crop stencils: its id, which names its file, and its title, which is the first column of its lines in the table.
pub struct Set {
    pub id: &'static str,
    pub title: &'static str,
}

/// How wide and how high a group is, where it says so.
type Extent = (Option<f64>, Option<f64>);

impl Set {
    /// The name of its file in `assets/stencils/`.
    pub fn file(&self) -> String {
        format!("{}.diacraft-stencil", self.id)
    }

    /// The crops the table puts in it.
    pub fn crops(&self) -> BTreeSet<&'static str> {
        rows().filter(|(title, _)| *title == self.title).map(|(_, crop)| crop).collect()
    }
}

/// The lines of the table.
fn rows() -> impl Iterator<Item = (&'static str, &'static str)> {
    SETS_TABLE.lines().filter_map(|line| line.split_once('\t'))
}

/// Every crop of the download stands in one list or is left out, every list's name is a crop of the download, and no name is in two places.
fn check_sets(crops: &Document) -> Result<(), String> {
    let mut left: BTreeSet<&str> = crops.masters.iter().map(|m| name_of(m)).collect();
    if left.len() != crops.masters.len() {
        return Err("two crops of the download have one name".to_owned());
    }
    if let Some(name) = own::names().find(|name| rows().all(|(_, held)| held != *name)) {
        return Err(format!("{name}: a drawing of ours for a crop that no list holds"));
    }
    for name in rows().map(|(_, name)| name).chain(LEFT_OUT) {
        if !left.remove(name) {
            return Err(format!("{name}: in the table twice, in the table and left out, or no crop of the download"));
        }
    }
    if let Some(name) = left.first() {
        return Err(format!("{name}: a crop of the download that is in no list and is not left out"));
    }
    if let Some((title, name)) = rows().find(|(title, _)| SETS.iter().all(|set| set.title != *title)) {
        return Err(format!("{name}: the table puts it in `{title}`, which is no stencil"));
    }
    Ok(())
}

/// The files, by name: the five crop stencils and the clipart.
pub fn generate() -> Result<Vec<(String, Vec<u8>)>, String> {
    let source = source::read()?;
    check_sets(&source.crops)?;
    let mut files = Vec::with_capacity(SETS.len() + 1);
    for set in &SETS {
        files.push((set.file(), written(&crop_stencil(&source.crops, set, Form::United)?)?));
    }
    files.push((CLIPART.to_owned(), written(&clipart(&source.clipart))?));
    Ok(files)
}

/// The stencil file of `doc`.
pub fn written(doc: &Document) -> Result<Vec<u8>, String> {
    doc.check_limits().map_err(|e| format!("{}: {e}", doc.title))?;
    let options = WriteOptions { kind: Kind::Stencil, written_by: "DiaCraft".to_owned(), ..WriteOptions::default() };
    diacraft_native::write(doc, &State::default(), None, &options).map(|w| w.bytes).map_err(|e| format!("{}: {e}", doc.title))
}

/// An empty document of a stencil with `title`: the root style and no pages.
fn empty(title: &str) -> Document {
    let mut doc = Document::new_blank();
    doc.title = Arc::from(title);
    doc.pages = SharedVec::from_vec(Vec::new());
    doc
}

fn name_of(master: &Master) -> &str {
    master.name.as_deref().unwrap_or("")
}

/// The comment of a downloaded master's group: the source file and CC0-1.0.
fn comment_of(master: &Master) -> Result<String, String> {
    master
        .shapes
        .iter()
        .next()
        .and_then(|s| s.sheet.cell("Comment"))
        .and_then(|c| c.value.as_ref())
        .map(|v| v.text().to_owned())
        .ok_or_else(|| format!("{}: no comment", name_of(master)))
}

/// What a crop master's `UniqueID` and `BaseID` become: a GUID of the version 4 form from the SHA-256 of the download's own and the `build` of the picture ([`PLACED`],
/// [`DRAWN`]), so that the same input gives the same bytes.
fn renewed_guid(was: &str, build: u8) -> String {
    guid_from(&format!("diacraft crop master {build} {was}"))
}

/// What a clipart master's `UniqueID` and `BaseID` become once its groups are tied: a version 4 GUID from the SHA-256 of the download's own and [`CLIPART_TIED`].
fn clipart_guid(was: &str) -> String {
    guid_from(&format!("diacraft clipart master {CLIPART_TIED} {was}"))
}

/// A version 4 GUID from the SHA-256 of `text`.
fn guid_from(text: &str) -> String {
    let hex = source::digest(text.as_bytes()).to_ascii_uppercase();
    let part = |from: usize, to: usize| hex.get(from..to).unwrap_or_default().to_owned();
    // The fourth group begins with the variant, 8 to B.
    let variant = (u8::from_str_radix(&part(16, 17), 16).unwrap_or(0) & 3) | 8;
    format!("{{{}-{}-4{}-{variant:X}{}-{}}}", part(0, 8), part(8, 12), part(13, 16), part(17, 20), part(20, 32))
}

/// One plant master from a downloaded one: its attributes and page, its icon as a PNG, and the shape tree.
fn plant_master(theirs: &Master, form: Form) -> Result<Master, String> {
    let name = name_of(theirs).to_owned();
    let mut of = theirs.clone();
    of.leave_package();
    let drawing = own::layers(&name).transpose().map_err(|e| format!("{name}: {e}"))?;
    // The picture is at the centre of the ring, where an older crop master has it elsewhere, so the master has identities of its own: a drawing that
    // holds the older one keeps it, and a drop adds this one beside it. A picture of ours is another master again.
    let build = if drawing.is_some() { DRAWN } else { PLACED };
    of.unique_id = of.unique_id.as_deref().map(|was| Arc::from(renewed_guid(was, build).as_str()));
    let kept = of.raw.iter().map(|(attr, value)| {
        let value = match attr {
            "BaseID" => renewed_guid(value, build),
            "Prompt" if drawing.is_some() => format!("{name} · {}", own::CREDIT),
            _ => value.to_owned(),
        };
        (attr, value)
    });
    of.raw = RawAttrs::from_pairs(kept);
    if let Some(layers) = drawing {
        of.icon = Some(Arc::from(own::icon(&name)?));
        return plant::master(of, &Plant { variety: &name, comment: own::COMMENT, art: Art::Drawing(&layers) });
    }
    let ico = of.icon.as_deref().ok_or_else(|| format!("{name}: no icon"))?;
    of.icon = Some(Arc::from(icon::png_text(ico).map_err(|e| format!("{name}: {e}"))?.as_str()));
    let areas = areas(&polygons_of(theirs)?, form).map_err(|e| format!("{name}: {e}"))?;
    plant::master(of, &Plant { variety: &name, comment: &comment_of(theirs)?, art: Art::Areas(&areas) })
}

/// A stencil of the downloaded masters that `holds` names, in the order of the download, with their `ID` and the identities [`renewed_guid`] gives.
fn plants(crops: &Document, title: &str, holds: impl Fn(&str) -> bool, form: Form) -> Result<Document, String> {
    let mut doc = empty(title);
    for theirs in crops.masters.iter().filter(|m| holds(name_of(m))) {
        doc.add_master(plant_master(theirs, form)?).map_err(|e| format!("{}: {e}", name_of(theirs)))?;
    }
    Ok(doc)
}

/// The crop stencil `set`.
pub fn crop_stencil(crops: &Document, set: &Set, form: Form) -> Result<Document, String> {
    let wanted = set.crops();
    let doc = plants(crops, set.title, |name| wanted.contains(name), form)?;
    if doc.masters.len() == wanted.len() { Ok(doc) } else { Err(format!("{}: {} masters of {} names", set.title, doc.masters.len(), wanted.len())) }
}

/// All the crops of the five stencils in one document: for the measurements and pictures, which are no files of the program.
pub fn all_crops(crops: &Document, form: Form) -> Result<Document, String> {
    let wanted: BTreeSet<&str> = rows().map(|(_, name)| name).collect();
    plants(crops, "Crops", |name| wanted.contains(name), form)
}

/// The clipart stencil: the 11 downloaded masters, with their styles and faces, and the members of every group tied to it at every depth.
pub fn clipart(theirs: &Document) -> Document {
    let mut doc = theirs.clone();
    doc.title = Arc::from("Residential Electrical Clipart");
    doc.pages = SharedVec::from_vec(Vec::new());
    doc.vsdx = None;
    doc.masters = SharedVec::from_vec(
        theirs
            .masters
            .iter()
            .map(|m| {
                let mut master = (**m).clone();
                master.leave_package();
                if master.shapes.iter().any(|shape| !shape.children.is_empty()) {
                    tie_master(&mut master);
                    renew_master(&mut master);
                }
                Arc::new(master)
            })
            .collect(),
    );
    doc
}

/// Ties every member of every group of `master` at every depth to its group and keeps its number and unit.
fn tie_master(master: &mut Master) {
    let shapes: Vec<Arc<Shape>> = master.shapes.iter().map(|shape| Arc::new(tied_shape(shape, None))).collect();
    master.shapes = ShapeList::from_vec(shapes);
}

/// Gives a changed clipart master the next identities of its own, so an older drawing keeps its copy.
fn renew_master(master: &mut Master) {
    master.unique_id = master.unique_id.as_deref().map(|was| Arc::from(clipart_guid(was).as_str()));
    let kept = master.raw.iter().map(|(attr, value)| {
        let value = if attr == "BaseID" { clipart_guid(value) } else { value.to_owned() };
        (attr, value)
    });
    master.raw = RawAttrs::from_pairs(kept);
}

/// `shape` with its groups' members tied, its own pose tied to the group `parent` when it has one.
fn tied_shape(shape: &Shape, parent: Option<(u32, Extent)>) -> Shape {
    let mut out = shape.clone();
    if !shape.children.is_empty() {
        let extent = (number(shape, "Width"), number(shape, "Height"));
        let children: Vec<Arc<Shape>> = shape.children.iter().map(|child| Arc::new(tied_shape(child, Some((shape.id, extent))))).collect();
        out.children = ShapeList::from_vec(children);
    }
    if let Some((group, extent)) = parent {
        tie_member(&mut out, group, extent);
    }
    out
}

/// Writes the four ties of one member as `tie_to_group` does, leaving a line, a size of a turned member, a member set to reposition only, and a cell with a formula as it is.
fn tie_member(shape: &mut Shape, group: u32, extent: Extent) {
    if shape.del || shape.kind == ShapeType::Guide || is_line(shape) {
        return;
    }
    let half_turn = number(shape, "Angle").unwrap_or(0.0).rem_euclid(std::f64::consts::PI);
    let aligned = half_turn < 1.0e-9 || (std::f64::consts::PI - half_turn) < 1.0e-9;
    let keeps_size = (number(shape, "ResizeMode").unwrap_or(0.0) - 1.0).abs() < 0.5;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, axis, is_size) in [("Width", "Width", true), ("Height", "Height", true), ("PinX", "Width", false), ("PinY", "Height", false)] {
        if is_size && (!aligned || keeps_size) {
            continue;
        }
        let along = if axis == "Width" { extent.0 } else { extent.1 };
        let Some(along) = along else { continue };
        tie_cell(sheet, name, group, axis, along);
    }
}

/// Ties `name` of `sheet` to the group's `axis` extent when it holds a number and no formula.
fn tie_cell(sheet: &mut diacraft_doc::Sheet, name: &str, group: u32, axis: &str, extent: f64) {
    let key = CellName::new(name);
    let Some(current) = sheet.cells.get(&key) else { return };
    if matches!(&current.formula, FormulaSlot::Local(_)) {
        return;
    }
    let Some(value) = current.value.clone() else { return };
    let Some(number) = value.number() else { return };
    let Some(factor) = factor_text(number, extent) else { return };
    let mut cell = Cell::with_formula(&format!("Sheet.{group}!{axis}*{factor}"), Some(value));
    if !matches!(&cell.formula, FormulaSlot::Local(formula) if formula.ast.is_ok()) {
        return;
    }
    cell.unit = current.unit.clone();
    cell.raw = current.raw.clone();
    cell.extra = current.extra.clone();
    sheet.cells.put(name, cell);
}

/// The shortest decimal factor that takes `extent` to `value`, or none.
fn factor_text(value: f64, extent: f64) -> Option<String> {
    if !value.is_finite() || !extent.is_finite() || extent.abs() < 1.0e-9 {
        return None;
    }
    let factor = value / extent;
    if factor == 0.0 {
        return Some("0".to_owned());
    }
    (factor.is_finite() && (1.0e-9..=1.0e6).contains(&factor.abs())).then(|| format!("{factor}"))
}

/// The number a local cell of `shape` holds.
fn number(shape: &Shape, name: &str) -> Option<f64> {
    shape.sheet.cell(name)?.value.as_ref()?.number()
}

/// Whether `shape` is a line: its four end cells are set.
fn is_line(shape: &Shape) -> bool {
    ["BeginX", "BeginY", "EndX", "EndY"].iter().all(|name| shape.sheet.cells.has_end(name))
}
