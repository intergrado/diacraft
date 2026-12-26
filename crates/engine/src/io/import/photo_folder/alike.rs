//! The files of a folder whose names are alike but for letter case, and which of them each spelling of a person's name takes.
//! Each file is opened at most once, and is looked at about once however many spellings ask.

use std::collections::HashMap;
use std::sync::Arc;

use super::{Limits, Listed, PassedOver, Photo, Photos, read_one};

/// The files of one [`key`](super::key), in the order they are tried: by type, then by name.
pub(super) struct Alike<'a> {
    files: &'a [Listed],
    /// What opening each file gave.
    opened: Vec<Opened>,
    /// The places of the files of each spelling.
    spelled: HashMap<&'a str, Vec<usize>>,
    /// The first place that is not known to fail.
    next: usize,
}

/// What opening a file gave.
#[derive(Clone)]
enum Opened {
    /// The file has not been opened.
    No,
    /// It could not be read, or is no picture: it is passed over.
    Failed,
    /// Its picture.
    Read(Arc<Photo>),
}

impl<'a> Alike<'a> {
    pub(super) fn new(files: &'a [Listed]) -> Self {
        let mut spelled: HashMap<&str, Vec<usize>> = HashMap::new();
        for (at, file) in files.iter().enumerate() {
            spelled.entry(&file.spelled).or_default().push(at);
        }
        Alike { files, opened: vec![Opened::No; files.len()], spelled, next: 0 }
    }

    /// The picture for the people whose name is spelled `spelling`: a file spelled exactly so first, then the first file that can be read. Each spelling is asked for once.
    pub(super) fn photo_for(&mut self, spelling: &str, photos: &mut Photos, left: &mut Limits, limits: Limits) -> Option<Arc<Photo>> {
        for at in self.spelled.remove(spelling).unwrap_or_default() {
            if let Some(photo) = self.open(at, photos, left, limits) {
                return Some(photo);
            }
        }
        while self.next < self.files.len() {
            if let Some(photo) = self.open(self.next, photos, left, limits) {
                return Some(photo);
            }
            self.next += 1;
        }
        None
    }

    /// The files that no spelling needed.
    pub(super) fn not_opened(&self) -> usize {
        self.opened.iter().filter(|one| matches!(one, Opened::No)).count()
    }

    /// The picture of the file at `at`, read once: one that fails is passed over with its reason, once.
    fn open(&mut self, at: usize, photos: &mut Photos, left: &mut Limits, limits: Limits) -> Option<Arc<Photo>> {
        crate::tally::io::photo_file_looked_at();
        let (file, slot) = (self.files.get(at)?, self.opened.get_mut(at)?);
        if let Opened::No = slot {
            *slot = match read_one(&file.path, left, limits) {
                Ok((info, bytes)) => Opened::Read(Arc::new(Photo { file: file.name.clone(), info, bytes })),
                Err((why, by_limit)) => {
                    photos.not_read += usize::from(by_limit);
                    photos.passed_over.push(PassedOver { what: file.name.clone(), why });
                    Opened::Failed
                }
            };
        }
        match slot {
            Opened::Read(photo) => Some(Arc::clone(photo)),
            Opened::No | Opened::Failed => None,
        }
    }
}
