//! The shapes of one page.

mod kept_routes;
mod markup_words;
mod skipped;
mod unrouted;
mod weight;

use crate::PageSource;

use crate::members::from_master::LeftToMaster;
use crate::members::given::GivenName;
use crate::write::elements::groups::GroupGlue;

use crate::index::{HeldPage, PageRead};

use diacraft_doc::Page;

use std::collections::HashMap;

use std::sync::Arc;

/// The shapes of one page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageShapes {
    /// Where the page came from.
    pub source: PageSource,
    /// The ordinal of each modelled shape's element, by the shape's `ID`.
    ordinals: HashMap<u32, u32>,
    /// Group element ordinals with a member carrying evidence of its formula-controlled native position.
    pub(crate) marked_groups: std::collections::HashSet<u32>,
    /// The ordinals of the elements that are no shape of the drawing and are kept as they are ([`PageShapes::note_marker`]), in document order.
    kept: Vec<u32>,
    /// The elements that are a group's own figure (a custom shape of a group whose own style carries `diacraft:face`), in document order: each as its ordinal
    /// and the ordinal of the group it stands in. Numbered as every shape element is, folded into the group, and no shape of the model. A save writes each again, or takes it out, with its group.
    faces: Vec<(u32, u32)>,
    /// The `ID`s of the shapes whose element is a `draw:g`: a group that lost its members is one still, and the model alone does not say it.
    groups: std::collections::HashSet<u32>,
    /// The `ID`s of the groups that lost their members and whose element is the plain shape that the group draws then: an undo, or a shape put into it, may make the shape a `draw:g`.
    once_groups: std::collections::HashSet<u32>,
    /// The shapes of the page that stand for members a group leaves to its master (item 5): each has an element and an ordinal as a member has, and is no shape of the drawing.
    left_to_master: Vec<LeftToMaster>,
    /// Drawing shape elements numbered on the page.
    elements: u32,
    /// The largest `ID` the page holds or reserved.
    high_water: u32,
    /// The `ID`s of the shapes the reader found to be copies: their own style carries a DiaCraft id an earlier shape of the page carries too, so they
    /// are read from their native markup alone, in document order. A save says so in a note.
    copies: Vec<u32>,
    /// The `ID`s of the shapes that carry tier 2: their own style holds attributes of DiaCraft's extension that the reader put over the markup. A save
    /// looks in the style of a shape it edits only for these, so that the edit of a shape with none costs what it did.
    tier2: std::collections::HashSet<u32>,
    /// Local line and fill expressions accepted from the file or carried by the last save. The source text is shared with the sheet.
    shape_colour_formulas: HashMap<(u32, &'static str), Arc<str>>,
    /// Sorted row keys, shared by successive saves of shapes whose text did not change.
    run_colour_rows: HashMap<u32, Arc<[RunColourRow]>>,
    /// The keys of the tier-2 items of each shape that tier 3 found stale (the native outputs they rested on changed) and the reader dropped, by the shape's `ID`.
    /// A save that rewrites such a shape's extension takes these items out of what the style carries, so that an edit of the shape cannot bring a stale
    /// item back as a current one.
    stale: std::collections::HashMap<u32, Vec<crate::ext::fingerprint::Key>>,
    /// The links to a master that tier 3 found stale and the reader dropped, by the shape's `ID`: the `Master` and `MasterShape` they held.
    stale_links: Vec<(u32, MasterLink)>,
    /// The shapes whose carried `User` section was given a row for the title or the description of the element. Taken out by the read itself
    /// ([`take_given_alt`](Self::take_given_alt)), so an index a read or a save gives holds none.
    given_alt: Vec<GivenAlt>,
    /// The native outputs of the markup that the tier-2 items of a shape rest on, by the shape's `ID`, as the file had them when it was read: what a save that
    /// writes the shape's extension stamps the fingerprints it lacks from.
    natives: std::collections::HashMap<u32, crate::ext::tier3::Natives>,
    /// The fingerprints of the words of each group and of their formatting, as the markup of its face says them, by the group's `ID`: for the groups whose data of their words rides on the face.
    face_words: HashMap<u32, crate::ext::fingerprint::WordsFps>,
    /// The fingerprint of `draw:name` of the shapes whose natives are no more than that (every other shape): a map of its own, so that a drawing of many plain shapes
    /// holds eight bytes for each and not a whole set of natives.
    names: std::collections::HashMap<u32, crate::ext::fingerprint::Fp>,
    /// What the markup says of the words of each shape that keeps them on one line or places them across, by the shape's `ID`.
    words: HashMap<u32, crate::read::styling::words::MarkupWords>,
    /// The `ID`s of the shapes whose words stand at the top by the reader's default, since their styles name no height.
    top_words: std::collections::HashSet<u32>,
    /// The shapes whose words have margins that the reader gives, since no style of theirs names them, by the shape's `ID`:
    /// the sides, as bits in the order of the margin cells (top, bottom, left, right).
    default_margins: HashMap<u32, u8>,
    /// The page that the index holds beside the drawing, and which of the two it is. **As saved**, the page as the model had it when a save made or changed it: what the next save compares the
    /// model with, in place of what the file reads as. A save writes less of a new shape than a read gives it back (a read adds sections, formulas and attributes of its own), so the file
    /// read again is not the model saved; the model saved is. **As read**, the page of the drawing that the reader gave with this index, which no save has changed since.
    pub(super) held_page: Option<HeldPage>,
    /// The route the file holds of each connector whose route a save **kept**, in this session or before the file was read (a hop in the model, which a path has no place for; the route rows),
    /// by the connector's `ID`: its corners and its line jumps ([`FileRoute`](crate::index::FileRoute)). The model as saved
    /// ([`saved`](Self::saved)) holds the route the model has; the file holds this one. The next save compares the model's route with this one, and not with the baseline's, so a route that
    /// lost its hop is written when it is not the file's. A route a save writes has no entry: the file holds the model's.
    kept_routes: Arc<HashMap<u32, kept_routes::KeptRoute>>,
    /// The `ID` the model's page had when this index was made: a save finds the entry of a page of the model by it, since the pages of a model are
    /// added, taken away and put in another order by their `ID`s. `None` for an entry made without one, which is no page's by `ID` (every `u32` is an `ID` a page may
    /// have: a file's document file can give a page `4294967295`, so no value of the number stands for "none").
    pub(super) page_id: Option<u32>,
    /// The page has a layer set of its own, whose rows it reads in place of the document's: a layer a save declares in the document's set is
    /// no layer of this page's markup. Said by the reader; an entry a save makes says false.
    own_layers: bool,
    /// The page's annotation children (`office:annotation`, or LibreOffice's `officeooo:annotation`) that the reader took as the document's comments, each by its place among
    /// the page's annotation children, ascending: a save that rewrites the page's comments takes these elements out and leaves the others, which the model does not hold.
    comment_places: Vec<u32>,
    /// How many annotation children the page has: the places above are among them.
    comment_total: u32,
    /// What the file's connectors name the points of each group of the page by, for those whose entry in DiaCraft's document file says it, by the group's `ID`: the numbering the file's
    /// connectors are written by. A save compares it with the numbering it writes now and writes the ends glued to the group again when they differ.
    group_glue: HashMap<u32, GroupGlue>,
    /// The groups of the page that the file holds under another name than the one they were given, by the group's `ID`: the names of [`GivenName`].
    given: HashMap<u32, GivenName>,
    /// The connectors whose element holds no path, each with the skew the element says. Taken out by the read itself ([`ShapeIndex::take_unrouted`](crate::ShapeIndex)), so an index a read or a save
    /// gives holds none.
    unrouted: Vec<unrouted::NoPath>,
    /// What the read that gave this entry said of the page beside its shapes.
    pub(super) read: PageRead,
}

