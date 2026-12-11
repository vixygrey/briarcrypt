use std::{io, path::Path};

/// Storage operations kept separate so tests can fault each publication step.
pub trait Filesystem {
    type File;
    /// Dropping the guard releases the advisory lock.
    type LockGuard;

    /// Creates a new owner-only file without following a symlink or replacing a file.
    fn open_exclusive(&self, path: &Path) -> io::Result<Self::File>;
    fn write(&self, file: &mut Self::File, bytes: &[u8]) -> io::Result<()>;
    fn sync_file(&self, file: &Self::File) -> io::Result<()>;
    fn close(&self, file: Self::File) -> io::Result<()>;
    fn rename(&self, source: &Path, destination: &Path) -> io::Result<()>;
    /// Atomically renames the file only if the destination does not exist.
    fn rename_noreplace(&self, source: &Path, destination: &Path) -> io::Result<()>;
    fn sync_dir(&self, path: &Path) -> io::Result<()>;
    fn lock(&self, path: &Path) -> io::Result<Self::LockGuard>;
}
