//! The website's pages made from the help tree: `cargo xtask help --write` writes each published topic as a page, and `cargo xtask help check` fails
//! on a page that is not what its topic makes.
//!
//! The words are the topic's, and the frame is that of `site/browser.html`, so that a change to the frame is made in one place. What
//! `cargo xtask site --write` keeps in step is made by the [`Finish`] the command gives, which is that very code. docs/website.md, "Help pages and
//! guides", says where a page is and what it takes from where.

pub mod phrases;

mod frame;
mod language;
mod pictures;
mod render;
mod wording;

pub use pictures::{Picture, Pictures};
pub use wording::Wording;

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::Path;

use diacraft_help::tables::Sections;
use diacraft_help::{Block, Span, Target, Topic, host, parse};

use super::check;
use super::keys::Keys;
use super::site_html::{Context, attribute, escape, named_shapes};
use frame::Frame;
use render::body;

/// The mark of a page this module made, on its `<html>` element.
pub const MARK: &str = "data-generated=\"help\"";
/// How a redirect page starts and how its root ends, around the language: what the site's checks take it by (`cargo xtask site` neither finishes such a
/// page nor lists it in the sitemap).
const REDIRECT_START: &str = "<!DOCTYPE html>\n<html lang=\"";
const REDIRECT_END: &str = " data-generated=\"help\" data-redirect=\"\">";

/// What follows the name of a page in its `<title>`.
pub(crate) const SUFFIX: &str = " · DiaCraft";
/// The longest `<title>` the site keeps: what a result of a search shows whole.
const MAX_TITLE: usize = 60;
/// The most bytes of a file of the site that is read.
const MAX_PAGE_BYTES: u64 = 1_000_000;
/// The most files of the site that are looked at.
const MAX_SITE_FILES: usize = 10_000;

/// The accessible names of the guides' tables (the section's heading names any other table).
const TABLE_NAMES: [(&str, &str, &str); 3] = [
    ("file-formats", "another-format", "What each drawing can be saved as"),
    ("command-line", "read-the-result", "Exit statuses"),
    ("native-format", "what-it-keeps", "The entries of a .diacraft file"),
];

/// The words of a small number.
const NUMBERS: [&str; 11] = ["none", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];

/// One page of the website.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page {
    /// Its file under `site/`, with `/`.
    pub name: String,
    /// Its text.
    pub html: String,
}

/// What the tree makes.
#[derive(Debug)]
pub struct Built {
    /// The pages, in the order of their names.
    pub pages: Vec<Page>,
    /// `help/published.txt` with the ids that are published now.
    published: String,
    /// Why nothing may be written: a published topic that stops being published.
    refused: Vec<String>,
}

/// What a published topic's page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    /// The guides' index.
    Guides,
    /// A guide.
    Guide,
    /// The help home.
    Home,
    /// A topic's page.
    Topic,
}

/// A published topic and its page.
#[derive(Clone)]
struct Source {
    /// The topic's file, from the root of the repository.
    file: String,
    topic: Topic,
    /// The page's file under `site/`.
    name: String,
    /// The page's address on the site.
    address: String,
    kind: Kind,
}

// ------------------------------------------------------------------------------------------------ the build

/// Everything one page needs of the tree.
struct Tree<'a> {
    sources: &'a BTreeMap<String, Source>,
    /// The ids of the guides, in the order of their index.
    guides: &'a [String],
    sections: &'a Sections,
}

/// A merged topic whose old address sends the reader on.
struct Redirect {
    /// The id it had.
    id: String,
    /// The id of the topic that lists it.
    owner: String,
    /// The page's file under `site/`.
    name: String,
}

/// Gives a page as the site's own generator keeps it: `(the page, its name under `site/`)`.
pub type Finish<'a> = dyn Fn(&str, &str) -> Result<String, String> + 'a;

/// The published topics with their pages, and for every topic of the tree whether it is published.
type Published = (BTreeMap<String, Source>, BTreeMap<String, bool>);

/// Whether `html` is a redirect page this module made for a merged topic.
pub fn is_redirect(html: &str) -> bool {
    html.starts_with(REDIRECT_START) && html.lines().nth(1).is_some_and(|root| root.ends_with(REDIRECT_END))
}

/// The first `len` bytes of a file (fewer when it is shorter).
fn head_of(path: &Path, len: u64) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    std::fs::File::open(path).and_then(|f| f.take(len).read_to_end(&mut out)).map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
    Ok(out)
}

