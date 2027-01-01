//! What a writer of an `.odg` said of its file, which the check does not name again.

use diacraft_doc::{Shape, ShapeRef, Sheet, SheetRef};

use super::super::meter::Stop;
use super::super::{BY_CHARACTERS, Said};
use super::{Compare, page_of_owner, turned_or_flipped};

impl Compare<'_, '_> {
    /// This comparison knowing what the model writer said of the shapes it wrote: the classes it names are left alone for them ([`Said::muted`]). A save into a file is told by
    /// [`Compare::for_splice`].
    pub(crate) fn told(mut self, said: &Said) -> Self {
        self.told = said.clone();
        self
    }

    /// What is known of the shape in hand before it is compared: whether a splice rewrote it or it is new to the file, the classes the save said already, and whether it is turned or flipped.
    pub(super) fn begin_shape(&mut self, (before, after): (&Shape, &Shape), at: &(ShapeRef, ShapeRef)) -> Result<(), Stop> {
        let owner = at.0.owner;
        let page = page_of_owner(owner);
        self.rewritten_here = self.rewritten(before, owner, self.parent_rewritten);
        self.new_here = self.splice.as_mut().is_some_and(|splice| {
            let key = (owner, before.id);
            if splice.unedited.is_some() && !splice.known.contains_key(&key) {
                splice.now.added.insert(key);
            }
            // The drawing holds the markup of the element that the shape came from in every save after the one that wrote it.
            splice.now.added.contains(&key)
        });
        (self.muted, self.pose_here) = self.splice.as_ref().map_or((0, false), |splice| {
            // What the save said of the shape has its word in the save's warnings (a route kept as the file has it, a group frame not kept, text elements written as text...): the classes it names are left alone, in
            // this save and in the saves after it, as is what the file draws no part of.
            let muted = page.and_then(|page| splice.now.muted.get(&(page, before.id)).copied()).unwrap_or(0);
            (muted | Compare::drawn_in_no_file(before), turned_or_flipped(&before.sheet))
        });
        if self.odg_model {
            self.muted = page.and_then(|page| self.told.muted.get(&(page, before.id)).copied()).unwrap_or(0);
            self.pose_here = turned_or_flipped(&before.sheet) && before.ext.get().is_some_and(|data| !data.odf.held.is_empty());
        }
        self.muted |= self.unseen_gradient(before, at)?;
        // (A save to a VSDX file numbers the runs of a text in their order.)
        if self.has_other_numbers(before.text.as_deref(), after.text.as_deref())? {
            self.muted |= BY_CHARACTERS;
        }
        self.members.stands = self.stands_on_its_place(at)?;
        // (A member that was turned or flipped with its group has the outline and the connection points of one turned by itself.)
        self.pose_here |= self.members.stands && turned_or_flipped(&after.sheet);
        Ok(())
    }

    /// The sheet of the shape in hand against the file's. **Where the rows of its text are told by their characters** ([`BY_CHARACTERS`]: the file numbers them anew, by the runs it says), no
    /// text row is held against the row of its number; the look of each character is still compared ([`Compare::rows_of_characters`]).
    pub(super) fn sheet_of_shape(&mut self, sheets: &(SheetRef, SheetRef), before: &Sheet, after: &Sheet) -> Result<u32, Stop> {
        if self.muted & BY_CHARACTERS == 0 {
            return self.sheet(sheets, before, after);
        }
        let unnumbered = |sheet: &Sheet| {
            let mut sheet = sheet.clone();
            sheet.remove_sections(|section| matches!(section.name.as_str(), "Character" | "Paragraph" | "Tabs"));
            sheet
        };
        self.sheet(sheets, &unnumbered(before), &unnumbered(after))
    }
}
