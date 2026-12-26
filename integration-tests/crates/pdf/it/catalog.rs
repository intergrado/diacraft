//! What the catalog of a PDF holds beside its pages, read with the shared reader, which knows nothing of the writer: the bookmarks, the links of each page, the structure tree and the
//! language.

use std::sync::Arc;

use craft_pdf::syntax::Pdf;
use craft_pdf::syntax::object::{Array, Dict, MaybeRef, Name, ObjRef, Object, ObjectIdentifier, String as PdfString};

use crate::readback::text_string;

/// A file opened for its structure.
pub struct Catalog {
    pdf: Pdf,
    /// The object of each page, in order.
    pages: Vec<ObjRef>,
}

/// A bookmark.
#[derive(Debug)]
pub struct Bookmark {
    pub words: String,
    /// The page it goes to, counted from 0.
    pub page: usize,
    /// Its depth: 0 for one at the top.
    pub depth: usize,
    /// Whether a reader shows what stands under it.
    pub open: bool,
}

/// A link annotation.
#[derive(Debug)]
pub struct LinkFound {
    /// Its box in points, the origin at the page's lower left corner.
    pub rect: [f32; 4],
    /// The address it opens.
    pub address: Option<String>,
    /// The page it goes to, counted from 0, and the height there, in points from the foot of the page.
    pub page: Option<(usize, f32)>,
    /// What a screen reader says of it.
    pub words: String,
}

/// An element of the structure tree.
#[derive(Debug, Default)]
pub struct Element {
    pub role: String,
    pub title: Option<String>,
    pub alt: Option<String>,
    /// What it says in place of the characters in it.
    pub actual: Option<String>,
    /// The scope of a table head.
    pub scope: Option<String>,
    pub children: Vec<Element>,
    /// How many marked sequences and annotations it holds itself.
    pub leaves: usize,
    /// The numbers of the marked sequences it holds itself, on their page.
    pub marks: Vec<i32>,
}

impl Catalog {
    pub fn open(bytes: &[u8]) -> Catalog {
        let pdf = craft_pdf::open(Arc::new(bytes.to_vec()), None).expect("the PDF opens");
        let mut catalog = Catalog { pdf, pages: Vec::new() };
        let tree = catalog.root().get_ref("Pages").expect("a page tree");
        let mut pages = Vec::new();
        catalog.walk_pages(tree, &mut pages);
        catalog.pages = pages;
        catalog
    }

    /// The `/Lang` of the file.
    pub fn language(&self) -> Option<String> {
        self.root().get::<PdfString>("Lang").map(|lang| text_string(lang.as_bytes()))
    }

    /// The bookmarks, in order, a heading before what stands under it.
    pub fn bookmarks(&self) -> Vec<Bookmark> {
        let Some(outlines) = self.root().get::<Dict<'_>>("Outlines") else { return Vec::new() };
        let mut found = Vec::new();
        self.walk_outline(outlines.get_ref("First"), 0, &mut found);
        found
    }

    /// The link annotations of page `page`, counted from 0, in the order the file holds them.
    pub fn links(&self, page: usize) -> Vec<LinkFound> {
        let dict = self.dict(self.pages[page]);
        let Some(annotations) = dict.get::<Array<'_>>("Annots") else { return Vec::new() };
        annotations
            .raw_iter()
            .map(|entry| self.resolved(entry))
            .filter(|annotation| annotation.get::<Name<'_>>("Subtype").is_some_and(|kind| kind.as_ref() == b"Link"))
            .map(|annotation| {
                let mut rect = [0.0; 4];
                for (at, value) in annotation.get::<Array<'_>>("Rect").expect("a box").iter::<f32>().take(4).enumerate() {
                    rect[at] = value;
                }
                let address = annotation
                    .get::<Dict<'_>>("A")
                    .and_then(|action| action.get::<PdfString>("URI"))
                    .map(|uri| String::from_utf8_lossy(uri.as_bytes()).into_owned());
                let words = annotation.get::<PdfString>("Contents").map(|words| text_string(words.as_bytes())).unwrap_or_default();
                LinkFound { rect, address, page: annotation.get::<Array<'_>>("Dest").map(|dest| self.destination(&dest)), words }
            })
            .collect()
    }

    /// Whether the file has a structure tree.
    pub fn is_tagged(&self) -> bool {
        self.root().contains_key("StructTreeRoot")
    }

    /// The root of the structure tree.
    pub fn structure(&self) -> Element {
        let tree = self.root().get::<Dict<'_>>("StructTreeRoot").expect("a structure tree");
        let mut root = Element::default();
        self.fill(&tree, &mut root);
        root
    }

    fn root(&self) -> Dict<'_> {
        self.pdf.xref().get::<Dict<'_>>(self.pdf.xref().root_id()).expect("a catalog")
    }

