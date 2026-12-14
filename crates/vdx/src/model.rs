//! Converts the supported nested ShapeSheet elements to the document's ordinary sheets.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{
    Cell, CellName, Cells, Connect, Connects, Document, Links, Master, Page, Row, Section, Shape, ShapeList, ShapeType, Sheet, Style, Text, TextPart,
};

use super::{Error, Names};

/// The legacy direct-cell groups. Their children name the same cells as the current
/// model; the wrapper is not a section with independently addressable rows.
const DIRECT_GROUPS: &[&str] = &[
    "XForm",
    "XForm1D",
    "TextXForm",
    "PageProps",
    "Line",
    "Fill",
    "TextBlock",
    "Protection",
    "Misc",
    "Layout",
    "PageLayout",
    "PrintProps",
    "StyleProp",
    "LayerMem",
    "Group",
    "Image",
    "Event",
    "GlueInfo",
];

/// Legacy repeated elements and the current ShapeSheet section each belongs to.
const REPEATED_GROUPS: &[(&str, &str)] = &[
    ("Char", "Character"),
    ("Para", "Paragraph"),
    ("Tabs", "Tabs"),
    ("Connection", "Connection"),
    ("Field", "Field"),
    ("Prop", "Property"),
    ("User", "User"),
    ("Hyperlink", "Hyperlink"),
    ("Scratch", "Scratch"),
    ("Control", "Control"),
    ("Layer", "Layer"),
];

const GEOMETRY_FLAGS: &[&str] = &["NoFill", "NoLine", "NoShow", "NoSnap", "NoQuickDrag"];
const GEOMETRY_ROWS: &[&str] =
    &["MoveTo", "LineTo", "ArcTo", "EllipticalArcTo", "Ellipse", "InfiniteLine", "PolylineTo", "NURBSTo", "SplineStart", "SplineKnot"];

pub(super) fn read(root: &El, names: Names<'_>, formulas: usize, document: &mut Document, blank: &Page) -> Result<usize, Error> {
    let mut reader = Reader { names, formulas, skipped: 0 };
    document.title = Arc::from("");
    let mut pages = BTreeSet::new();
    let mut masters = BTreeSet::new();
    let mut styles = BTreeSet::new();
    for child in root.elements() {
        if !names.matches(child) {
            reader.skip();
            continue;
        }
        match child.local() {
            "Pages" => {
                for el in child.elements() {
                    if !reader.known_entry(el, "Page") {
                        continue;
                    }
                    let id = unique_id(el, &mut pages, "a legacy page needs a unique numeric ID")?;
                    let page = reader.page(el, id)?;
                    document.pages.push(super::sized_page(page, blank));
                }
            }
            "Masters" => {
                for el in child.elements() {
                    if !reader.known_entry(el, "Master") {
                        continue;
                    }
                    let id = unique_id(el, &mut masters, "a legacy master needs a unique numeric ID")?;
                    let master = reader.master(el, id)?;
                    document.masters.push(Arc::new(master));
                }
            }
            "StyleSheets" => {
                for el in child.elements() {
                    if !reader.known_entry(el, "StyleSheet") {
                        continue;
                    }
                    let id = unique_id(el, &mut styles, "a legacy style needs a unique numeric ID")?;
                    let style = Arc::new(Style {
                        id,
                        name: string(el, "Name"),
                        name_u: string(el, "NameU"),
                        sheet: Arc::new(reader.sheet(el)),
                        ..Style::default()
                    });
                    if id == 0 {
                        document.styles.set(0, style).map_err(|_| Error::Invalid("the root style is not there"))?;
                    } else {
                        document.styles.push(style);
                    }
                }
            }
            "DocumentSheet" => document.sheet = Arc::new(reader.sheet(child)),
            "DocumentProperties" => {
                if let Some(title) = names.child(child, "Title") {
                    document.title = Arc::from(title.text());
                }
                reader.skipped = reader.skipped.saturating_add(child.elements().filter(|el| el.local() != "Title" || !names.matches(el)).count());
            }
            _ => reader.skip(),
        }
    }
    Ok(reader.skipped)
}

struct Reader<'a> {
    names: Names<'a>,
    formulas: usize,
    skipped: usize,
}