/// A file of the site as text, `None` when it is not there.
fn read_page(path: &Path) -> Result<Option<String>, String> {
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("help: cannot read {}: {e}", path.display())),
    };
    let mut out = String::new();
    file.take(MAX_PAGE_BYTES + 1).read_to_string(&mut out).map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
    if out.len() as u64 > MAX_PAGE_BYTES {
        return Err(format!("help: {} is over {MAX_PAGE_BYTES} bytes", path.display()));
    }
    Ok(Some(out))
}

/// A redirect for each entry of the `aliases` of the published topics: a page under `help/` or `guides/` that no topic and no other alias has.
fn redirects(sources: &BTreeMap<String, Source>) -> Result<Vec<Redirect>, String> {
    let mut names: BTreeSet<String> = sources.values().map(|s| s.name.clone()).collect();
    let mut out = Vec::new();
    for (owner, source) in sources {
        for alias in &source.topic.header.aliases {
            let path = alias.path_or_default();
            let mut parts = path.split('/');
            let under = matches!(
                (parts.next(), parts.next(), parts.next()),
                (Some("help" | "guides"), Some(last), None) if last != "index"
            );
            if !under {
                return Err(format!(
                    "{}: the alias `{}` is at `{path}`, and an alias's page is under help/ or guides/, not their index",
                    source.file, alias.id
                ));
            }
            let name = format!("{path}.html");
            if !names.insert(name.clone()) {
                return Err(format!("{}: the alias `{}` is at the page `{path}`, which another topic or alias has", source.file, alias.id));
            }
            out.push(Redirect { id: alias.id.clone(), owner: owner.clone(), name });
        }
    }
    Ok(out)
}

/// The page at the old address of a merged topic: it sends the reader to `target`, and says so to a reader and a search engine that do not follow. It
/// holds a refresh to the topic's page, a plain link to it and its canonical address, and no script. A page of a language has its code and tag.
fn redirect_page(domain: &str, target: &Source, language: Option<(&str, &str)>, said: &Wording) -> String {
    let header = &target.topic.header;
    let title = escape(&header.title);
    let href = attribute(&target.address);
    let folder = language.map_or_else(String::new, |(code, _)| format!("{code}/"));
    let canonical = attribute(&format!("{domain}/{folder}{}", header.site.address(&header.id)));
    let tag = language.map_or("en", |(_, tag)| tag);
    let moved = escape(said.phrase(phrases::MOVED_TITLE));
    let link = format!("<a href=\"{href}\">{title}</a>");
    let sentence = escape(said.phrase(phrases::MOVED)).replace("{title}", &link);
    format!(
        "{REDIRECT_START}{tag}\"{REDIRECT_END}\n<head>\n  <meta charset=\"utf-8\" />\n  <title>{moved}{SUFFIX}</title>\n  <meta http-equiv=\"refresh\" content=\"0; url={href}\" />\n  <link rel=\"canonical\" href=\"{canonical}\" />\n</head>\n<body>\n  <p>{sentence}</p>\n</body>\n</html>\n"
    )
}

/// The ids of the guides: the topics the first list of the guides' index links, which must be the published pages under `guides/`. A link by an alias names the topic.
fn guide_order(sources: &BTreeMap<String, Source>, moved: &BTreeMap<String, String>) -> Result<Vec<String>, String> {
    let guides: Vec<&Source> = sources.values().filter(|s| s.kind == Kind::Guide).collect();
    let index = sources.values().find(|s| s.kind == Kind::Guides);
    let Some(index) = index else {
        return match guides.first() {
            Some(first) => Err(format!("{}: a guide needs the guides' index, a published topic with `path: guides/index`", first.file)),
            None => Ok(Vec::new()),
        };
    };
    let mut listed: Vec<String> = Vec::new();
    for id in body(&index.topic)
        .sections
        .first()
        .and_then(|s| s.blocks.iter().find_map(|b| if let Block::List(list) = b { Some(list) } else { None }))
        .into_iter()
        .flat_map(|list| list.items.iter())
        .filter_map(|item| match item.text.spans.first() {
            Some(Span::Link { target: Target::Topic { id, .. }, .. }) => Some(moved.get(id).unwrap_or(id)),
            _ => None,
        })
    {
        // Two links of the list may name one guide once a guide is merged into another.
        if !listed.contains(id) {
            listed.push(id.clone());
        }
    }
    for id in &listed {
        if !sources.get(id).is_some_and(|s| s.kind == Kind::Guide) {
            return Err(format!("{}: the index lists `{id}`, which is no published guide (a topic with `path: guides/<name>`)", index.file));
        }
    }
    if let Some(missing) = guides.iter().find(|g| !listed.contains(&g.topic.header.id)) {
        return Err(format!("{}: the guide `{}` is not in the first list of the index {}", missing.file, missing.topic.header.id, index.file));
    }
    Ok(listed)
}