/// A shape with a link to a master whose texts may be the master's: the title and the description of its element, for which its carried `User` section was given rows, and its words.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GivenAlt {
    pub id: u32,
    pub link: MasterLink,
    /// The names of the rows it was given.
    pub rows: Vec<&'static str>,
    /// DiaCraft's data says that its words are the master's.
    pub words: bool,
}

/// The `Master` and `MasterShape` of a shape's link to a master.
pub(crate) type MasterLink = (Option<u32>, Option<u32>);

/// A Character section and row in which the source held a local colour expression.
type RunColourRow = (Option<u32>, Option<u32>);

impl PageShapes {
    pub(crate) fn new(source: PageSource) -> PageShapes {
        PageShapes {
            marked_groups: Default::default(),
            source,
            ordinals: HashMap::new(),
            kept: Vec::new(),
            faces: Vec::new(),
            groups: Default::default(),
            once_groups: Default::default(),
            left_to_master: Vec::new(),
            elements: 0,
            high_water: 0,
            copies: Vec::new(),
            tier2: Default::default(),
            shape_colour_formulas: HashMap::new(),
            run_colour_rows: HashMap::new(),
            stale: Default::default(),
            stale_links: Vec::new(),
            given_alt: Vec::new(),
            natives: Default::default(),
            face_words: HashMap::new(),
            names: Default::default(),
            words: HashMap::new(),
            top_words: Default::default(),
            default_margins: Default::default(),
            held_page: None,
            kept_routes: Arc::default(),
            page_id: None,
            own_layers: false,
            comment_places: Vec::new(),
            comment_total: 0,
            group_glue: HashMap::new(),
            given: HashMap::new(),
            unrouted: Vec::new(),
            read: PageRead::default(),
        }
    }

