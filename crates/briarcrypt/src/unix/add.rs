use std::{
    fs::File,
    io::{self, IsTerminal, Read, Write},
    os::fd::RawFd,
    path::PathBuf,
};

use briarcrypt_core::model::{
    change::{Change, ChangeResult, RecordDraft},
    data::RecordKind,
};
use clap::ValueEnum;
use zeroize::Zeroizing;

use super::{
    Failure,
    input::{PasswordArgs, duplicate},
    now, open_existing, store_failure,
};

const MAX_DOCUMENT: usize = 64 * 1024 * 1024;

#[derive(clap::Args)]
pub(super) struct Args {
    #[arg(long, value_enum)]
    kind: Kind,
    #[command(flatten)]
    document: DocumentArgs,
    #[command(flatten)]
    password: PasswordArgs,
}

#[derive(clap::Args)]
#[group(id = "record_input", required = true, args = ["from_json", "record_fd"], multiple = false)]
pub(super) struct DocumentArgs {
    /// Read a record document from a file, or use - for piped stdin.
    #[arg(long, value_name = "FILE")]
    from_json: Option<PathBuf>,
    /// Read a record document from an inherited descriptor (3 or higher).
    #[arg(long, value_name = "N", value_parser = clap::value_parser!(i32).range(3..))]
    record_fd: Option<RawFd>,
}

impl DocumentArgs {
    fn uses_stdin(&self) -> bool {
        self.from_json.as_deref() == Some(std::path::Path::new("-"))
    }

    pub(super) fn validate(&self, password: &PasswordArgs) -> Result<(), Failure> {
        password.validate_record_source(self.uses_stdin(), self.record_fd)?;
        if self.uses_stdin() && io::stdin().is_terminal() {
            return Err((2, "pipe the record document or use --record-fd N; do not type secrets into echoed stdin".into()));
        }
        Ok(())
    }

    pub(super) fn read(self, kind: RecordKind) -> Result<RecordDraft, Failure> {
        let document = if self.uses_stdin() {
            read_document(io::stdin().lock())?
        } else if let Some(path) = self.from_json {
            read_document(File::open(path).map_err(record_io)?)?
        } else {
            read_document(
                duplicate(self.record_fd.expect("clap requires one record source"))
                    .map_err(record_io)?,
            )?
        };
        RecordDraft::from_json(kind, &document).map_err(|error| (2, error.to_string()))
    }
}

#[derive(Clone, Copy, ValueEnum)]
#[value(rename_all = "snake_case")]
enum Kind {
    Login,
    ApiKey,
    Note,
    Otp,
    Passkey,
    SshKey,
}

impl From<Kind> for RecordKind {
    fn from(kind: Kind) -> Self {
        match kind {
            Kind::Login => Self::Login,
            Kind::ApiKey => Self::ApiKey,
            Kind::Note => Self::Note,
            Kind::Otp => Self::Otp,
            Kind::Passkey => Self::Passkey,
            Kind::SshKey => Self::SshKey,
        }
    }
}

impl Args {
    pub(super) fn execute(self, vault: Option<PathBuf>) -> Result<(), Failure> {
        self.document.validate(&self.password)?;
        let source = self.password.source()?;
        let mut store = open_existing(vault)?;
        let draft = self.document.read(self.kind.into())?;
        let password = source.read(false)?;
        let now = now()?;
        let ChangeResult::Added(id) = store
            .apply(&password, Change::Add(draft), now)
            .map_err(store_failure)?
        else {
            unreachable!("add returns an added ID")
        };
        writeln!(io::stdout().lock(), "{id}").map_err(|error| {
            (
                14,
                format!("record was added, but could not write its ID: {error}"),
            )
        })
    }
}

fn read_document(mut input: impl Read) -> Result<Zeroizing<Vec<u8>>, Failure> {
    let mut bytes = Zeroizing::new(Vec::new());
    let mut chunk = Zeroizing::new([0; 8192]);
    loop {
        let n = match input.read(&mut *chunk) {
            Ok(0) => return Ok(bytes),
            Ok(n) => n,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(record_io(error)),
        };
        let len = bytes.len() + n;
        if len > MAX_DOCUMENT {
            return Err((2, "record document exceeds 64 MiB".into()));
        }
        if len > bytes.capacity() {
            // Zeroize the old allocation instead of letting Vec grow in place.
            let mut grown = Zeroizing::new(Vec::with_capacity(
                len.max(bytes.capacity() * 2).min(MAX_DOCUMENT),
            ));
            grown.extend_from_slice(&bytes);
            bytes = grown;
        }
        bytes.extend_from_slice(&chunk[..n]);
    }
}

fn record_io(error: io::Error) -> Failure {
    (14, format!("could not read record document: {error}"))
}
