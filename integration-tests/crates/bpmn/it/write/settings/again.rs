//! Settings that are taken out of a file and written again: they are the same, and so is the file.

use diacraft_testkit_base::rng::SplitMix;

use super::*;

const CASES: u64 = 400;
const TASKS: u32 = 4;

const INSTANCE: &str = "http://www.w3.org/2001/XMLSchema-instance";
/// The prefixes and the namespaces of the settings that are made. Some of the prefixes are the writer's own for others.
const PREFIXES: [&str; 11] = ["a", "b", "c", "x.y", "dc", "bpmn", "bpsim", "color", "ns1", "ns2", "ns7"];
const URIS: [&str; 4] = ["urn:a", "urn:b", "urn:c?d=1&e", "http://purl.org/dc/elements/1.1/"];
const VALUES: [&str; 12] = ["", " ", "x", "a:b", "b:T c:U", "ns1:T", "<&\">'", "1\n2\t3\r", "é", "12:30", "http://x", "s3cret"];
const NAMES: [&str; 4] = ["x", "kind", "value-1", "topic"];

/// A maker of settings, each alone as a drawing holds it.
struct Maker {
    rng: SplitMix,
}

/// What an element can count on: prefixes with what they stand for, the innermost last.
type Scope = Vec<(String, String)>;

impl Maker {
    fn one<T: Copy>(&mut self, of: &[T]) -> T {
        of[self.rng.below(of.len())]
    }

    fn chance(&mut self, of: usize) -> bool {
        self.rng.below(of) == 0
    }

    /// One of `of`. A word in it that stands before a colon is a prefix of `scope`, or one that no setting declares: another setting's prefix would come into scope for it in the file, and be
    /// found there earlier.
    fn text(&mut self, of: &[&'static str], scope: &Scope) -> &'static str {
        let text = self.one(of);
        if words(text).iter().any(|word| PREFIXES.contains(word) && uri_of(scope, word).is_none()) { "x" } else { text }
    }

    /// Up to `most` declarations, each of another prefix, which `scope` takes in.
    fn declarations(&mut self, most: usize, scope: &mut Scope) -> Vec<(String, String)> {
        let mut made: Vec<(String, String)> = Vec::new();
        for _ in 0..self.rng.below(most + 1) {
            let (prefix, uri) = match self.rng.below(8) {
                0 => ("xsi", INSTANCE),
                1 => ("", self.one(&["", "urn:a", "urn:default"])),
                _ => (self.one(&PREFIXES), self.one(&URIS)),
            };
            let name = if prefix.is_empty() { "xmlns".to_owned() } else { format!("xmlns:{prefix}") };
            if made.iter().all(|(other, _)| *other != name) {
                made.push((name, uri.to_owned()));
                scope.push((prefix.to_owned(), uri.to_owned()));
            }
        }
        made
    }

    /// Up to `most` attributes of the prefixes in `scope`, no two of one name and namespace. `has_own` says that they may have no prefix.
    fn attributes(&mut self, most: usize, scope: &Scope, has_own: bool) -> Vec<(String, String)> {
        let mut met: Vec<(String, &str)> = Vec::new();
        let mut made = Vec::new();
        for _ in 0..self.rng.below(most + 1) {
            let prefix = self.prefix(scope, has_own);
            let uri = if prefix.is_empty() { String::new() } else { uri_of(scope, &prefix).unwrap_or(&prefix).to_owned() };
            let is_type = uri == INSTANCE;
            if is_type && !has_own {
                continue;
            }
            let local = if is_type { "type" } else { self.one(&NAMES) };
            let value = self.text(if is_type { &["Kind", "a:Kind"] } else { &VALUES }, scope);
            if !met.contains(&(uri.clone(), local)) {
                met.push((uri, local));
                made.push((if prefix.is_empty() { local.to_owned() } else { format!("{prefix}:{local}") }, value.to_owned()));
            }
        }
        made
    }

    /// A prefix that stands for something in `scope`, `xml`, or none when `may_lack` says so.
    fn prefix(&mut self, scope: &Scope, may_lack: bool) -> String {
        let known: Vec<&str> = scope.iter().map(|(prefix, _)| prefix.as_str()).filter(|prefix| !prefix.is_empty()).collect();
        if may_lack && (known.is_empty() || self.chance(4)) {
            String::new()
        } else if known.is_empty() || self.chance(12) {
            "xml".to_owned()
        } else {
            self.one(&known).to_owned()
        }
    }

    fn element(&mut self, depth: usize, scope: &Scope) -> El {
        let mut scope = scope.clone();
        let mut attrs = self.declarations(if depth == 0 { 4 } else { 1 }, &mut scope);
        let prefix = loop {
            let prefix = self.prefix(&scope, true);
            // An element that stands alone is another program's.
            if prefix != "xml" && uri_of(&scope, &prefix) != Some(INSTANCE) {
                break prefix;
            }
        };
        attrs.extend(self.attributes(3, &scope, true));
        let local = self.one(&NAMES);
        let name = if prefix.is_empty() { local.to_owned() } else { format!("{prefix}:{local}") };
        let children = (0..self.rng.below(4)).map(|_| self.child(depth, &scope)).collect();
        El { name, attrs, children }
    }

    fn child(&mut self, depth: usize, scope: &Scope) -> Child {
        match self.rng.below(8) {
            0..=2 if depth < 4 => Child::El(self.element(depth + 1, scope)),
            3 => Child::CData(self.text(&["<b>", "]]>", "", "b:T\r"], scope).to_owned()),
            4 => Child::Comment(self.one(&["", " a:b ", "s3cret"]).to_owned()),
            5 => Child::Pi { target: "go".to_owned(), data: self.one(&["", "now a:b"]).to_owned() },
            _ => Child::Text(self.text(&VALUES, scope).to_owned()),
        }
    }

    fn part(&mut self, of: Of) -> Part {
        let mut scope = Scope::new();
        let mut attributes = self.declarations(3, &mut scope);
        attributes.extend(self.attributes(3, &scope, false));
        let mut content = Vec::new();
        if of != Of::Diagram {
            for _ in 0..self.rng.below(3) {
                if self.chance(3) {
                    content.push(Child::Comment("beside".to_owned()));
                }
                content.push(Child::El(self.element(0, &Scope::new())));
            }
        }
        Part { attributes, content, ..Part::new(of) }
    }

    fn file(&mut self) -> File {
        let steps = (1..=TASKS).map(|shape| holding(shape, vec![self.part(Of::Element), self.part(Of::Shape)])).collect();
        let mut file = nodes(steps);
        file.pages[0].settings = held(vec![self.part(Of::Diagram), self.part(Of::Plane), self.part(Of::Process)]);
        file
    }
}

/// What `prefix` stands for in `scope`.
fn uri_of<'s>(scope: &'s Scope, prefix: &str) -> Option<&'s str> {
    scope.iter().rev().find(|(one, _)| one == prefix).map(|(_, uri)| uri.as_str())
}

