use std::{
    fs::{File, OpenOptions},
    io::{self, BufRead, BufReader, IsTerminal, Read, Write},
    os::fd::{FromRawFd, RawFd},
};

use briarcrypt_core::vault::crypto::MAX_PASSWORD_BYTES;
use clap::Args;
use zeroize::{Zeroize, Zeroizing};

use super::Failure;

type Password = Zeroizing<Vec<u8>>;

#[derive(Args)]
pub(super) struct PasswordArgs {
    /// Read the master password from standard input.
    #[arg(long, conflicts_with = "password_fd")]
    password_stdin: bool,
    /// Read the master password from an inherited descriptor (3 or higher).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(i32).range(3..))]
    password_fd: Option<RawFd>,
}

#[derive(Clone, Copy)]
pub(super) enum Source {
    Prompt,
    Stdin,
    Fd(RawFd),
}

impl PasswordArgs {
    pub(super) fn validate_record_source(
        &self,
        uses_stdin: bool,
        fd: Option<RawFd>,
    ) -> Result<(), Failure> {
        if uses_stdin && self.password_stdin {
            return Err((
                2,
                "record and password cannot both use stdin; use --password-fd N".into(),
            ));
        }
        if fd.is_some() && fd == self.password_fd {
            return Err((
                2,
                "record and password must use separate file descriptors".into(),
            ));
        }
        Ok(())
    }

    pub(super) fn source(self) -> Result<Source, Failure> {
        if self.password_stdin {
            Ok(Source::Stdin)
        } else if let Some(fd) = self.password_fd {
            Ok(Source::Fd(fd))
        } else if io::stdin().is_terminal() {
            Ok(Source::Prompt)
        } else {
            Err((
                2,
                "use --password-stdin or --password-fd N without a terminal".into(),
            ))
        }
    }
}

impl Source {
    pub(super) fn is_prompt(self) -> bool {
        matches!(self, Self::Prompt)
    }

    pub(super) fn read(self, confirm: bool) -> Result<Zeroizing<String>, Failure> {
        let password = match self {
            Self::Prompt => {
                let password = Zeroizing::new(
                    rpassword::prompt_password("Master password: ").map_err(input_error)?,
                );
                if confirm {
                    let repeated = Zeroizing::new(
                        rpassword::prompt_password("Confirm master password: ")
                            .map_err(input_error)?,
                    );
                    if password.as_bytes() != repeated.as_bytes() {
                        return Err((2, "master passwords do not match".into()));
                    }
                }
                password
            }
            Self::Stdin => read_password(io::stdin().lock())?,
            Self::Fd(fd) => read_password(duplicate(fd).map_err(input_error)?)?,
        };
        if password.is_empty()
            || password.len() > MAX_PASSWORD_BYTES
            || password.as_bytes().contains(&0)
        {
            return Err(invalid_password());
        }
        Ok(password)
    }
}

pub(super) fn duplicate(fd: RawFd) -> io::Result<File> {
    // fcntl validates the raw descriptor and returns a new one owned by this process.
    let copy = unsafe { libc::fcntl(fd, libc::F_DUPFD_CLOEXEC, 3) };
    if copy < 0 {
        return Err(io::Error::last_os_error());
    }
    // A successful F_DUPFD_CLOEXEC returns a live, uniquely owned descriptor.
    Ok(unsafe { File::from_raw_fd(copy) })
}

fn read_password(mut input: impl Read) -> Result<Zeroizing<String>, Failure> {
    let mut bytes = Password::new(Vec::with_capacity(MAX_PASSWORD_BYTES + 1));
    let mut byte = Zeroizing::new([0]);
    loop {
        match input.read(&mut *byte) {
            Ok(0) => break,
            Ok(_) if byte[0] == b'\n' => {
                if bytes.last() == Some(&b'\r') {
                    bytes.last_mut().unwrap().zeroize();
                    bytes.pop();
                }
                break;
            }
            Ok(_) if bytes.len() <= MAX_PASSWORD_BYTES => bytes.push(byte[0]),
            Ok(_) => return Err(invalid_password()),
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(input_error(error)),
        }
    }
    std::str::from_utf8(&bytes).map_err(|_| invalid_password())?;
    Ok(Zeroizing::new(
        String::from_utf8(std::mem::take(&mut *bytes)).expect("validated UTF-8"),
    ))
}

pub(super) fn confirm_weak() -> Result<bool, Failure> {
    let mut tty = OpenOptions::new()
        .read(true)
        .write(true)
        .open("/dev/tty")
        .map_err(input_error)?;
    tty.write_all(b"Create the vault with this password? [y/N] ")
        .map_err(input_error)?;
    let mut answer = Zeroizing::new(String::new());
    BufReader::new(tty)
        .take(16)
        .read_line(&mut answer)
        .map_err(input_error)?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes" | "YES"))
}

fn invalid_password() -> Failure {
    (
        2,
        "expected a nonempty UTF-8 master password of at most 4096 bytes without NUL".into(),
    )
}

fn input_error(error: io::Error) -> Failure {
    (
        14,
        format!("could not read master password or confirmation: {error}"),
    )
}
