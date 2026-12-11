use std::{
    fs::File,
    io::{self, Read, Write},
    path::{Component, Path},
};

use rustix::{
    fd::OwnedFd,
    fs::{self, AtFlags, CWD, FileType, FlockOperation, Mode, OFlags, RenameFlags, Stat},
    io::Errno,
    process::geteuid,
};

use super::Filesystem;

const DIR_MODE: Mode = Mode::RWXU;
const FILE_MODE: Mode = Mode::RUSR.union(Mode::WUSR);
const DIR_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);
const FILE_FLAGS: OFlags = OFlags::NOFOLLOW
    .union(OFlags::CLOEXEC)
    .union(OFlags::NONBLOCK);

/// A pinned directory descriptor, opened without following any path component.
pub struct OsFilesystem(OwnedFd);

impl OsFilesystem {
    /// Opens a vault directory, creating missing directory components when requested.
    pub fn open(path: &Path, create: bool) -> io::Result<Self> {
        if path.as_os_str().is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "empty vault directory path",
            ));
        }
        let mut dir = fs::openat(
            CWD,
            if path.is_absolute() { "/" } else { "." },
            DIR_FLAGS,
            Mode::empty(),
        )?;
        for component in path.components() {
            let name = match component {
                Component::RootDir | Component::CurDir => continue,
                Component::ParentDir => "..".as_ref(),
                Component::Normal(name) => name,
                Component::Prefix(_) => unreachable!("Unix paths have no prefix"),
            };
            let child = match fs::openat(&dir, name, DIR_FLAGS, Mode::empty()) {
                Err(Errno::NOENT) if create && matches!(component, Component::Normal(_)) => {
                    match fs::mkdirat(&dir, name, DIR_MODE) {
                        Ok(()) | Err(Errno::EXIST) => {}
                        Err(error) => return Err(error.into()),
                    }
                    let child = fs::openat(&dir, name, DIR_FLAGS, Mode::empty())?;
                    fs::fsync(&dir)?;
                    child
                }
                result => result?,
            };
            dir = child;
        }
        check(&fs::fstat(&dir)?, FileType::Directory, DIR_MODE)?;
        Ok(Self(dir))
    }

    fn open_file(&self, name: &str, flags: OFlags) -> io::Result<OwnedFd> {
        self.exists(name)?;
        let fd = fs::openat(&self.0, component(name)?, flags | FILE_FLAGS, FILE_MODE)?;
        check(&fs::fstat(&fd)?, FileType::RegularFile, FILE_MODE)?;
        Ok(fd)
    }
}

fn component(name: &str) -> io::Result<&str> {
    if !name.is_empty() && name != "." && name != ".." && !name.contains('/') {
        Ok(name)
    } else {
        Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "expected one vault filename",
        ))
    }
}

fn check(stat: &Stat, kind: FileType, mode: Mode) -> io::Result<()> {
    if FileType::from_raw_mode(stat.st_mode) != kind {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "unexpected vault path type",
        ));
    }
    if stat.st_uid != geteuid().as_raw() || Mode::from_raw_mode(stat.st_mode) != mode {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "vault path must be private and owned by the current user",
        ));
    }
    Ok(())
}

fn at_end(file: &mut File) -> io::Result<bool> {
    match file.read_exact(&mut [0]) {
        Ok(()) => Ok(false),
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => Ok(true),
        Err(error) => Err(error),
    }
}

impl Filesystem for OsFilesystem {
    type File = File;
    type LockGuard = OwnedFd;

