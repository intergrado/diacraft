//! A read-only adapter for legacy DatadiagramML (the 2003/core XML vocabulary).
//!
//! The public file-format introduction's DatadiagramML section defines the old nested
//! ShapeSheet element form, which becomes cells and rows of the existing model:
//! <https://learn.microsoft.com/en-us/office/client-developer/visio/introduction-to-the-visio-file-formatvsdx#similarities-and-differences-with-visio-vdx-schema>.
//! The XML tree reader refuses DTDs and never opens anything named by the input.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

use std::fmt;
use std::sync::Arc;

use diacraft_container::xml::{El, PullLimits, XmlError, XmlLimits, XmlText};
use diacraft_doc::{CellName, DocError, Document, MAX_PAGES, Page};

mod model;

/// The namespace shared by legacy XML drawings, stencils, and templates.
const NAMESPACE: &str = "http://schemas.microsoft.com/visio/2003/core"; // brand-ok: file-format namespace

/// The input, tree strings, and model strings have one budget. The tree and model may live at
/// the same time: allow six times the source bytes for those strings (including UTF-16 decoding),
/// then charge separately for nodes and formulas, regardless of how short their text is.
const SOURCE_FACTOR: u64 = 6;
const ITEM_BYTES: u64 = 2_048;
const FORMULA_NODE_BYTES: u64 = 256;
const MAX_INPUT_BYTES: usize = 32 * 1024 * 1024;
const MAX_XML_ITEMS: usize = 300_000;
const MAX_FORMULA_NODES: usize = 100_000;
const MAX_ROOT_BYTES: usize = 8_192;

/// A legacy document mapped to the supported subset of the model.
#[derive(Debug)]
pub struct Imported {
    pub document: Document,
    /// Elements and constructs outside the subset. Neither their content nor names reach the log.
    pub skipped: usize,
    /// Master-only XML files are presented as pages; this says how many such pages were made.
    pub master_pages: usize,
}

/// Why an import cannot be used as a drawing.
#[derive(Debug)]
pub enum Error {
    WrongRoot,
    TooLarge,
    NoRoom,
    Xml(XmlError),
    Invalid(&'static str),
    Model(DocError),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WrongRoot => f.write_str("the XML root must use the legacy drawing namespace"),
            Self::TooLarge => write!(f, "a legacy XML drawing may use at most {MAX_INPUT_BYTES} input bytes"),
            Self::NoRoom => f.write_str("there is not enough memory to read this legacy XML drawing"),
            Self::Xml(XmlError::Malformed { offset, .. }) => write!(f, "XML is not well-formed or has an unsupported encoding at byte {offset}"),
            Self::Xml(XmlError::EntityRefused { offset, .. }) => write!(f, "an XML declaration or entity is refused at byte {offset}"),
            Self::Xml(error) => error.fmt(f),
            Self::Invalid(message) => f.write_str(message),
            Self::Model(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<XmlError> for Error {
    fn from(error: XmlError) -> Self {
        Self::Xml(error)
    }
}

/// A common namespace context. The first slice reads the root's prefix only and never
/// interprets a locally rebound prefix as if it still belonged to this format.
#[derive(Clone, Copy)]
struct Names<'a> {
    prefix: &'a str,
    declaration: &'a str,
}

impl<'a> Names<'a> {
    fn matches(self, el: &El) -> bool {
        el.prefix() == self.prefix && el.attr(self.declaration).is_none_or(|uri| uri == NAMESPACE)
    }

    fn elements(self, el: &El) -> impl Iterator<Item = &El> {
        el.elements().filter(move |child| self.matches(child))
    }

    fn child<'b>(self, el: &'b El, name: &str) -> Option<&'b El> {
        self.elements(el).find(|child| child.local() == name)
    }
}

fn root_names(root: &El) -> Option<String> {
    if !root.is("VisioDocument") {
        return None;
    }
    let declaration = if root.prefix().is_empty() { "xmlns".to_owned() } else { format!("xmlns:{}", root.prefix()) };
    (root.attr(&declaration) == Some(NAMESPACE)).then_some(declaration)
}

/// Recognises a bounded root tag by its name and namespace, not by the file's extension.
/// The full reader validates the complete XML before returning a drawing.
pub fn sniff(bytes: &[u8]) -> bool {
    let count = bytes.len().min(MAX_ROOT_BYTES);
    // A cut probe can end with up to three bytes of an incomplete UTF-8 character or UTF-16 pair.
    // Try the longest decodable prefix. Never trim a complete input, which must decode as given.
    let trim = if count < bytes.len() { 3 } else { 0 };
    let Some(text) = (0..=trim).find_map(|n| XmlText::new(bytes.get(..count.checked_sub(n)?)?).ok()) else { return false };
    let limits = PullLimits {
        xml: XmlLimits { max_depth: 64, max_nodes: MAX_ROOT_BYTES, max_attr_bytes: MAX_ROOT_BYTES },
        max_document_nodes: MAX_ROOT_BYTES,
    };
    text.pull(&limits, Default::default()).is_ok_and(|(_, root)| root_names(&root).is_some())
}