impl Reader<'_> {
    fn skip(&mut self) {
        self.skipped = self.skipped.saturating_add(1);
    }

    fn known_entry(&mut self, el: &El, local: &str) -> bool {
        let known = self.names.matches(el) && el.local() == local;
        if !known {
            self.skip();
        }
        known
    }

    fn page(&mut self, el: &El, id: u32) -> Result<Page, Error> {
        let fallback = format!("Page-{id}");
        let mut page = Page::new(id, el.attr("Name").or_else(|| el.attr("NameU")).filter(|name| !name.is_empty()).unwrap_or(&fallback));
        page.name_u = string(el, "NameU");
        page.background = flag(el, "Background");
        page.back_page = number(el, "BackPage");
        let (sheet, shapes, connects) = self.part(el)?;
        page.sheet = sheet;
        page.shapes = shapes;
        page.connects = connects;
        Ok(page)
    }

    fn master(&mut self, el: &El, id: u32) -> Result<Master, Error> {
        let (sheet, shapes, connects) = self.part(el)?;
        Ok(Master {
            id,
            name: string(el, "Name"),
            name_u: string(el, "NameU"),
            unique_id: string(el, "UniqueID"),
            pattern_flags: number(el, "PatternFlags"),
            sheet,
            shapes,
            connects,
            ..Master::default()
        })
    }

    fn part(&mut self, el: &El) -> Result<(Arc<Sheet>, ShapeList, Connects), Error> {
        let names = self.names;
        let mut sheet = Sheet::default();
        let mut shapes = None;
        let mut connects = Vec::new();
        let mut ids = BTreeSet::new();
        for child in el.elements() {
            if !names.matches(child) {
                self.skip();
                continue;
            }
            match child.local() {
                "PageSheet" => sheet = self.sheet(child),
                "Shapes" => {
                    if shapes.is_some() {
                        return Err(Error::Invalid("a legacy page or master cannot contain more than one Shapes element"));
                    }
                    shapes = Some(self.shapes(child, &mut ids)?);
                }
                "Connects" => {
                    for connect in child.elements() {
                        if !self.known_entry(connect, "Connect") {
                            continue;
                        }
                        let (Some(from_sheet), Some(to_sheet)) = (number(connect, "FromSheet"), number(connect, "ToSheet")) else {
                            self.skip();
                            continue;
                        };
                        connects.push(Connect {
                            from_sheet,
                            from_cell: string(connect, "FromCell"),
                            from_part: number(connect, "FromPart"),
                            to_sheet,
                            to_cell: string(connect, "ToCell"),
                            to_part: number(connect, "ToPart"),
                            ..Connect::default()
                        });
                    }
                }
                _ => self.skip(),
            }
        }
        // Keep only links between shapes that this adapter actually read.
        connects.retain(|connect| {
            let exists = ids.contains(&connect.from_sheet) && ids.contains(&connect.to_sheet);
            if !exists {
                self.skip();
            }
            exists
        });
        Ok((Arc::new(sheet), shapes.unwrap_or_default(), Connects::from_vec(connects)))
    }

    fn shapes(&mut self, el: &El, ids: &mut BTreeSet<u32>) -> Result<ShapeList, Error> {
        let mut shapes = ShapeList::new();
        for child in el.elements() {
            if !self.known_entry(child, "Shape") {
                continue;
            }
            let id = unique_id(child, ids, "a legacy shape needs a unique numeric ID within its page or master")?;
            let mut lists = self.names.elements(child).filter(|el| el.local() == "Shapes");
            let list = lists.next();
            if lists.next().is_some() {
                return Err(Error::Invalid("a legacy shape cannot contain more than one Shapes element"));
            }
            let children = list.map_or_else(|| Ok(ShapeList::new()), |items| self.shapes(items, ids))?;
            let mut labels = self.names.elements(child).filter(|el| el.local() == "Text");
            let text = labels.next().map(|text| Arc::new(self.text(text)));
            // A shape has one text block. Count any further blocks that cannot be kept.
            self.skipped = self.skipped.saturating_add(labels.count());
            shapes.push(Arc::new(Shape {
                id,
                name: string(child, "Name"),
                name_u: string(child, "NameU"),
                kind: ShapeType::read(child.attr("Type")),
                master: number(child, "Master"),
                master_shape: number(child, "MasterShape"),
                del: flag(child, "Del"),
                text,
                children,
                sheet: Arc::new(self.sheet(child)),
                ..Shape::default()
            }));
        }
        Ok(shapes)
    }

    fn text(&mut self, el: &El) -> Text {
        let mut parts = Vec::new();
        for node in &el.children {
            match node {
                Node::Text(text) | Node::CData(text) => parts.push(TextPart::Chars(Arc::from(text.as_str()))),
                Node::El(child) if self.names.matches(child) => {
                    let marker = number(child, "IX").and_then(|ix| match child.local() {
                        "cp" => Some(TextPart::Cp(ix)),
                        "pp" => Some(TextPart::Pp(ix)),
                        "tp" => Some(TextPart::Tp(ix)),
                        "fld" => Some(TextPart::Fld { ix, text: Arc::from(child.text()) }),
                        _ => None,
                    });
                    if let Some(part) = marker {
                        parts.push(part);
                    } else {
                        self.skip();
                    }
                }
                Node::El(_) => self.skip(),
                Node::Comment(_) | Node::Pi { .. } => {}
            }
        }
        Text { parts, ..Text::default() }
    }

    fn sheet(&mut self, el: &El) -> Sheet {
        let mut sheet = Sheet {
            links: Links { line: number(el, "LineStyle"), fill: number(el, "FillStyle"), text: number(el, "TextStyle") },
            ..Sheet::default()
        };
        let mut repeated: Vec<Section> = Vec::new();
        let mut geometry = 0u32;
        for child in el.elements() {
            if !self.names.matches(child) {
                self.skip();
                continue;
            }
            let name = child.local();
            if name == "Geom" {
                let ix = number(child, "IX").unwrap_or(geometry);
                geometry = geometry.saturating_add(1);
                sheet.sections.push(Arc::new(self.geometry(child, ix)));
            } else if DIRECT_GROUPS.contains(&name) {
                self.cells(child, &mut sheet.cells);
            } else if let Some((_, section_name)) = REPEATED_GROUPS.iter().find(|(old, _)| *old == name) {
                let slot = repeated.iter().position(|section| section.name.as_str() == *section_name);
                let section = if let Some(section) = slot.and_then(|slot| repeated.get_mut(slot)) {
                    section
                } else {
                    repeated.push(Section::new(section_name, None));
                    // A push has just succeeded, but do not assume there is always a tail.
                    let Some(section) = repeated.last_mut() else { continue };
                    section
                };
                let fallback = u32::try_from(section.rows.len()).unwrap_or(u32::MAX);
                section.rows.push(Arc::new(self.row(child, fallback, None)));
            } else if matches!(name, "Shapes" | "Text") {
                // Both belong to the owning shape, not to its sheet.
            } else {
                self.skip();
            }
        }
        sheet.sections.extend(repeated.into_iter().map(Arc::new));
        sheet
    }

    fn geometry(&mut self, el: &El, ix: u32) -> Section {
        let mut section = Section::new("Geometry", Some(ix));
        section.del = flag(el, "Del");
        for child in el.elements() {
            let name = child.local();
            if !self.names.matches(child) {
                self.skip();
            } else if GEOMETRY_FLAGS.contains(&name) {
                self.cell(child, &mut section.cells);
            } else if GEOMETRY_ROWS.contains(&name) {
                let fallback = u32::try_from(section.rows.len()).unwrap_or(u32::MAX).saturating_add(1);
                section.rows.push(Arc::new(self.row(child, fallback, Some(name))));
            } else {
                self.skip();
            }
        }
        section
    }

    fn row(&mut self, el: &El, fallback: u32, kind: Option<&str>) -> Row {
        let mut row = Row {
            name: string(el, "NameU").or_else(|| string(el, "Name")),
            ix: Some(number(el, "IX").unwrap_or(fallback)),
            row_type: kind.map(Arc::from),
            del: flag(el, "Del"),
            ..Row::default()
        };
        self.cells(el, &mut row.cells);
        row
    }

    fn cells(&mut self, el: &El, cells: &mut Cells) {
        for child in el.elements() {
            if self.names.matches(child) && child.elements().next().is_none() {
                self.cell(child, cells);
            } else {
                self.skip();
            }
        }
    }

    fn cell(&mut self, el: &El, cells: &mut Cells) {
        let text = el.text();
        // Numeric caches may be indented in legacy XML; the model reads the same
        // number without the indentation. Do not trim strings, including string units.
        let unit = el.attr("Unit").or_else(|| el.attr("U"));
        let trimmed = text.trim();
        let value = if unit != Some("STR") && trimmed.parse::<f64>().is_ok() { trimmed } else { text.as_str() };
        let value = (!value.is_empty()).then_some(value);
        let cell = Cell::read(el.attr("F"), value, unit, el.attr("E"), &mut self.formulas);
        cells.insert(CellName::new(el.local()), cell);
    }
}

fn unique_id(el: &El, seen: &mut BTreeSet<u32>, message: &'static str) -> Result<u32, Error> {
    number(el, "ID").filter(|id| seen.insert(*id)).ok_or(Error::Invalid(message))
}

fn number(el: &El, name: &str) -> Option<u32> {
    el.attr(name)?.parse().ok()
}

fn string(el: &El, name: &str) -> Option<Arc<str>> {
    el.attr(name).map(Arc::from)
}

fn flag(el: &El, name: &str) -> bool {
    matches!(el.attr(name), Some("1" | "true"))
}
