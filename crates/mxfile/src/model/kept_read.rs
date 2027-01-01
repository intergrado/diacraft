//! What the reader makes of a kept label beside the style a save would write: a drawing of that one shape, so that the save can compare its text and its rows with what the
//! shape holds now. The rules of the read are the reader's own, not a second copy of them.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList, ShapeType};

use super::contents::{data, text};
use super::drawing::pages::{self, Bounds};
use super::passes::builder::{PageFacts, TextFacts};
use super::{Builder, ShapeOut};
use crate::PaperScale;
use crate::error::DrawioError;
use crate::limits::Limits;
use crate::read::cells::{Cell, CellId, Graph, Link, Role, UserObject};
use crate::read::file::PageSettings;
use crate::read::geom::Pt;
use crate::report::Reading;
use crate::style::{CellKind, Parent};

/// A kept label and what stands around it in the file a save writes.
pub struct LabelSource<'a> {
    /// The kept `value`.
    pub label: &'a str,
    /// The `style` the value is written beside: the keys that say how the text is read.
    pub style: &'a str,
    /// The wrapper's properties, as they are written.
    pub properties: &'a [(String, String)],
    /// The wrapper's `placeholders`.
    pub placeholders: bool,
    /// The scale of the page's paper.
    pub paper: PaperScale,
    /// The page's name and place (from 1), and the drawing's pages.
    pub page_name: &'a str,
    pub page_number: usize,
    pub page_count: usize,
    /// The file's `vars`.
    pub vars: &'a [(String, String)],
}

/// A drawing of one page with one shape of `ID` 1, whose text and rows are what the reader makes of `source`; `None` when the reader refuses it.
pub fn read_label(source: &LabelSource<'_>) -> Option<Document> {
    drawing_of(source).ok()
}

fn drawing_of(source: &LabelSource<'_>) -> Result<Document, DrawioError> {
    let limits = Limits::default();
    let mut reading = Reading::new(&limits);
    let mut doc = Document::empty();
    let mut builder = Builder::new(&mut doc, &limits);
    let id = doc.add_page(None).map_err(|e| DrawioError::too_complex(format!("The drawing cannot take a page: {e}.")))?;
    let cell = cell_of(source);
    let mut graph = Graph::default();
    graph.cells.push(cell.clone());
    let style = builder.styles.resolve(Some(&cell.style), CellKind::Shape, &mut reading)?;
    let paints = style.paints(Parent::Layer);
    let facts = PageFacts {
        position: 0,
        layout: pages::layout(&PageSettings::default(), &Bounds::new()),
        paper: source.paper,
        layered: false,
        hidden_sole_layer: false,
        shadow: false,
        grid: PageSettings::default().grid_size,
        defs: &[],
        text: TextFacts {
            graph: &graph,
            vars: source.vars,
            name: source.page_name,
            number: source.page_number,
            count: source.page_count,
            math: false,
            page_id: id,
        },
    };
    let mut out = ShapeOut::new(1);
    data::write(&mut builder, &mut reading, &mut out, &facts, (&cell, CellId::FIRST))?;
    let input = text::TextIn { cell: &cell, cid: CellId::FIRST, style: &style, paints: &paints, block: text::Block::Label, own: true };
    text::write(&mut builder, &mut reading, &mut out, &facts, input)?;
    out.sheet.fit_string_units();
    let shape = Shape { kind: ShapeType::Shape, sheet: Arc::new(out.sheet), text: out.text, ..Shape::new(1) };
    if let Some(page) = doc.pages.get_mut(0) {
        Arc::make_mut(page).shapes = ShapeList::from_vec(vec![Arc::new(shape)]);
    }
    Ok(doc)
}

/// The cell of a vertex that has the label and the wrapper of `source`.
fn cell_of(source: &LabelSource<'_>) -> Cell {
    let user = UserObject { placeholders: source.placeholders, props: source.properties.to_vec(), ..UserObject::default() };
    Cell {
        id: "1".to_owned(),
        renamed: false,
        parent: None,
        role: Role::Shape,
        depth: 2,
        vertex: true,
        edge: false,
        connectable: None,
        collapsed: false,
        visible: true,
        label: Some(source.label.to_owned()),
        style: source.style.to_owned(),
        source: Link::None,
        target: Link::None,
        user: Some(Box::new(user)),
        geometry: None,
        frame: Pt::default(),
        rect: None,
        made: false,
    }
}