/// The prefix that an attribute declares.
fn declares(name: &str) -> Option<&str> {
    if name == "xmlns" { Some("") } else { name.strip_prefix("xmlns:") }
}

/// What a reader keeps of the element `el` of a file with this `root`: the attributes and the elements of other programs, each with the declarations of the root that it needs.
fn taken(root: &El, el: &El, of: Of) -> Part {
    let scope: Scope = root.attrs.iter().filter_map(|(name, uri)| Some((declares(name)?.to_owned(), uri.clone()))).collect();
    let own = ["bpmn", "bpmndi", "dc", "di", "color", "diacraft", "xsi"];
    let (mut needs, mut attributes) = (Vec::new(), Vec::new());
    for (name, value) in el.attrs.iter().filter(|(name, _)| declares(name).is_none()) {
        let Some((prefix, _)) = name.split_once(':').filter(|(prefix, _)| !own.contains(prefix)) else { continue };
        note(prefix, &[], &mut needs);
        words(value).into_iter().for_each(|word| note(word, &[], &mut needs));
        attributes.push((name.clone(), value.clone()));
    }
    let mut attributes = [declared(&needs, &scope), attributes].concat();
    if attributes.iter().all(|(name, _)| declares(name).is_some()) {
        attributes.clear();
    }
    let extension = el.elements().find(|child| child.name == "bpmn:extensionElements" || child.name == "di:extension");
    let mut content = Vec::new();
    for child in extension.map(|extension| extension.children.as_slice()).unwrap_or_default() {
        match child {
            Child::El(child) => {
                let mut needs = Vec::new();
                walk(child, &mut Vec::new(), &mut needs);
                let attrs = [declared(&needs, &scope), child.attrs.clone()].concat();
                content.push(Child::El(El { attrs, ..child.clone() }));
            }
            Child::Comment(text) => content.push(Child::Comment(text.clone())),
            Child::Text(text) => assert!(text.trim().is_empty(), "{text}"),
            child => panic!("{child:?}"),
        }
    }
    Part { attributes, content, ..Part::new(of) }
}

/// The declarations of `scope` for the prefixes `needs`.
fn declared(needs: &[String], scope: &Scope) -> Vec<(String, String)> {
    needs.iter().filter_map(|prefix| Some((format!("xmlns:{prefix}"), uri_of(scope, prefix)?.to_owned()))).collect()
}

/// Notes the prefixes that `el` needs from round it, in the order of their first use. `inner` are those that it declares itself.
fn walk(el: &El, inner: &mut Vec<String>, needs: &mut Vec<String>) {
    let before = inner.len();
    inner.extend(el.attrs.iter().filter_map(|(name, _)| declares(name)).map(str::to_owned));
    let has_default = inner.iter().any(String::is_empty);
    match el.name.split_once(':') {
        Some((prefix, _)) => note(prefix, inner, needs),
        // The default namespace of the file is the file's own.
        None => assert!(has_default, "{} falls into the namespace of the file", el.name),
    }
    for (name, value) in el.attrs.iter().filter(|(name, _)| declares(name).is_none()) {
        if let Some((prefix, _)) = name.split_once(':') {
            note(prefix, inner, needs);
        }
        words(value).into_iter().for_each(|word| note(word, inner, needs));
        assert!(!(name == "xsi:type" && !value.contains(':')) || has_default, "a type falls into the namespace of the file");
    }
    for child in &el.children {
        match child {
            Child::El(child) => walk(child, inner, needs),
            Child::Text(text) => words(text).into_iter().for_each(|word| note(word, inner, needs)),
            _ => {}
        }
    }
    inner.truncate(before);
}