/// The published topics of the tree, each with its page.
fn sources(tree: &check::Tree) -> Result<Published, String> {
    let mut sources = BTreeMap::new();
    let mut every = BTreeMap::new();
    let mut names = BTreeSet::new();
    for (file, text) in &tree.topics {
        let unread = || format!("{file}: the topic does not read cleanly: run `cargo xtask help check`");
        let parsed = parse(text).map_err(|_| unread())?;
        if !parsed.problems.is_empty() {
            return Err(unread());
        }
        let topic = parsed.topic;
        let id = topic.header.id.clone();
        every.insert(id.clone(), topic.header.site.publish);
        if !topic.header.site.publish {
            continue;
        }
        let path = topic.header.site.path_or_default(&id);
        let kind = match path.as_str() {
            "guides/index" => Kind::Guides,
            "help/index" => Kind::Home,
            p if p.starts_with("guides/") && p.split('/').count() == 2 => Kind::Guide,
            p if p.starts_with("help/") && p.split('/').count() == 2 => Kind::Topic,
            _ => return Err(format!("{file}: a page of the help is under help/ or guides/, and `{path}` is not")),
        };
        let name = format!("{path}.html");
        let address = path.strip_suffix("index").filter(|p| p.ends_with('/')).map_or_else(|| format!("/{name}"), |folder| format!("/{folder}"));
        if !names.insert(name.clone()) {
            return Err(format!("{file}: another topic has the page `{path}` too"));
        }
        sources.insert(id, Source { file: file.clone(), topic, name, address, kind });
    }
    if let Some(page) = sources.values().find(|s| s.kind == Kind::Topic)
        && !sources.values().any(|s| s.kind == Kind::Home)
    {
        return Err(format!("{}: the help pages hang under the help home: publish the topic `home` (a `description`, and no `site: no`)", page.file));
    }
    Ok((sources, every))
}

/// The ids of `published.txt` and the new text with what is published now, and why nothing may be written: a topic that was published and says
/// `site: no` is refused, since its address would stop working.
fn published(old: &str, sources: &BTreeMap<String, Source>, every: &BTreeMap<String, bool>) -> (String, Vec<String>) {
    let listed: BTreeSet<&str> = old.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let refused = listed
        .iter()
        .filter(|id| every.get(**id) == Some(&false))
        .map(|id| {
            format!(
                "{}/published.txt: the topic `{id}` was published and now says `site: no`: its address would stop working, so publish it",
                host::HELP_TREE
            )
        })
        .collect();
    let mut text = old.to_owned();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for id in sources.keys().filter(|id| !listed.contains(id.as_str())) {
        text.push_str(id);
        text.push('\n');
    }
    (text, refused)
}

/// Makes every page of the help tree at `root`: the English ones, and those of the published languages.
pub fn build(root: &Path, keys: &Keys, finish: &Finish<'_>) -> Result<Built, String> {
    let read = check::read_tree(root)?;
    if let Some(first) = read.unreadable.first() {
        return Err(format!("help: {first}"));
    }
    let (sources, every) = sources(&read)?;
    let (published, refused) = published(read.published.as_deref().unwrap_or_default(), &sources, &every);
    let moved_pages = redirects(&sources)?;
    let moved: BTreeMap<String, String> = moved_pages.iter().map(|r| (r.id.clone(), r.owner.clone())).collect();
    let domain = if moved_pages.is_empty() { String::new() } else { check::read_site(root)?.domain.trim_end_matches('/').to_owned() };
    let mut pages = Vec::new();
    if !sources.is_empty() {
        let frame = Frame::read(root)?;
        let pictures = Pictures::read(root)?;
        let mut links: BTreeMap<String, String> = sources.iter().map(|(id, s)| (id.clone(), s.address.clone())).collect();
        links.extend(moved.iter().filter_map(|(id, owner)| Some((id.clone(), sources.get(owner)?.address.clone()))));
        let (english, shapes) = (Wording::english(), named_shapes(root, sources.values().map(|s| &s.topic))?);
        let cx = Context { keys, links: &links, pictures: &pictures, shapes: &shapes, words: &english };
        let guides = guide_order(&sources, &moved)?;
        let sections = Sections::parse(read.sections.as_deref().unwrap_or_default()).0;
        let tree = Tree { guides: &guides, sources: &sources, sections: &sections };
        for source in sources.values() {
            let page = render::render(source, &tree, &cx, &frame, &pictures, None, false).and_then(|raw| finish(&raw, &source.name));
            let html = page.map_err(|e| format!("{}: {e}", source.file))?;
            pages.push(Page { name: source.name.clone(), html });
        }
        let kit = language::Kit {
            root,
            keys,
            frame: &frame,
            pictures: &pictures,
            shapes: &shapes,
            english: &tree,
            links: &links,
            moved: &moved_pages,
            domain: &domain,
            finish,
        };
        pages.extend(kit.pages()?);
    }
    // A redirect page is whole as it is made: the site's finishing gives a page the tags and data of a page to read.
    let english = Wording::english();
    let redirected =
        moved_pages.into_iter().filter_map(|r| Some(Page { html: redirect_page(&domain, sources.get(&r.owner)?, None, &english), name: r.name }));
    pages.extend(redirected);
    pages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(Built { pages, published, refused })
}

