//! Why a file of the program's own (a pre-built stencil file) was not read.

use super::FileError;

/// Why a file of the program's own (a pre-built stencil file) was not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum OwnFileError {
    /// The folder is not there, or is no folder.
    NoFolder,
    /// The folder holds no file of that name.
    NoFile,
    /// The file is not as long as it should be.
    WrongSize,
    /// Anything else, such as a folder or a pipe in the file's place.
    Failed(FileError),
}
