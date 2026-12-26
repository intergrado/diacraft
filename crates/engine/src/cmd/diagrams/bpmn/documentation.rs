//! `bpmn.documentation`, a query: the documentation of a BPMN element, a flow, a lane or a page, as it is stored and as every formatted output shows it.

use diacraft_doc::SheetRef;
use diacraft_report::{Align, Block, Cell, Run, Target, TextKind};
use serde_json::{Map, Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, page_or_first, target_page};
use crate::cmd::{CommandSpec, has_document};
use crate::draw::require_shape;
use crate::draw::shapedata::MAX_READ_BYTES;
use crate::error::{Result, failed};
use crate::solutions::process::documentation;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "bpmn.documentation",
        "Documentation",
        [],
        None,
        "id: whole number, optional, the shape: a BPMN element, a flow or a lane (default: the page itself, whose own documentation is read); page: whole number, optional, the id of the page (default: the first page with the shape, and without a shape \
         the first page that is not a background). Reads the documentation as Markdown and changes nothing. Answers {id, page, text, blocks, plain, links_dropped, pictures}. Its text is what is stored, and blocks is what the \
         formatted outputs show, each {kind, level, number, runs} with kind one of paragraph, heading, quote, code, rule, list_item and table. A run is {text, bold, italic, strike, code, link}, and what is not set is left out. \
         plain is true for a text past a limit, whose blocks are its lines as typed. links_dropped counts the links left as plain words, and pictures those shown as their alternative text. A shape that is no BPMN element and one \
         that holds no documentation answer an empty text and no blocks",
        has_document,
        documentation_of
    )]
}

fn documentation_of(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "bpmn.documentation";
    let id = optional_whole(p, "id", ID)?;
    let page = match id {
        Some(id) => target_page(s, p, &[id], ID)?,
        None => page_or_first(s, p, ID)?,
    };
    let doc = s.document_or(ID)?;
    let sheet = match id {
        Some(id) => SheetRef::Shape(require_shape(doc, page, id).map_err(|e| e.into_engine(ID))?),
        None => SheetRef::Page(page),
    };
    let text = documentation::text_of(doc, &sheet).unwrap_or_default();
    if text.len() > MAX_READ_BYTES {
        return Err(failed(ID, format!("the documentation holds more text than is read at once: at most {MAX_READ_BYTES} bytes")));
    }
    let read = documentation::read(doc, &sheet);
    let blocks: Vec<Value> = read.blocks.iter().map(block).collect();
    Ok(
        json!({"id": id, "page": page, "text": text, "blocks": blocks, "plain": read.plain, "links_dropped": read.links_dropped, "pictures": read.pictures}),
    )
}

fn block(block: &Block) -> Value {
    match block {
        Block::Text { kind, runs: content } => {
            let runs = runs(content);
            match kind {
                TextKind::Paragraph => json!({"kind": "paragraph", "runs": runs}),
                TextKind::Heading { level, .. } => json!({"kind": "heading", "level": level, "runs": runs}),
                TextKind::Quote => json!({"kind": "quote", "runs": runs}),
                TextKind::Code => json!({"kind": "code", "runs": runs}),
                TextKind::ListItem { level, number: Some(number) } => json!({"kind": "list_item", "level": level, "number": number, "runs": runs}),
                TextKind::ListItem { level, number: None } => json!({"kind": "list_item", "level": level, "runs": runs}),
                // A further paragraph of the item above has the item's level.
                TextKind::ListMore { level } => json!({"kind": "paragraph", "level": level, "runs": runs}),
            }
        }
        Block::Table(table) => {
            let align: Vec<&str> = table.columns.iter().map(|column| align(column.align)).collect();
            let rows: Vec<Value> = table.rows.iter().map(|row| cells(row)).collect();
            json!({"kind": "table", "align": align, "header": cells(&table.header), "rows": rows})
        }
        Block::Picture(picture) => json!({"kind": "paragraph", "runs": [{"text": picture.alt}]}),
        Block::Rule => json!({"kind": "rule", "runs": []}),
    }
}

fn align(align: Align) -> &'static str {
    match align {
        Align::Left => "left",
        Align::Center => "center",
        Align::Right => "right",
    }
}

fn cells(row: &[Cell]) -> Value {
    row.iter().map(|cell| runs(&cell.runs)).collect()
}

fn runs(runs: &[Run]) -> Value {
    runs.iter().map(run).collect()
}

/// A run, with its marks only where they are set.
fn run(run: &Run) -> Value {
    let mut out = Map::from_iter([("text".to_owned(), Value::from(run.text.as_str()))]);
    let style = run.style;
    for (name, is_set) in [("bold", style.bold), ("italic", style.italic), ("strike", style.strike), ("code", style.code)] {
        if is_set {
            out.insert(name.to_owned(), Value::Bool(true));
        }
    }
    if let Some(Target::Address(address)) = run.link.as_ref().map(|link| link.target()) {
        out.insert("link".to_owned(), Value::from(address));
    }
    Value::Object(out)
}
