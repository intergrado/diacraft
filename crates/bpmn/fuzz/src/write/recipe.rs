//! The files to write that bytes stand for: each byte is a step that adds a thing, and the bytes after it say what the step leaves open. Whatever the bytes are, every reference of the file
//! names something that may stand there, and everything in the file is drawn once.

mod draws;
mod flows;
mod nodes;
mod words;

pub(super) use words::plain;

use std::sync::Arc;

use diacraft_bpmn::write::model::{Collaboration, Common, File, Key, NodeKind, Page, Plane, Process, Scope, Text, Work};

use super::bytes::Bytes;

/// A file that is being made. A step asks the bytes for all it wants to know before it adds anything, so that one that they end in adds nothing.
pub(super) struct Recipe<'d> {
    bytes: Bytes<'d>,
    file: File,
    /// The number of the last shape.
    last: u32,
    homes: Vec<Home>,
    things: Vec<Thing>,
}

/// A process or a sub-process, with what it holds so far.
struct Home {
    /// The page that shows what is in it, by its place.
    page: usize,
    of: Of,
    content: Scope,
}

/// What a home is.
enum Of {
    Process(Common),
    /// The sub-process at the place `node` among the flow nodes of the home `home`, which was made before it.
    SubProcess {
        home: usize,
        node: usize,
    },
}

/// A thing that a page shows.
#[derive(Clone, Copy)]
struct Thing {
    key: Key,
    /// The page, by its place.
    page: usize,
    what: What,
}

/// What a thing is, as far as the steps ask. `home` and `node` are the places of a flow node.
#[derive(Clone, Copy)]
enum What {
    Activity {
        home: usize,
        node: usize,
    },
    Event {
        home: usize,
        node: usize,
        catches: bool,
    },
    Gateway {
        home: usize,
        node: usize,
        may_have_default: bool,
    },
    Data,
    Pool,
    Message,
    /// A sequence flow, between two of the things.
    Sequence {
        from: usize,
        to: usize,
    },
    /// Anything else, at which an association can end.
    Other,
}

impl What {
    /// The home of a flow node, and its place among the flow nodes there.
    fn node(self) -> Option<(usize, usize)> {
        match self {
            What::Activity { home, node } | What::Event { home, node, .. } | What::Gateway { home, node, .. } => Some((home, node)),
            What::Data | What::Pool | What::Message | What::Sequence { .. } | What::Other => None,
        }
    }

    fn is_activity(self) -> bool {
        matches!(self, What::Activity { .. })
    }
}

impl<'d> Recipe<'d> {
    fn new(data: &'d [u8]) -> Recipe<'d> {
        let file = File { version: Text::from("0.3.1"), ..File::default() };
        Recipe { bytes: Bytes::new(data), file, last: 0, homes: Vec::new(), things: Vec::new() }
    }

    /// Adds what `step` stands for. `None` when the bytes end in it, and when the file has nothing for it to go to.
    fn step(&mut self, step: u8) -> Option<()> {
        match step % 21 {
            0 | 1 => self.add_activity(),
            2 => self.add_sub_process(),
            3 | 4 => self.add_event(),
            5 => self.add_gateway(),
            6 => self.add_data(),
            7 => self.add_artifact(),
            8 => self.add_message(),
            9 => self.add_pool(),
            10 => self.add_page(),
            11 | 12 => self.add_sequence(),
            13 => self.add_message_flow(),
            14 => self.add_association(),
            15 => self.add_data_flow(),
            16 => self.add_data_on_a_flow(),
            17 => self.set_default(),
            18 => self.add_role(),
            19 => self.keep_an_id(),
            _ => self.name_the_file(),
        }
    }

    /// A key that nothing has, for a shape of the page at `page`.
    fn key(&mut self, page: usize) -> Option<Key> {
        let page = self.file.pages.get(page)?.page;
        self.last = self.last.checked_add(1)?;
        Some(Key::Shape { page, shape: self.last })
    }

    /// One of the things that `is_one` says yes to, by its place.
    fn pick(&mut self, is_one: impl Fn(&Thing) -> bool) -> Option<usize> {
        let fit: Vec<usize> = self.things.iter().enumerate().filter(|(_, thing)| is_one(thing)).map(|(at, _)| at).collect();
        self.bytes.one_of(&fit)
    }

    fn thing(&self, at: usize) -> Option<Thing> {
        self.things.get(at).copied()
    }

    fn add_page(&mut self) -> Option<()> {
        let number = u32::try_from(self.file.pages.len()).ok()?.checked_add(1)?;
        let (diagram, common) = (self.diagram()?, self.common(Key::PageProcess(number))?);
        self.homes.push(Home { page: self.file.pages.len(), of: Of::Process(common), content: Scope::default() });
        self.file.pages.push(Page {
            page: number,
            plane: Plane::Process,
            collaboration: None,
            processes: Vec::new(),
            diagram,
            settings: Arc::default(),
        });
        Some(())
    }

    /// The collaboration of the page at `page`, made when it has none.
    fn collaboration(&mut self, page: usize) -> Option<&mut Collaboration> {
        let page = self.file.pages.get_mut(page)?;
        page.plane = Plane::Collaboration;
        let key = Key::Collaboration(page.page);
        Some(page.collaboration.get_or_insert_with(|| Collaboration {
            common: plain(key),
            participants: Vec::new(),
            flows: Vec::new(),
            artifacts: Vec::new(),
            page_rows: Vec::new(),
        }))
    }

    fn keep_an_id(&mut self) -> Option<()> {
        let page = self.bytes.below(self.file.pages.len())?;
        let number = self.file.pages.get(page)?.page;
        let key = match self.bytes.byte()? {
            0 => Key::Definitions,
            1 => Key::Diagram(number),
            2 => Key::PageProcess(number),
            3 => Key::Collaboration(number),
            _ => {
                let at = self.pick(|_| true)?;
                self.thing(at)?.key
            }
        };
        let id = self.id()?;
        self.file.kept.push((key, id));
        Some(())
    }

    fn name_the_file(&mut self) -> Option<()> {
        self.file.name = self.word()?;
        self.file.namespace = self.namespace()?;
        Some(())
    }

    /// The file, with what each sub-process holds in it and each process on its page.
    fn finish(mut self) -> File {
        // A sub-process is made after what holds it, so from the last to the first.
        for at in (0..self.homes.len()).rev() {
            let Some(Home { of: Of::SubProcess { home, node }, content, .. }) = self.homes.get_mut(at) else { continue };
            let (home, node, inside) = (*home, *node, std::mem::take(content));
            let holder = self.homes.get_mut(home).and_then(|home| home.content.nodes.get_mut(node));
            if let Some(NodeKind::Activity { work: Work::SubProcess { content, .. }, .. }) = holder.map(|node| &mut node.kind) {
                *content = inside;
            }
        }
        for Home { page, of, content } in self.homes {
            if let (Of::Process(common), Some(page)) = (of, self.file.pages.get_mut(page)) {
                page.processes.push(Process { common, is_public: None, content, page_rows: Vec::new() });
            }
        }
        self.file
    }
}

/// The file that `data` stands for. The first bytes make its first page, and `None` is the answer when they are too few for it.
pub(super) fn made(data: &[u8]) -> Option<File> {
    let mut recipe = Recipe::new(data);
    recipe.add_page()?;
    while let Some(step) = recipe.bytes.byte() {
        recipe.step(step).unwrap_or_default();
    }
    Some(recipe.finish())
}
