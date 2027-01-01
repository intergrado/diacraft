//! The help topics of the stencils, `help/topics/generated/stencils-*.md`, made from the stencil index, the folders of More Shapes and `help/stencil-topics.tsv`: a
//! topic for each folder, cut at a letter where it holds many, and one of all the names. A folder of few stencils is in the topic of its category.
//! Each topic is a page of the website too.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use super::facts::{self, Facts};
use super::listing::{self, Listed};
use super::{INDEX, at, file_names, index_text, page};

/// The table that names and describes the topics: folder, title, summary, keywords, first paragraph and the description of its page, divided by tabs.
const TABLE: &str = "help/stencil-topics.tsv";
/// Where the topics are written.
const FOLDER: &str = "help/topics/generated";
/// The start of the name of each topic.
const PREFIX: &str = "stencils-";
/// The row of the table, and the id after [`PREFIX`], of the topic that names every stencil.
const ALL: &str = "all";
/// The most stencils of a topic: a folder of more is cut in parts. A page of the website loads a picture of at most 30,000 bytes for each and stays
/// within 1,000,000 bytes with its frame.
const MOST: usize = 11;
/// A folder of fewer stencils than this is in the topic of its category.
const FEWEST: usize = 5;
/// The category that More Shapes lists after the others.
const LAST_CATEGORY: &str = "drawing-aids";

/// A row of the table.
struct Row {
    title: String,
    summary: String,
    keywords: String,
    words: String,
    description: String,
}

/// A folder of the list of all stencils as it is made.
#[derive(Default)]
struct Node<'a> {
    name: &'a str,
    /// The line of each stencil, by its title in lower case and its id.
    stencils: BTreeMap<(String, &'a str), String>,
    folders: BTreeMap<(bool, String, &'a str), Node<'a>>,
}

/// The stencils and the links of a folder's topic.
#[derive(Default)]
struct Held<'a> {
    stencils: Vec<&'a Listed>,
    /// Stencils that are written in another topic and are listed in this folder too.
    linked: Vec<&'a Listed>,
}

/// Writes each topic of the stencils that is not what [`check`] wants, and takes away one that no stencil makes → the paths of the files changed, sorted. `run` is the
/// folder of a generator's run, which holds the folders of More Shapes. Nothing is written when a topic cannot be made.
pub fn write(root: &Path, run: &Path) -> Result<Vec<String>, String> {
    let wanted = wanted(root, run)?;
    let folder = root.join(FOLDER);
    fs::create_dir_all(&folder).map_err(|e| at("making the folder", &folder, e))?;
    let mut changed = Vec::new();
    for rel in held(root)?.into_iter().filter(|rel| !wanted.contains_key(rel)) {
        let path = root.join(&rel);
        fs::remove_file(&path).map_err(|e| at("removing", &path, e))?;
        changed.push(rel);
    }
    for (rel, text) in wanted {
        if text_of(root, &rel)?.as_deref() != Some(text.as_str()) {
            let path = root.join(&rel);
            fs::write(&path, &text).map_err(|e| at("writing", &path, e))?;
            changed.push(rel);
        }
    }
    changed.sort();
    Ok(changed)
}

/// Fails, naming each file, unless the topics of the stencils in `root` are what the stencils make.
pub fn check(root: &Path, run: &Path) -> Result<(), String> {
    let wanted = wanted(root, run)?;
    let mut stale: BTreeSet<String> = held(root)?.into_iter().filter(|rel| !wanted.contains_key(rel)).collect();
    for (rel, text) in &wanted {
        if text_of(root, rel)?.as_ref() != Some(text) {
            stale.insert(rel.clone());
        }
    }
    if stale.is_empty() {
        return Ok(());
    }
    let stale: Vec<String> = stale.into_iter().collect();
    Err(format!("{}: not what the stencils make.\nTo fix it, run `cargo xtask stencils` and commit the files.", stale.join(", ")))
}

/// The topics of the stencils that are on disk, by their paths from `root`.
fn held(root: &Path) -> Result<BTreeSet<String>, String> {
    let folder = root.join(FOLDER);
    if !folder.is_dir() {
        return Ok(BTreeSet::new());
    }
    Ok(file_names(&folder)?.into_iter().filter(|n| n.starts_with(PREFIX) && n.ends_with(".md")).map(|n| format!("{FOLDER}/{n}")).collect())
}

/// The text of the file `rel` under `root` with LF line ends, `None` when it is not there.
fn text_of(root: &Path, rel: &str) -> Result<Option<String>, String> {
    let path = root.join(rel);
    if !path.exists() {
        return Ok(None);
    }
    index_text(&path).map(|text| Some(text.replace("\r\n", "\n")))
}