/// Reads a bounded legacy XML document as a new document within the caller's working allowance.
/// The allowance includes the borrowed source. Neither the source bytes nor a save target enter
/// the imported model.
pub fn read(bytes: &[u8], room: u64) -> Result<Imported, Error> {
    if bytes.len() > MAX_INPUT_BYTES {
        return Err(Error::TooLarge);
    }
    let left = room.checked_sub((bytes.len() as u64).saturating_mul(SOURCE_FACTOR)).ok_or(Error::NoRoom)?;
    let items = usize::try_from((left / 2) / ITEM_BYTES).unwrap_or(usize::MAX).min(MAX_XML_ITEMS);
    let formulas = usize::try_from((left / 2) / FORMULA_NODE_BYTES).unwrap_or(usize::MAX).min(MAX_FORMULA_NODES);
    if items == 0 {
        return Err(Error::NoRoom);
    }
    let limits = XmlLimits { max_depth: 64, max_nodes: items, max_attr_bytes: 8_192 };
    let root = diacraft_container::xml::parse_with(bytes, &limits)
        .map_err(|error| if matches!(error, XmlError::TooManyNodes { .. }) && items < MAX_XML_ITEMS { Error::NoRoom } else { Error::Xml(error) })?;
    let declaration = root_names(&root).ok_or(Error::WrongRoot)?;
    let names = Names { prefix: root.prefix(), declaration: &declaration };
    let mut document = Document::new_blank();
    let blank = document.pages.remove(0).ok_or(Error::Invalid("the blank drawing has no page"))?;
    let skipped = model::read(&root, names, formulas, &mut document, &blank)?;
    let master_pages = if document.pages.is_empty() { show_masters(&mut document, &blank)? } else { 0 };
    document.check_limits().map_err(Error::Model)?;
    Ok(Imported { document, skipped, master_pages })
}

/// Previews and exports need both dimensions, even for a master shown on its own page.
/// Copy only the missing cells and leave the master sheet as it came in.
fn sized_page(mut page: Page, blank: &Page) -> Arc<Page> {
    for name in ["PageWidth", "PageHeight"] {
        if page.sheet.cell(name).is_none()
            && let Some(cell) = blank.sheet.cell(name)
        {
            Arc::make_mut(&mut page.sheet).cells.insert(CellName::new(name), cell.clone());
        }
    }
    Arc::new(page)
}