    /// What the read that gave this entry said of the page beside its shapes.
    pub(crate) fn read(&self) -> &PageRead {
        &self.read
    }

    /// What the read that gives this entry says of the page beside its shapes, for it to say more.
    pub(crate) fn read_mut(&mut self) -> &mut PageRead {
        &mut self.read
    }

    /// The places, among the page's annotation children, of those the reader took as comments, and how many annotation children the page has.
    pub fn comments(&self) -> (&[u32], u32) {
        (&self.comment_places, self.comment_total)
    }

    /// Says which of the page's `total` annotation children are the model's comments.
    pub(crate) fn set_comments(&mut self, places: Vec<u32>, total: u32) {
        self.comment_places = places;
        self.comment_total = total;
    }

    /// Whether the page reads the rows of a layer set of its own, and not the document's.
    pub(crate) fn own_layers(&self) -> bool {
        self.own_layers
    }

    /// Says whether the page reads the rows of a layer set of its own.
    pub(crate) fn set_own_layers(&mut self, own: bool) {
        self.own_layers = own;
    }

    /// The `ID` the model's page had when the index was made, `None` for an entry made without one.
    pub fn page_id(&self) -> Option<u32> {
        self.page_id
    }

    /// This entry, for the page of the model whose `ID` is `id`.
    pub(crate) fn with_page_id(mut self, id: u32) -> PageShapes {
        self.page_id = Some(id);
        self
    }

    /// The page that the index holds beside the drawing: as the reader gave it, or as the last save that made or changed it had it. `None` for an entry made without one.
    pub fn held_page(&self) -> Option<&HeldPage> {
        self.held_page.as_ref()
    }

    /// The page as the model had it when a save made or changed the page, if one did: the baseline of the next save. A page as read is none.
    pub(crate) fn saved(&self) -> Option<&Arc<Page>> {
        self.held_page.as_ref()?.as_saved()
    }

    /// These shapes, with `page` as the model's baseline for them.
    pub(crate) fn with_saved(mut self, page: Arc<Page>) -> PageShapes {
        self.held_page = Some(HeldPage::AsSaved(page));
        self
    }

    /// What the file's connectors name the points of the groups by, for the groups whose entries say it (the field's note), by the group's `ID`.
    pub(crate) fn group_glue(&self) -> &HashMap<u32, GroupGlue> {
        &self.group_glue
    }

    /// These shapes, with `glue` as what the file's connectors name the points of the groups by.
    pub(crate) fn with_group_glue(mut self, glue: HashMap<u32, GroupGlue>) -> PageShapes {
        self.group_glue = glue;
        self
    }