/// Every topic of the stencils as its path from `root` and its text.
fn wanted(root: &Path, run: &Path) -> Result<BTreeMap<String, String>, String> {
    let mut listed = listing::read(&root.join(INDEX))?;
    listed.retain(|s| s.shown > 0);
    listed.sort_by_key(|s| (s.title.to_lowercase(), s.id.clone()));
    let facts = facts::read(run)?;
    let rows = table(root)?;
    let row = |folder: &str| rows.get(folder).ok_or_else(|| format!("{TABLE}: no row for the folder `{folder}`"));
    let folders = folders_of_topics(&listed, &facts)?;
    // The topic that holds the heading of each stencil.
    let mut topic_of: BTreeMap<&str, String> = BTreeMap::new();
    let mut made = Vec::new();
    for (folder, held) in &folders {
        let parts = parts(&held.stencils);
        let count = parts.len();
        let mut linked: Vec<Vec<&Listed>> = vec![Vec::new(); count];
        for stencil in &held.linked {
            if let Some(links) = linked.get_mut(part_of(stencil, &parts)) {
                links.push(*stencil);
            }
        }
        for (n, (stencils, linked)) in parts.into_iter().zip(linked).enumerate() {
            let id = if count == 1 { format!("{PREFIX}{folder}") } else { format!("{PREFIX}{folder}-{}", n + 1) };
            for stencil in &stencils {
                topic_of.insert(&stencil.id, id.clone());
            }
            made.push((folder, id, stencils, linked, count));
        }
    }
    let mut out = BTreeMap::new();
    for (folder, id, stencils, linked, count) in made {
        let row = row(folder)?;
        let (title, description) = if count == 1 {
            (row.title.clone(), row.description.clone())
        } else {
            let range = range(&stencils);
            (format!("{}: {range}", row.title), format!("{range}: {}", row.description))
        };
        let head = header(&id, &title, &description, row, true);
        out.insert(format!("{FOLDER}/{id}.md"), topic(head, &stencils, &linked, &topic_of));
    }
    out.insert(format!("{FOLDER}/{PREFIX}{ALL}.md"), all_topic(&listed, &facts, row(ALL)?, &topic_of)?);
    Ok(out)
}

/// The rows of the table, by folder.
fn table(root: &Path) -> Result<BTreeMap<String, Row>, String> {
    let path = root.join(TABLE);
    let text = index_text(&path)?.replace("\r\n", "\n");
    let mut rows = BTreeMap::new();
    for (number, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty() && !l.starts_with('#')) {
        let number = number.saturating_add(1);
        let fields: Vec<&str> = line.split('\t').collect();
        let &[folder, title, summary, keywords, words, description] = fields.as_slice() else {
            return Err(format!("{TABLE}: line {number}: not a folder, title, summary, keywords, words and description, divided by tabs"));
        };
        let row = Row {
            title: title.to_owned(),
            summary: summary.to_owned(),
            keywords: keywords.to_owned(),
            words: words.to_owned(),
            description: description.to_owned(),
        };
        if rows.insert(folder.to_owned(), row).is_some() {
            return Err(format!("{TABLE}: line {number}: a second row for the folder `{folder}`"));
        }
    }
    Ok(rows)
}

/// The category the folder `id` stands in, itself for a category.
fn category<'a>(facts: &'a Facts, id: &str) -> Result<&'a str, String> {
    page::path(facts, id)?.first().map(|(id, _)| *id).ok_or_else(|| format!("no folder `{id}`"))
}

/// The folder whose topic holds what stands in the folder `id`, which shows `count` stencils of its own.
fn home<'a>(facts: &'a Facts, counts: &BTreeMap<&str, usize>, id: &str) -> Result<&'a str, String> {
    let (id_held, _) = facts.folders.get_key_value(id).ok_or_else(|| format!("no folder `{id}`"))?;
    if counts.get(id).copied().unwrap_or(0) >= FEWEST {
        return Ok(id_held);
    }
    category(facts, id)
}

/// The topics by folder, with the stencils each holds (in the order of `listed`) and those it links to.
fn folders_of_topics<'a>(listed: &'a [Listed], facts: &Facts) -> Result<BTreeMap<String, Held<'a>>, String> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for stencil in listed {
        *counts.entry(&stencil.folder).or_default() += 1;
    }
    let mut topics: BTreeMap<String, Held<'a>> = BTreeMap::new();
    for stencil in listed {
        let refused = |why: String| format!("stencil `{}`: {why}", stencil.id);
        let own = home(facts, &counts, &stencil.folder).map_err(refused)?;
        topics.entry(own.to_owned()).or_default().stencils.push(stencil);
        for folder in &stencil.also {
            let other = home(facts, &counts, folder).map_err(refused)?;
            if other != own {
                topics.entry(other.to_owned()).or_default().linked.push(stencil);
            }
        }
    }
    Ok(topics)
}

/// The first letter of a stencil's title, in upper case.
fn letter(stencil: &Listed) -> Option<char> {
    stencil.title.chars().next().and_then(|c| c.to_uppercase().next())
}

/// `stencils`, in the order of their titles, cut into the fewest parts of at most [`MOST`] that end at the end of a letter where they can.
fn parts<'a>(stencils: &[&'a Listed]) -> Vec<Vec<&'a Listed>> {
    let count = stencils.len().div_ceil(MOST);
    if count <= 1 {
        return vec![stencils.to_vec()];
    }
    let letters: Vec<&[&Listed]> = stencils.chunk_by(|a, b| letter(a) == letter(b)).collect();
    (stencils.len().div_ceil(count)..=MOST).map(|cap| filled(&letters, cap)).find(|cut| cut.len() == count).unwrap_or_else(|| filled(&letters, MOST))
}