/// The pages of `site/` that carry the mark and that `built` does not make.
fn orphans(root: &Path, built: &Built) -> Result<Vec<String>, String> {
    let made: BTreeSet<&str> = built.pages.iter().map(|p| p.name.as_str()).collect();
    let site = root.join("site");
    let mut folders = vec![(site.clone(), 0usize)];
    let mut found = Vec::new();
    let mut seen = 0usize;
    while let Some((folder, depth)) = folders.pop() {
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("help: cannot list {}: {e}", folder.display()))?;
        for entry in entries.filter_map(Result::ok) {
            seen += 1;
            if seen > MAX_SITE_FILES {
                return Err(format!("help: site/ has more than {MAX_SITE_FILES} files"));
            }
            let path = entry.path();
            let kind = entry.file_type().map_err(|e| format!("help: cannot read {}: {e}", path.display()))?;
            if kind.is_dir() && depth < 4 {
                folders.push((path, depth + 1));
            } else if kind.is_file() && path.extension().is_some_and(|e| e == "html") {
                let Ok(relative) = path.strip_prefix(&site) else { continue };
                let name = relative.to_string_lossy().replace('\\', "/");
                if !made.contains(name.as_str()) && String::from_utf8_lossy(&head_of(&path, 256)?).contains(MARK) {
                    found.push(name);
                }
            }
        }
    }
    found.sort();
    Ok(found)
}

/// Writes the pages and `help/published.txt`. Nothing is deleted: a page no topic makes any more is named, for the person to remove.
pub fn write(root: &Path, keys: &Keys, finish: &Finish<'_>) -> Result<(), String> {
    let built = build(root, keys, finish)?;
    if !built.refused.is_empty() {
        return Err(format!("help: nothing is written:\n  {}", built.refused.join("\n  ")));
    }
    let site = root.join("site");
    let mut changed = 0usize;
    for page in &built.pages {
        let path = site.join(&page.name);
        if read_page(&path)?.as_deref() == Some(page.html.as_str()) {
            continue;
        }
        if let Some(folder) = path.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("help: cannot make {}: {e}", folder.display()))?;
        }
        std::fs::write(&path, &page.html).map_err(|e| format!("help: cannot write {}: {e}", path.display()))?;
        println!("help: wrote site/{}", page.name);
        changed += 1;
    }
    let list = root.join(host::HELP_TREE).join("published.txt");
    if read_page(&list)?.as_deref() != Some(built.published.as_str()) {
        std::fs::write(&list, &built.published).map_err(|e| format!("help: cannot write {}: {e}", list.display()))?;
        println!("help: wrote {}/published.txt", host::HELP_TREE);
    }
    for name in orphans(root, &built)? {
        println!(
            "help: site/{name} was made from a topic, and no topic makes it now: delete it, or give the merged topic its page in `aliases: id=folder/name`"
        );
    }
    println!("help: {} pages, {changed} written; now run `cargo xtask site --write`", built.pages.len());
    Ok(())
}

/// One line for each page that is not what the tree makes, and for what the tree refuses: empty when the site is current.
pub fn verify(root: &Path, keys: &Keys, finish: &Finish<'_>) -> Result<Vec<String>, String> {
    let built = build(root, keys, finish)?;
    let mut found = built.refused.clone();
    for page in &built.pages {
        if read_page(&root.join("site").join(&page.name))?.as_deref() != Some(page.html.as_str()) {
            found.push(format!("site/{}: is not what its topic makes: run `cargo xtask help --write`", page.name));
        }
    }
    let list = format!("{}/published.txt", host::HELP_TREE);
    if read_page(&root.join(&list))?.as_deref() != Some(built.published.as_str()) {
        found.push(format!("{list}: does not list every published topic: run `cargo xtask help --write`"));
    }
    for name in orphans(root, &built)? {
        found.push(format!(
            "site/{name}: was made from a topic, and no topic makes it now: delete it, or give the merged topic its page in `aliases: id=folder/name`"
        ));
    }
    Ok(found)
}