    fn exists(&self, name: &str) -> io::Result<bool> {
        match fs::statat(&self.0, component(name)?, AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => {
                check(&stat, FileType::RegularFile, FILE_MODE)?;
                Ok(true)
            }
            Err(Errno::NOENT) => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn read(&self, name: &str, limit: usize) -> io::Result<Vec<u8>> {
        let fd = self.open_file(name, OFlags::RDONLY)?;
        let size = usize::try_from(fs::fstat(&fd)?.st_size)
            .ok()
            .filter(|&size| size <= limit)
            .ok_or_else(|| {
                io::Error::new(io::ErrorKind::InvalidData, "vault file exceeds size limit")
            })?;
        let mut file = File::from(fd);
        let mut bytes = vec![0; size];
        file.read_exact(&mut bytes)?;
        if !at_end(&mut file)? {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "vault file grew while being read",
            ));
        }
        Ok(bytes)
    }

    fn matches(&self, name: &str, expected: Option<&[u8]>) -> io::Result<bool> {
        let Some(expected) = expected else {
            return self.exists(name).map(|exists| !exists);
        };
        let mut file = match self.open_file(name, OFlags::RDONLY) {
            Ok(fd) => File::from(fd),
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error),
        };
        let mut buffer = [0; 8192];
        for chunk in expected.chunks(buffer.len()) {
            let read = &mut buffer[..chunk.len()];
            match file.read_exact(read) {
                Ok(()) if read == chunk => {}
                Ok(()) => return Ok(false),
                Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(false),
                Err(error) => return Err(error),
            }
        }
        at_end(&mut file)
    }

    fn open_exclusive(&self, name: &str) -> io::Result<File> {
        let fd = fs::openat(
            &self.0,
            component(name)?,
            OFlags::WRONLY | OFlags::CREATE | OFlags::EXCL | FILE_FLAGS,
            FILE_MODE,
        )?;
        fs::fchmod(&fd, FILE_MODE)?;
        Ok(File::from(fd))
    }

    fn write(&self, file: &mut File, bytes: &[u8]) -> io::Result<()> {
        file.write_all(bytes)
    }

    fn sync_file(&self, file: &File) -> io::Result<()> {
        file.sync_all()
    }

    fn close(&self, file: File) -> io::Result<()> {
        nix::unistd::close(file).map_err(|error| io::Error::from_raw_os_error(error as i32))
    }

    fn rename(&self, source: &str, destination: &str) -> io::Result<()> {
        self.exists(destination)?;
        Ok(fs::renameat(
            &self.0,
            component(source)?,
            &self.0,
            component(destination)?,
        )?)
    }

    fn rename_noreplace(&self, source: &str, destination: &str) -> io::Result<()> {
        Ok(fs::renameat_with(
            &self.0,
            component(source)?,
            &self.0,
            component(destination)?,
            RenameFlags::NOREPLACE,
        )?)
    }

    fn link_noreplace(&self, source: &str, destination: &str) -> io::Result<()> {
        let file = self.open_file(source, OFlags::RDWR)?;
        let original = fs::fstat(&file)?;
        fs::fsync(&file)?;
        let destination = component(destination)?;
        fs::linkat(
            &self.0,
            component(source)?,
            &self.0,
            destination,
            AtFlags::empty(),
        )?;
        // The source name could have changed since the no-follow open.
        let verified = (|| {
            let linked = fs::statat(&self.0, destination, AtFlags::SYMLINK_NOFOLLOW)?;
            check(&linked, FileType::RegularFile, FILE_MODE)?;
            if (linked.st_dev, linked.st_ino) != (original.st_dev, original.st_ino) {
                return Err(io::Error::other("vault file changed during preservation"));
            }
            Ok(())
        })();
        if verified.is_err() {
            let _ = self.remove(destination);
        }
        verified
    }

    fn remove(&self, name: &str) -> io::Result<()> {
        Ok(fs::unlinkat(&self.0, component(name)?, AtFlags::empty())?)
    }

    fn sync_dir(&self) -> io::Result<()> {
        Ok(fs::fsync(&self.0)?)
    }

    fn lock(&self, name: &str) -> io::Result<OwnedFd> {
        let fd = self.open_file(name, OFlags::RDWR | OFlags::CREATE)?;
        fs::flock(&fd, FlockOperation::NonBlockingLockExclusive)?;
        Ok(fd)
    }
}