fn note(prefix: &str, inner: &[String], needs: &mut Vec<String>) {
    if !inner.iter().chain(needs.iter()).any(|one| one == prefix) {
        needs.push(prefix.to_owned());
    }
}

/// The words that stand directly before a colon in `text`.
fn words(text: &str) -> Vec<&str> {
    let mut pieces: Vec<&str> = text.split(':').collect();
    pieces.pop();
    let word = |piece: &str| {
        let before = piece.trim_end_matches(|c: char| c.is_alphanumeric() || "_-.".contains(c)).len();
        before + piece[before..].find(|c: char| c.is_alphabetic() || c == '_').unwrap_or(piece.len() - before)
    };
    pieces.into_iter().map(|piece| &piece[word(piece)..]).filter(|word| !word.is_empty()).collect()
}

/// `file` with the settings that stand in its written form `root`.
fn read_back(file: &File, root: &El) -> File {
    let mut again = file.clone();
    let parts = |parts: Vec<Part>| held(parts.into_iter().filter(|part| !part.attributes.is_empty() || !part.content.is_empty()).collect());
    for (shape, step) in (1..).zip(&mut again.pages[0].processes[0].content.nodes) {
        let (id, drawn) = (format!("activity_1_{shape}"), format!("activity_1_{shape}_di"));
        step.common.settings = parts(vec![taken(root, by_id(root, &id), Of::Element), taken(root, by_id(root, &drawn), Of::Shape)]);
    }
    let page = [("diagram_1", Of::Diagram), ("diagram_1_plane", Of::Plane), ("process_1", Of::Process)];
    again.pages[0].settings = parts(page.map(|(id, of)| taken(root, by_id(root, id), of)).to_vec());
    again
}

/// Every settings of `file`, those of the page first. A part without an attribute or an element is none.
fn settings_of(file: &File) -> Vec<Settings> {
    let steps = file.pages[0].processes[0].content.nodes.iter().map(|step| &step.common.settings);
    let is_there = |part: &&Part| part.attributes.iter().any(|(name, _)| declares(name).is_none()) || !part.content.is_empty();
    let whole = |settings: &Arc<Settings>| Settings { parts: settings.parts.iter().filter(is_there).cloned().collect(), ..Settings::default() };
    [&file.pages[0].settings].into_iter().chain(steps).map(whole).collect()
}

#[test]
fn composed_settings_come_back_the_same_and_the_file_with_them() {
    let mut count = 0_usize;
    for seed in 0..CASES {
        let mut maker = Maker { rng: SplitMix(seed) };
        let file = maker.file();
        let (text, told) = kept(&file);
        assert!(is_all_there(&told), "seed {seed}: {told:?}");
        let again = read_back(&file, &root(&file));
        for (one, other) in settings_of(&file).iter().zip(&settings_of(&again)) {
            assert!(same(one, other), "seed {seed}:\n{one:#?}\n{other:#?}\n{text}");
            count += one.parts.len();
        }
        let (second, told) = kept(&again);
        assert!(is_all_there(&told));
        assert!(text == second, "seed {seed}:\n{text}\n{second}");
        assert_plain_beside_them(&file);
    }
    assert!(count > 1_000, "{count}");
}

#[test]
fn the_vectors_come_back_the_same_and_the_file_with_them() {
    // The first vector's ids are its own, so its settings are read here by them.
    let file = first();
    let (text, _) = kept(&file);
    let root = root(&file);
    let mut again = file.clone();
    let at = |id: &str, of| taken(&root, by_id(&root, id), of);
    again.settings = held(vec![at("Defs", Of::Element)]);
    again.pages[0].settings = held(vec![at("Proc", Of::Process)]);
    let content = &mut again.pages[0].processes[0].content;
    let repeats = taken(&root, all(&root, "bpmn:multiInstanceLoopCharacteristics")[0], Of::Loop);
    content.nodes[1].common.settings = held(vec![at("T", Of::Element), repeats, at("T_di", Of::Shape)]);
    content.flows[0].common.settings = held(vec![at("F", Of::Element), at("F_di", Of::Shape)]);
    let original = &file.pages[0].processes[0].content;
    assert!(same(&file.settings, &again.settings) && same(&file.pages[0].settings, &again.pages[0].settings));
    assert!(same(&original.nodes[1].common.settings, &again.pages[0].processes[0].content.nodes[1].common.settings));
    assert!(same(&original.flows[0].common.settings, &again.pages[0].processes[0].content.flows[0].common.settings));
    assert_eq!(kept(&again).0, text);
}