    /// The groups of the page that the file holds under another name than the one they were given, by `ID`.
    pub fn given(&self) -> &HashMap<u32, GivenName> {
        &self.given
    }

    /// These shapes, with `given` as the groups the file holds under another name.
    pub(crate) fn with_given(mut self, given: HashMap<u32, GivenName>) -> PageShapes {
        self.given = given;
        self
    }

    /// A page's shapes from the parts the writer works out after a save: where each modelled shape's element now is, the kept ones, how many
    /// shape elements the page holds, and the high-water mark (which a deleted shape's `ID` stays in, so that it is not given out again).
    pub(crate) fn from_parts(source: PageSource, ordinals: HashMap<u32, u32>, kept: Vec<u32>, elements: u32, high_water: u32) -> PageShapes {
        PageShapes { ordinals, kept, elements, high_water, ..PageShapes::new(source) }
    }

    /// Notes that the shape `id` is a copy: read without the DiaCraft data its style carries, because an earlier shape holds the same id.
    pub(crate) fn note_copy(&mut self, id: u32) {
        self.copies.push(id);
    }

    /// Notes that the shape `id` carries tier 2.
    pub(crate) fn note_tier2(&mut self, id: u32) {
        self.tier2.insert(id);
    }

    /// Notes that tier 3 found items of the shape `id` stale and the reader dropped them (`keys`), and the link to a master among them (`link`).
    pub(crate) fn note_stale(&mut self, id: u32, keys: Vec<crate::ext::fingerprint::Key>, link: Option<MasterLink>) {
        if let Some(link) = link {
            self.stale_links.push((id, link));
        }
        self.stale.entry(id).or_insert(keys);
    }

    /// Notes that the carried `User` section of a shape was given rows for the title and the description of its element.
    pub(crate) fn note_given_alt(&mut self, given: GivenAlt) {
        self.given_alt.push(given);
    }

    /// What [`note_given_alt`](Self::note_given_alt) noted so far, in document order.
    pub(crate) fn given_alt(&self) -> &[GivenAlt] {
        &self.given_alt
    }

    /// Takes out what [`note_given_alt`](Self::note_given_alt) noted, in document order.
    pub(crate) fn take_given_alt(&mut self) -> Vec<GivenAlt> {
        std::mem::take(&mut self.given_alt)
    }

    /// Notes the native outputs the tier-2 items of the shape `id` rest on, as the file has them.
    pub(crate) fn note_natives(&mut self, id: u32, natives: crate::ext::tier3::Natives) {
        // The first note of an `ID` stands (a copy holds the `ID` of the shape it is a copy of), whichever map it went to.
        if self.natives.contains_key(&id) || self.names.contains_key(&id) {
            return;
        }
        match natives.name {
            Some(name) if natives.is_name_only() => {
                self.names.entry(id).or_insert(name);
            }
            _ => {
                self.natives.entry(id).or_insert(natives);
            }
        }
    }

    /// The native outputs of the shape `id` as the file had them when it was read: those its tier-2 items rest on, and its `draw:name`'s.
    pub(crate) fn natives(&self, id: u32) -> Option<crate::ext::tier3::Natives> {
        match self.natives.get(&id) {
            Some(held) => Some(held.clone()),
            None => self.names.get(&id).map(|name| crate::ext::tier3::Natives { name: Some(*name), ..Default::default() }),
        }
    }

    /// Whether the file's own markup for `name` of the shape `id` is the value the constant `cell` holds: the fingerprint the cell's tier-2 item rests on is
    /// the one that constant makes. A caller that would replace a formula of the model with the constant it works out to (the engine's flattening of a colour a
    /// person chose) asks this first: when the file already says that value, the formula is the file's own, and replacing it would lose it.
    pub fn native_cell_is(&self, id: u32, name: &str, cell: &diacraft_doc::Cell) -> bool {
        self.natives.get(&id).and_then(|n| n.cells.get(name)).is_some_and(|said| said.own == crate::ext::fingerprint::cell_fp(name, Some(cell)))
    }

