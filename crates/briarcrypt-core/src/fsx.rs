use std::io;

#[cfg(any(target_os = "linux", target_os = "macos"))]
mod unix;
#[cfg(any(target_os = "linux", target_os = "macos"))]
pub use unix::OsFilesystem;

/// One open vault directory. Each name is a single component relative to it.
pub trait Filesystem {
    type File;
    /// Dropping the guard releases the advisory lock.
    type LockGuard;

    fn exists(&self, name: &str) -> io::Result<bool>;
    fn read(&self, name: &str, limit: usize) -> io::Result<Vec<u8>>;
    /// Compares file contents without buffering another generation. `None` means absent.
    fn matches(&self, name: &str, expected: Option<&[u8]>) -> io::Result<bool>;

    /// Creates a new owner-only file without following a symlink or replacing a file.
    fn open_exclusive(&self, name: &str) -> io::Result<Self::File>;
    fn write(&self, file: &mut Self::File, bytes: &[u8]) -> io::Result<()>;
    fn sync_file(&self, file: &Self::File) -> io::Result<()>;
    fn close(&self, file: Self::File) -> io::Result<()>;
    fn rename(&self, source: &str, destination: &str) -> io::Result<()>;
    /// Atomically renames the file only if the destination does not exist.
    fn rename_noreplace(&self, source: &str, destination: &str) -> io::Result<()>;
    /// Synchronizes the private source file and links it without following links or replacing a name.
    /// The caller must synchronize the directory before relying on the new name.
    fn link_noreplace(&self, source: &str, destination: &str) -> io::Result<()>;
    fn remove(&self, name: &str) -> io::Result<()>;
    fn sync_dir(&self) -> io::Result<()>;
    fn lock(&self, name: &str) -> io::Result<Self::LockGuard>;
}