    fn dict(&self, at: ObjRef) -> Dict<'_> {
        self.pdf.xref().get::<Dict<'_>>(ObjectIdentifier::from(at)).expect("an object")
    }

    fn resolved<'a>(&'a self, entry: MaybeRef<Object<'a>>) -> Dict<'a> {
        match entry {
            MaybeRef::Ref(at) => self.dict(at),
            MaybeRef::NotRef(Object::Dict(dict)) => dict,
            MaybeRef::NotRef(other) => panic!("not a dictionary: {other:?}"),
        }
    }

    fn walk_pages(&self, at: ObjRef, pages: &mut Vec<ObjRef>) {
        let node = self.dict(at);
        match node.get::<Array<'_>>("Kids") {
            Some(kids) => kids.raw_iter().filter_map(|kid| kid.as_obj_ref()).for_each(|kid| self.walk_pages(kid, pages)),
            None => pages.push(at),
        }
    }

    /// The page and the height of a destination array `[page /XYZ left top zoom]`.
    fn destination(&self, dest: &Array<'_>) -> (usize, f32) {
        let at = dest.raw_iter().next().and_then(|first| first.as_obj_ref()).expect("a page");
        let page = self.pages.iter().position(|found| *found == at).expect("a page of the file");
        let top = dest.raw_iter().nth(3).and_then(|value| match value {
            MaybeRef::NotRef(Object::Number(number)) => Some(number.as_f64() as f32),
            _ => None,
        });
        (page, top.unwrap_or(0.0))
    }

    fn walk_outline(&self, mut at: Option<ObjRef>, depth: usize, found: &mut Vec<Bookmark>) {
        while let Some(item) = at.map(|at| self.dict(at)) {
            let words = item.get::<PdfString>("Title").map(|title| text_string(title.as_bytes())).unwrap_or_default();
            let (page, _) = self.destination(&item.get::<Array<'_>>("Dest").expect("a destination"));
            let open = item.get::<i32>("Count").is_some_and(|count| count > 0);
            found.push(Bookmark { words, page, depth, open });
            self.walk_outline(item.get_ref("First"), depth + 1, found);
            at = item.get_ref("Next");
        }
    }

    /// Reads the kids of `dict` into `into`.
    fn fill(&self, dict: &Dict<'_>, into: &mut Element) {
        if let Some(kids) = dict.get::<Array<'_>>("K") {
            for kid in kids.raw_iter() {
                match kid {
                    MaybeRef::Ref(at) => self.kid(&self.dict(at), into),
                    MaybeRef::NotRef(Object::Dict(kid)) => self.kid(&kid, into),
                    MaybeRef::NotRef(Object::Number(number)) => {
                        into.leaves += 1;
                        into.marks.push(number.as_f64() as i32);
                    }
                    MaybeRef::NotRef(_) => into.leaves += 1,
                }
            }
        } else if let Some(at) = dict.get_ref("K") {
            self.kid(&self.dict(at), into);
        } else if let Some(kid) = dict.get::<Dict<'_>>("K") {
            self.kid(&kid, into);
        } else if dict.contains_key("K") {
            into.leaves += 1;
            into.marks.extend(dict.get::<i32>("K"));
        }
    }

    fn kid(&self, kid: &Dict<'_>, into: &mut Element) {
        let Some(role) = kid.get::<Name<'_>>("S") else {
            into.leaves += 1;
            into.marks.extend(kid.get::<i32>("MCID"));
            return;
        };
        let text = |key: &str| kid.get::<PdfString>(key).map(|text| text_string(text.as_bytes()));
        let mut element = Element {
            role: String::from_utf8_lossy(role.as_ref()).into_owned(),
            title: text("T"),
            alt: text("Alt"),
            actual: text("ActualText"),
            scope: scope(kid),
            ..Element::default()
        };
        self.fill(kid, &mut element);
        into.children.push(element);
    }
}

impl Element {
    /// The element and the elements in it, in one line: `Part(Page-1)[Figure(a pump), P]`.
    pub fn told(&self) -> String {
        let words: Vec<&str> = [&self.title, &self.alt, &self.actual].into_iter().flatten().map(String::as_str).collect();
        let words = if words.is_empty() { String::new() } else { format!("({})", words.join("|")) };
        let inside: Vec<String> = self.children.iter().map(Element::told).collect();
        let inside = if inside.is_empty() { String::new() } else { format!("[{}]", inside.join(", ")) };
        format!("{}{words}{inside}", self.role)
    }

    /// Every element below and including this one, in reading order.
    pub fn all(&self) -> Vec<&Element> {
        let mut found = vec![self];
        for child in &self.children {
            found.extend(child.all());
        }
        found
    }

    /// The elements of `role`, in reading order.
    pub fn named(&self, role: &str) -> Vec<&Element> {
        self.all().into_iter().filter(|element| element.role == role).collect()
    }
}

/// The scope among the attributes of an element.
fn scope(element: &Dict<'_>) -> Option<String> {
    let in_one = |attributes: &Dict<'_>| attributes.get::<Name<'_>>("Scope").map(|name| String::from_utf8_lossy(name.as_ref()).into_owned());
    match element.get::<Array<'_>>("A") {
        Some(several) => several.iter::<Dict<'_>>().find_map(|attributes| in_one(&attributes)),
        None => element.get::<Dict<'_>>("A").and_then(|attributes| in_one(&attributes)),
    }
}