    /// The fingerprint of the formatting of the text of each shape of the page whose natives hold one, and of the words of each group whose face has one, by the `ID`: the shapes and groups whose
    /// carried text a save stamps with it.
    pub(crate) fn formats(&self) -> Vec<(u32, crate::ext::fingerprint::Fp)> {
        let shapes = self.natives.iter().filter_map(|(id, n)| n.format.map(|f| (*id, f)));
        shapes.chain(self.face_words.iter().filter_map(|(id, (_, format))| format.map(|f| (*id, f)))).collect()
    }

    /// The fingerprint of the formatting of the words of the shape `id`, as [`PageShapes::formats`] has it.
    pub(crate) fn format(&self, id: u32) -> Option<crate::ext::fingerprint::Fp> {
        let of_the_face = self.face_words.get(&id).and_then(|(_, format)| *format);
        of_the_face.or_else(|| self.natives.get(&id).and_then(|natives| natives.format))
    }

    /// Notes the fingerprints of the words of the group `id`, whose face's natives hold them.
    pub(crate) fn note_face_words(&mut self, id: u32, words: crate::ext::fingerprint::WordsFps) {
        self.face_words.entry(id).or_insert(words);
    }

    /// The fingerprints of the words of the group `id` as its face's markup says them, when DiaCraft's data of the words is on the face.
    pub(crate) fn face_words(&self, id: u32) -> Option<crate::ext::fingerprint::WordsFps> {
        self.face_words.get(&id).copied()
    }

    /// The keys of the items of the shape `id` that tier 3 found stale when the file was read.
    pub(crate) fn stale(&self, id: u32) -> &[crate::ext::fingerprint::Key] {
        self.stale.get(&id).map_or(&[], Vec::as_slice)
    }

    /// The links to a master that tier 3 found stale, by the shape's `ID`, in document order.
    pub(crate) fn stale_links(&self) -> &[(u32, MasterLink)] {
        &self.stale_links
    }

    /// Whether this shape colour still holds the expression accepted from the file or carried by the last save.
    pub fn matches_shape_colour_formula(&self, id: u32, name: &str, cell: &diacraft_doc::Cell) -> bool {
        let diacraft_doc::FormulaSlot::Local(formula) = &cell.formula else { return false };
        self.shape_colour_formulas.get(&(id, name)) == Some(&formula.source)
    }