fn show_masters(document: &mut Document, blank: &Page) -> Result<usize, Error> {
    let mut pages = Vec::new();
    for master in document.masters.iter().filter(|master| !master.shapes.is_empty()) {
        if pages.len() >= MAX_PAGES {
            return Err(Error::Invalid("there are too many legacy stencil masters to show as pages"));
        }
        let id = u32::try_from(pages.len().saturating_add(1)).map_err(|_| Error::Invalid("too many stencil masters"))?;
        let fallback = format!("Master-{id}");
        let mut page = Page::new(id, master.name.as_deref().filter(|name| !name.is_empty()).unwrap_or(&fallback));
        page.sheet = Arc::clone(&master.sheet);
        page.shapes = master.shapes.clone();
        page.connects = master.connects.clone();
        pages.push(sized_page(page, blank));
    }
    if pages.is_empty() {
        return Err(Error::Invalid("there are no pages or editable masters in this legacy XML drawing"));
    }
    let len = pages.len();
    document.pages = diacraft_doc::SharedVec::from_vec(pages);
    Ok(len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namespace_is_exact_and_a_root_probe_accepts_a_prefix() {
        let xml = format!(r#"<v:VisioDocument xmlns:v="{NAMESPACE}"><v:Pages><v:Page ID="0"/></v:Pages></v:VisioDocument>"#);
        assert!(sniff(xml.as_bytes()));
        assert!(read(xml.as_bytes(), u64::MAX).is_ok());
        let utf16: Vec<_> = [0xff, 0xfe].into_iter().chain(xml.encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert!(sniff(&utf16));
        assert!(read(&utf16, u64::MAX).is_ok());
        let wrong = br#"<VisioDocument xmlns="urn:unrelated"/>"#;
        assert!(!sniff(wrong));
        assert!(matches!(read(wrong, u64::MAX), Err(Error::WrongRoot)));
    }

    #[test]
    fn bounded_probe_tolerates_a_split_character_after_the_root() {
        let start = format!(r#"<VisioDocument xmlns="{NAMESPACE}"><Pages><Page ID="1"><!--"#);
        let xml = format!("{start}{}{}--></Page></Pages></VisioDocument>", " ".repeat(MAX_ROOT_BYTES - start.len() - 1), '\u{1F642}');
        assert!(sniff(xml.as_bytes()));
        assert!(read(xml.as_bytes(), u64::MAX).is_ok());

        let xml = format!("{start}{}{}--></Page></Pages></VisioDocument>", " ".repeat(MAX_ROOT_BYTES / 2 - start.len() - 2), '\u{1F642}');
        let utf16: Vec<_> = [0xff, 0xfe].into_iter().chain(xml.encode_utf16().flat_map(u16::to_le_bytes)).collect();
        assert!(sniff(&utf16));
        assert!(read(&utf16, u64::MAX).is_ok());
    }

    #[test]
    fn only_missing_page_dimensions_come_from_a_blank_drawing() {
        let blank = Document::new_blank();
        let defaults = &blank.page(1).unwrap().sheet;
        let xml = format!(
            r#"<VisioDocument xmlns="{NAMESPACE}"><Pages><Page ID="1"><PageSheet><PageProps><PageWidth>17</PageWidth></PageProps></PageSheet></Page></Pages></VisioDocument>"#
        );
        let drawing = read(xml.as_bytes(), u64::MAX).unwrap().document;
        let sheet = &drawing.page(1).unwrap().sheet;
        assert_eq!(sheet.cell("PageWidth").unwrap().value.as_ref().unwrap().number(), Some(17.0));
        assert_eq!(sheet.cell("PageHeight"), defaults.cell("PageHeight"));

        let xml = format!(
            r#"<VisioDocument xmlns="{NAMESPACE}"><Masters><Master ID="4"><Shapes><Shape ID="2"/></Shapes></Master></Masters></VisioDocument>"#
        );
        let drawing = read(xml.as_bytes(), u64::MAX).unwrap().document;
        for name in ["PageWidth", "PageHeight"] {
            assert_eq!(drawing.page(1).unwrap().sheet.cell(name), defaults.cell(name));
            assert!(drawing.master(4).unwrap().sheet.cell(name).is_none());
        }
    }

    #[test]
    fn repeated_shape_text_counts_the_omission() {
        let xml = format!(
            r#"<VisioDocument xmlns="{NAMESPACE}"><Pages><Page ID="1"><Shapes><Shape ID="2"><Text>first</Text><Text>second</Text></Shape></Shapes></Page></Pages></VisioDocument>"#
        );
        let imported = read(xml.as_bytes(), u64::MAX).unwrap();
        assert_eq!(imported.skipped, 1);
    }

    #[test]
    fn repeated_shapes_elements_are_refused_instead_of_losing_shapes() {
        let repeated = r#"<Shapes><Shape ID="2"/></Shapes><Shapes><Shape ID="3"/></Shapes>"#;
        for body in [
            format!(r#"{repeated}<Connects><Connect FromSheet="2" ToSheet="3"/></Connects>"#),
            format!(r#"<Shapes><Shape ID="1" Type="Group">{repeated}</Shape></Shapes>"#),
        ] {
            let xml = format!(r#"<VisioDocument xmlns="{NAMESPACE}"><Pages><Page ID="1">{body}</Page></Pages></VisioDocument>"#);
            let error = read(xml.as_bytes(), u64::MAX).unwrap_err();
            assert!(error.to_string().contains("more than one Shapes element"), "{error}");
        }
    }

    #[test]
    fn unsupported_list_entries_are_counted_without_reading_their_contents() {
        let xml = format!(
            r#"<VisioDocument xmlns="{NAMESPACE}" xmlns:other="urn:other">
            <Pages><other:Page ID="999"/><Page ID="1"/></Pages>
            <Masters><UnsupportedMaster/></Masters>
            <StyleSheets><UnsupportedStyle/></StyleSheets></VisioDocument>"#
        );
        let imported = read(xml.as_bytes(), u64::MAX).unwrap();
        assert_eq!(imported.document.pages.len(), 1);
        assert!(imported.document.masters.is_empty());
        assert_eq!(imported.skipped, 3);
    }

    #[test]
    fn an_import_is_refused_before_building_a_tree_when_its_room_is_gone() {
        let xml = format!(r#"<VisioDocument xmlns="{NAMESPACE}"><Pages><Page ID="1"/></Pages></VisioDocument>"#);
        let error = read(xml.as_bytes(), xml.len() as u64).unwrap_err();
        assert!(error.to_string().contains("not enough memory"), "{error}");
    }
}