/// The groups of `letters` put together in parts of at most `cap`; a letter of more than `cap` is cut.
fn filled<'a>(letters: &[&[&'a Listed]], cap: usize) -> Vec<Vec<&'a Listed>> {
    let mut out: Vec<Vec<&Listed>> = Vec::new();
    for piece in letters.iter().flat_map(|group| group.chunks(cap.max(1))) {
        match out.last_mut() {
            Some(last) if last.len() + piece.len() <= cap => last.extend_from_slice(piece),
            _ => out.push(piece.to_vec()),
        }
    }
    out
}

/// The letters a part holds, `A to E`.
fn range(stencils: &[&Listed]) -> String {
    let first = stencils.first().and_then(|s| letter(s));
    let last = stencils.last().and_then(|s| letter(s));
    match (first, last) {
        (Some(first), Some(last)) if first != last => format!("{first} to {last}"),
        (Some(first), _) => first.to_string(),
        _ => String::new(),
    }
}

/// The part of `parts` that takes the link to `stencil`, which is written elsewhere: the first whose last title reaches it, else the last.
fn part_of(stencil: &Listed, parts: &[Vec<&Listed>]) -> usize {
    let title = stencil.title.to_lowercase();
    let reaching = parts.iter().position(|part| part.last().is_some_and(|last| last.title.to_lowercase() >= title));
    reaching.unwrap_or_else(|| parts.len().saturating_sub(1))
}

/// Text as Help Markdown reads it back: the signs that mean something there escaped.
fn escaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if matches!(c, '\\' | '*' | '[' | ']' | '`' | '|') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// The header and first paragraph of a topic.
fn header(id: &str, title: &str, description: &str, row: &Row, unlisted: bool) -> String {
    let unlisted = if unlisted { "unlisted: yes\n" } else { "" };
    format!(
        "---\nid: {id}\ntitle: {title}\nsummary: {}\nkeywords: {}\n{unlisted}description: {description}\n---\n{}\n",
        row.summary, row.keywords, row.words
    )
}

/// The link to the heading of `stencil`.
fn link(stencil: &Listed, topic_of: &BTreeMap<&str, String>) -> String {
    let topic = topic_of.get(stencil.id.as_str()).map_or_else(|| format!("{PREFIX}{ALL}"), Clone::clone);
    format!("[{}](topic:{topic}#{})", escaped(&stencil.title), stencil.id)
}

/// The topic of the stencils of a folder that starts with `out`: each stencil with its heading, its count and link, and its shapes.
fn topic(mut out: String, stencils: &[&Listed], linked: &[&Listed], topic_of: &BTreeMap<&str, String>) -> String {
    for stencil in stencils {
        let (name, id, shown) = (escaped(&stencil.title), &stencil.id, stencil.shown);
        let shapes = if shown == 1 { "shape" } else { "shapes" };
        out.push_str(&format!("\n## {name} {{#{id}}}\n\n{shown} {shapes}. [Open this stencil](stencil:{id})\n\n![Shapes of {name}](stencil:{id})\n"));
    }
    if !linked.is_empty() {
        let links: Vec<String> = linked.iter().map(|s| link(s, topic_of)).collect();
        out.push_str(&format!("\nAlso listed here: {}.\n", links.join(", ")));
    }
    out
}

/// The topic that names every stencil, in the order of More Shapes, each a link to its heading.
fn all_topic(listed: &[Listed], facts: &Facts, row: &Row, topic_of: &BTreeMap<&str, String>) -> Result<String, String> {
    let mut root = Node::default();
    for stencil in listed {
        let line = format!("- {}\n", link(stencil, topic_of));
        for folder in std::iter::once(&stencil.folder).chain(&stencil.also) {
            let mut node = &mut root;
            for (id, held) in page::path(facts, folder).map_err(|why| format!("stencil `{}`: {why}", stencil.id))? {
                let key = (id == LAST_CATEGORY, held.name.to_lowercase(), id);
                node = node.folders.entry(key).or_insert_with(|| Node { name: &held.name, ..Node::default() });
            }
            node.stencils.insert((stencil.title.to_lowercase(), &stencil.id), line.clone());
        }
    }
    let mut out = header(&format!("{PREFIX}{ALL}"), &row.title, &row.description, row, false);
    for (key, category) in &root.folders {
        render(category, key.2, 2, &mut out);
    }
    Ok(out)
}

/// Writes the heading of `node` at `level` (2 for a category), its stencils and its folders.
fn render(node: &Node<'_>, id: &str, level: usize, out: &mut String) {
    out.push_str(&format!("\n{} {} {{#{id}}}\n", "#".repeat(level), escaped(node.name)));
    if !node.stencils.is_empty() {
        out.push('\n');
        out.extend(node.stencils.values().map(String::as_str));
    }
    for (key, folder) in &node.folders {
        render(folder, key.2, (level + 1).min(3), out);
    }
}