    pub(crate) fn note_shape_colour_formulas<E>(
        &mut self,
        id: u32,
        sheet: &diacraft_doc::Sheet,
        mut charge: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<(), E> {
        for name in ["LineColor", "FillForegnd"] {
            match sheet.cell(name).map(|c| &c.formula) {
                Some(diacraft_doc::FormulaSlot::Local(formula)) => {
                    charge(2)?;
                    self.shape_colour_formulas.insert((id, name), Arc::clone(&formula.source));
                }
                _ => {
                    self.shape_colour_formulas.remove(&(id, name));
                }
            }
        }
        Ok(())
    }

    pub(crate) fn keep_shape_colour_formulas<E>(&mut self, old: &PageShapes, mut charge: impl FnMut(usize) -> Result<(), E>) -> Result<(), E> {
        for (&key, source) in &old.shape_colour_formulas {
            if self.ordinals.contains_key(&key.0) {
                charge(2)?;
                self.shape_colour_formulas.insert(key, Arc::clone(source));
            }
        }
        Ok(())
    }

    /// Whether this character row of `id` already held a colour expression in the file.
    #[cfg_attr(not(any(test, kani)), expect(dead_code, reason = "the colour lookup proof and tests read it"))]
    pub(crate) fn has_run_colour_formula(&self, id: u32, section: Option<u32>, row: Option<u32>) -> bool {
        self.run_colour_rows.get(&id).is_some_and(|rows| rows.binary_search(&(section, row)).is_ok())
    }

    /// Index only local expressions. Pay for the row keys and the shape's map entry before allocating them.
    pub(crate) fn note_run_colour_rows<E>(
        &mut self,
        id: u32,
        sheet: &diacraft_doc::Sheet,
        mut charge: impl FnMut(usize) -> Result<(), E>,
    ) -> Result<(), E> {
        let mut rows = Vec::new();
        for section in sheet.sections.iter().filter(|s| s.name.as_str() == "Character") {
            for row in &section.rows {
                if row.cells.get("Color").is_some_and(|c| matches!(c.formula, diacraft_doc::FormulaSlot::Local(_))) {
                    charge(if rows.is_empty() { 4 } else { 1 })?;
                    rows.push((section.ix, row.ix));
                }
            }
        }
        if rows.is_empty() {
            self.run_colour_rows.remove(&id);
        } else {
            rows.sort_unstable();
            rows.dedup();
            self.run_colour_rows.insert(id, rows.into());
        }
        Ok(())
    }

    /// Keep the rows of surviving shapes when their elements are renumbered.
    pub(crate) fn keep_run_colour_rows<E>(&mut self, old: &PageShapes, mut charge: impl FnMut(usize) -> Result<(), E>) -> Result<(), E> {
        for (&id, rows) in &old.run_colour_rows {
            if self.ordinals.contains_key(&id) {
                charge(2)?;
                self.run_colour_rows.insert(id, Arc::clone(rows));
            }
        }
        Ok(())
    }

    /// Whether the shape `id` carried tier 2 when the file was read.
    pub fn has_tier2(&self, id: u32) -> bool {
        self.tier2.contains(&id)
    }

    /// The `ID`s of the shapes read as copies, in document order.
    pub fn copies(&self) -> &[u32] {
        &self.copies
    }

    /// Each modelled shape's element ordinal, by `ID`.
    pub(crate) fn ordinal_map(&self) -> &HashMap<u32, u32> {
        &self.ordinals
    }

    /// Notes an element numbered `ordinal` whose shape has `id`.
    pub(crate) fn note(&mut self, ordinal: u32, id: u32) {
        self.elements = self.elements.max(ordinal);
        self.high_water = self.high_water.max(id);
        self.ordinals.entry(id).or_insert(ordinal);
    }

    /// Notes an element numbered `ordinal` that an earlier build wrote for a deleted-member marker (item 7): a marker is no shape of the drawing, so it takes no ordinal by `ID`
    /// and is no part of the high-water mark. The element is kept as it is.
    pub(crate) fn note_marker(&mut self, ordinal: u32) {
        self.elements = self.elements.max(ordinal);
        self.kept.push(ordinal);
    }

    /// Notes an element numbered `ordinal` that is the own figure of the group numbered `group`: no shape of the model, and no element kept as it is either.
    pub(crate) fn note_face(&mut self, ordinal: u32, group: u32) {
        self.elements = self.elements.max(ordinal);
        self.faces.push((ordinal, group));
    }

    /// Notes the shape numbered `ordinal`, or one inside it, that stands for a member a group leaves to its master: its `ID` is none of the drawing's, so it is no part of the high-water mark.
    pub(crate) fn note_of_master(&mut self, ordinal: u32, id: u32) {
        self.elements = self.elements.max(ordinal);
        self.ordinals.entry(id).or_insert(ordinal);
    }

    /// Notes that the shape `id` stands for a member the group `group` leaves to its master.
    pub(crate) fn leave_to_master(&mut self, group: u32, id: u32) {
        self.left_to_master.push(LeftToMaster { group, id, shape: None });
    }

    /// The shapes that stand for members the groups of the page leave to their masters.
    pub(crate) fn left_to_master(&self) -> &[LeftToMaster] {
        &self.left_to_master
    }

    /// Keeps the shapes taken out of the drawing for the members left to a master, by their `ID`.
    pub(crate) fn hold_left_to_master(&mut self, taken: &mut HashMap<u32, Option<Arc<diacraft_doc::Shape>>>) {
        for left in &mut self.left_to_master {
            left.shape = taken.remove(&left.id).flatten();
        }
    }

    /// Whether the file has an element for the member of the group `group` that stands for the shape `of` of its master.
    pub fn has_the_member_of_master(&self, group: u32, of: u32) -> bool {
        self.left_to_master.iter().any(|left| left.group == group && left.shape.as_ref().is_some_and(|shape| shape.master_shape == Some(of)))
    }

    /// These shapes, with `left` as those that stand for members left to a master.
    pub(crate) fn with_left_to_master(mut self, left: Vec<LeftToMaster>) -> PageShapes {
        if left.iter().any(|left| left.id == self.high_water) {
            let of_master: std::collections::HashSet<u32> = left.iter().map(|left| left.id).collect();
            self.high_water = self.ordinals.keys().copied().filter(|id| !of_master.contains(id)).max().unwrap_or(0);
        }
        self.left_to_master = left;
        self
    }

    /// Notes that the element of the shape `id` is a `draw:g`.
    pub(crate) fn note_group(&mut self, id: u32) {
        self.groups.insert(id);
    }

    /// Whether the element of the shape `id` is a `draw:g`.
    pub fn is_group(&self, id: u32) -> bool {
        self.groups.contains(&id)
    }

    /// Whether the shape `id` is a group that lost its members and has the plain shape it draws for its element: a save writes it anew, as a `draw:g`, when it holds shapes again.
    pub fn was_a_group(&self, id: u32) -> bool {
        self.once_groups.contains(&id)
    }

    /// Notes that the shape `id` is a group without its members, when the page has an element for it that is no `draw:g`.
    pub(crate) fn note_once_group(&mut self, id: u32) {
        if self.ordinals.contains_key(&id) && !self.groups.contains(&id) {
            self.once_groups.insert(id);
        }
    }

    /// These shapes, with `groups` as the shapes whose element is a `draw:g`; `before` is the page as the save found it.
    pub(crate) fn with_groups(mut self, groups: std::collections::HashSet<u32>, before: &PageShapes) -> PageShapes {
        let once = before.groups.union(&before.once_groups).copied();
        self.once_groups = once.filter(|id| !groups.contains(id) && self.ordinals.contains_key(id)).collect();
        self.groups = groups;
        self
    }

    /// These shapes, with `faces` as the elements that are a group's own figure (each its ordinal and its group's), sorted into document order.
    pub(crate) fn with_faces(mut self, mut faces: Vec<(u32, u32)>) -> PageShapes {
        faces.sort_unstable();
        self.faces = faces;
        self
    }

    /// The elements that are a group's own figure, in document order: each its ordinal and the ordinal of its group.
    pub fn faces(&self) -> &[(u32, u32)] {
        &self.faces
    }

    /// The ordinal of the element of the own figure of the group numbered `group`, when it has one.
    pub(crate) fn face_of_group(&self, group: u32) -> Option<u32> {
        self.faces.iter().find(|(_, g)| *g == group).map(|(face, _)| *face)
    }

    /// Whether the ordinals the page holds, modelled, kept and a group's own figures together, are the numbers 1 to the number of elements, each once: every element
    /// the reader numbers is a shape of the model, a marker kept as it is, or a group's own figure.
    pub(crate) fn ordinals_fit(&self) -> bool {
        let mut seen = std::collections::HashSet::new();
        let within = |o: &u32| (1..=self.elements).contains(o);
        self.ordinals.values().chain(self.kept.iter()).chain(self.faces.iter().map(|(face, _)| face)).all(|o| within(o) && seen.insert(*o))
            && seen.len() == self.elements as usize
    }

    /// The ordinal of the element of the shape `id`, from 1 in document order.
    pub fn ordinal(&self, id: u32) -> Option<u32> {
        self.ordinals.get(&id).copied()
    }

    /// How many shapes are modelled.
    pub fn modelled(&self) -> usize {
        self.ordinals.len()
    }

    /// The ordinals of the elements kept without a shape in the model, in document order.
    pub fn kept(&self) -> &[u32] {
        &self.kept
    }

    /// How many drawing shape elements the page holds.
    pub fn elements(&self) -> u32 {
        self.elements
    }

    /// The largest `ID` the page holds or reserved.
    pub fn high_water(&self) -> u32 {
        self.high_water
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/index/page_shapes/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/odg/src/index/page_shapes/fixtures.rs"]
mod fixtures;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/odg/src/index/page_shapes/kani_proofs.rs"]
mod kani_proofs;
