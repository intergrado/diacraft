//! The check of an `.odg` that a save wrote: the file is read back whole where the memory that the save has left holds a second drawing like the one that is saved, and in parts where it does not. The
//! two say the same of a file; the check in parts takes longer.

use diacraft_doc::Document;
use diacraft_odg::{ErrorKind, LimitKind, Limits, OdgError, ReadBeside, ShapesPart};

use super::compare::{self, Compare, InParts};
use super::meter::Stop;
use super::tables::{gone_by_now, without_parts};
use super::{Beside, CHECKS_BY, Class, Outcome, Rewritten, Said, found, tampered, unread};
use crate::odgfile::{GroupMarks, RoutesSaved, read_objects, read_themes};

/// The check that a save makes ([`Asked::by_the_room`]).
pub(super) const BY_THE_ROOM: Checks = |asked, bytes, room| asked.by_the_room(bytes, room);

/// What an `.odg` that was written is asked for.
pub(super) struct Asked<'b> {
    /// The drawing that was saved, its pages in the order that the file has them in.
    before: &'b Document,
    /// Of a save into the drawing's own file: the drawing as that was last read or saved, and what the saves before rewrote.
    splice: Option<(Option<&'b Document>, &'b Rewritten)>,
    said: &'b Said,
    beside: Beside<'b>,
    macros_left_out: bool,
}

/// The check of a file by one [`Asked`], given its bytes and the room.
pub(super) type Checks = fn(&Asked<'_>, &[u8], u64) -> (Outcome, Rewritten);

impl<'b> Asked<'b> {
    /// The comparison with `after`, what the file reads back as.
    pub(super) fn compared_with<'d>(&self, after: &'d Document) -> Compare<'d, 'd>
    where
        'b: 'd,
    {
        let walk = Compare::new(self.before, after, self.macros_left_out, compare::budget(self.before, after));
        let walk = match self.splice {
            Some((baseline, earlier)) => walk.for_splice(baseline, earlier, self.said),
            None => walk.for_odg_model().told(self.said),
        };
        walk.with_beside(self.beside)
    }

    /// Reads `bytes` back within `room` bytes of memory, as an Open reads them, and compares them.
    pub(super) fn by_the_room(&self, bytes: &[u8], room: u64) -> (Outcome, Rewritten) {
        let ways = ReadBeside::of(bytes, self.before, room, &Limits { threads: 1, ..Limits::default() });
        if let Some(limits) = &ways.whole {
            match read_objects(bytes, limits) {
                Ok((after, _)) => {
                    let changed = tampered(&after);
                    return self.whole(changed.as_ref().unwrap_or(&after));
                }
                // (What has no room as a whole may have it in parts.)
                Err(e) if e.kind() == ErrorKind::TooBig && ways.in_parts.is_some() => {}
                Err(e) => return self.unread(e.class()),
            }
        }
        let Some((limits, most_bytes)) = &ways.in_parts else { return self.unread(LimitKind::Items.class()) };
        self.in_parts(bytes, limits, *most_bytes).unwrap_or_else(|e| self.unread(e.class()))
    }

    /// Compares `after`, all that the file reads back as.
    pub(super) fn whole(&self, after: &Document) -> (Outcome, Rewritten) {
        let mut walk = self.compared_with(after);
        let ran = walk.run();
        self.found(&walk, ran)
    }

    /// Reads `bytes` twice within `limits`, all but the shapes and then those, and compares the shapes as they come, at most `most_bytes` of them held at a time.
    pub(super) fn in_parts(&self, bytes: &[u8], limits: &Limits, most_bytes: u64) -> Result<(Outcome, Rewritten), OdgError> {
        let (mut frame, unrouted, form) = diacraft_odg::read_frame(bytes, limits).map(|(frame, report)| (frame, report.unrouted, report.form))?;
        read_themes(&mut frame.doc);
        // Each part takes the marks of its groups, as a read of the whole file does.
        let marks = GroupMarks::of(&frame.doc, form);
        let routes = RoutesSaved::of(self.before, &unrouted, |page, shape| self.is_told_of((page, shape), Class::Geometry));
        let mut walk = InParts::new(self.compared_with(&frame.doc), frame.rolls());
        let mut each = |mut part: ShapesPart| {
            routes.give(&mut part);
            marks.mark(part.page, &mut part.shapes);
            walk.part(part)
        };
        diacraft_odg::read_parts(bytes, limits, &frame, most_bytes, &mut each)?;
        Ok(self.of_parts(walk))
    }

    /// Whether this save, or one before it into the same file, said that the file does not hold `class` of the shape at `at`, the `ID`s of its page and its own.
    fn is_told_of(&self, at: (u32, u32), class: Class) -> bool {
        let earlier = self.splice.and_then(|(_, earlier)| earlier.muted.get(&at));
        self.said.muted.get(&at).into_iter().chain(earlier).any(|muted| muted & class.bit() != 0)
    }

    /// What a comparison with a file in parts says once all of them have come.
    pub(super) fn of_parts(&self, walk: InParts<'_>) -> (Outcome, Rewritten) {
        let (walk, ran) = walk.finish();
        self.found(&walk, ran)
    }

    fn found(&self, walk: &Compare<'_, '_>, ran: Result<(), Stop>) -> (Outcome, Rewritten) {
        (found(walk, ran, self.splice.is_some()), walk.rewrote())
    }

    fn unread(&self, class: &str) -> (Outcome, Rewritten) {
        (unread(class), self.splice.map(|(_, earlier)| earlier.clone()).unwrap_or_default())
    }
}

/// The check of an `.odg` the `.odg` writer made from `before`: the file read back as an Open reads it, and compared. `room` is the memory that the save has left for it.
pub(crate) fn check_odg(before: &Document, bytes: &[u8], macros_left_out: bool, said: &Said, beside: Beside<'_>, room: u64) -> Outcome {
    // An `.odg` reads its background pages after its other pages, wherever the drawing has them: the pages are compared in that order.
    let ordered = diacraft_odg::file_order(before);
    let before = ordered.as_ref().unwrap_or(before);
    let without = without_parts(before, &said.gone);
    let before = without.as_ref().unwrap_or(before);
    CHECKS_BY.get()(&Asked { before, splice: None, said, beside, macros_left_out }, bytes, room).0
}

/// The check of a save that splices into the drawing's own `.odg`: `before` is the drawing the save was made from, `baseline` the drawing as the file was last read or saved, `earlier`
/// what the saves before rewrote, and `bytes` the file written. What the save rewrote and what it left as it was are judged apart ([`Compare::for_splice`]).
/// Gives what the file has had rewritten by now, for the next save.
pub(crate) fn check_odg_splice(
    before: &Document,
    baseline: Option<&Document>,
    (earlier, said): (&Rewritten, &Said),
    bytes: &[u8],
    macros_left_out: bool,
    beside: Beside<'_>,
    room: u64,
) -> (Outcome, Rewritten) {
    let ordered = diacraft_odg::file_order(before);
    let before = ordered.as_ref().unwrap_or(before);
    // The pictures beside tables that this save, or one before it, took out are not asked for.
    let gone = gone_by_now(&earlier.gone, said);
    let without = without_parts(before, &gone);
    let before = without.as_ref().unwrap_or(before);
    let (outcome, mut rewritten) = CHECKS_BY.get()(&Asked { before, splice: Some((baseline, earlier)), said, beside, macros_left_out }, bytes, room);
    rewritten.gone = gone;
    (outcome, rewritten)
}
